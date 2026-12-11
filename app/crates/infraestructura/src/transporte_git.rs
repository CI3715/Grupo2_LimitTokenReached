//! Adaptador de `TransporteSincronizacion` basado en el CLI de Git.
//!
//! Los lotes cifrados viven en la carpeta del dispositivo dentro del repositorio.
//! La autenticación usa una llave SSH propia del perfil, no el gestor de
//! credenciales de la sesión Git del sistema. La frase de la llave se recibe en
//! memoria y se entrega a `ssh` mediante un ayudante temporal que se borra al
//! terminar cada comando; nunca se escribe en el libro, en el destino ni en la
//! exportación.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use aplicacion::puertos::{LoteRecibido, TransporteSincronizacion};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use uuid::Uuid;

const ERROR_REPOSITORIO: &str = "No se pudo llegar al repositorio; se reintentará.";
const ERROR_AUTENTICACION_SSH: &str =
    "No se pudo autenticar con la llave SSH de este perfil; revisa la llave y su frase de paso.";

/// Sincroniza los lotes del libro con un repositorio Git propio del usuario.
#[derive(Clone)]
pub struct TransporteGit {
    url: String,
    directorio: PathBuf,
    llave_ssh: Option<PathBuf>,
    frase_llave_ssh: Option<String>,
}

impl TransporteGit {
    pub fn new(url: impl Into<String>, directorio: impl Into<PathBuf>) -> Self {
        Self {
            url: url.into(),
            directorio: directorio.into(),
            llave_ssh: None,
            frase_llave_ssh: None,
        }
    }

    /// Configura la llave SSH privada del perfil y, si la tiene, su frase.
    pub fn con_llave_ssh(
        mut self,
        ruta: impl Into<PathBuf>,
        frase: Option<String>,
    ) -> Self {
        self.llave_ssh = Some(ruta.into());
        self.frase_llave_ssh = frase.filter(|valor| !valor.is_empty());
        self
    }

    /// Clona el repositorio si todavía no existe un clon local.
    /// Expuesto para poder configurar la identidad de Git antes de sincronizar en las pruebas.
    pub fn asegurar_clon(&self) -> Result<(), String> {
        if self.directorio.join(".git").exists() {
            return Ok(());
        }

        if self.directorio.exists() {
            let vacio = fs::read_dir(&self.directorio)
                .map_err(|_| ERROR_REPOSITORIO.to_string())?
                .next()
                .is_none();
            if !vacio {
                return Err(ERROR_REPOSITORIO.to_string());
            }
        } else if let Some(padre) = self.directorio.parent() {
            fs::create_dir_all(padre).map_err(|_| ERROR_REPOSITORIO.to_string())?;
        }

        let destino = self.directorio.to_string_lossy().into_owned();
        self.ejecutar_git(
            None,
            &["clone", "--quiet", self.url.as_str(), destino.as_str()],
        )?;
        Ok(())
    }

    fn git(&self, argumentos: &[&str]) -> Result<String, String> {
        self.ejecutar_git(Some(&self.directorio), argumentos)
    }

    /// Prepara el comando para usar la llave SSH del perfil. Cuando la llave
    /// tiene frase, crea un ayudante temporal que `ssh` ejecuta para pedirla.
    fn configurar_ssh(&self, comando: &mut Command) -> Result<Option<AyudanteTemporal>, String> {
        let Some(llave) = &self.llave_ssh else {
            return Ok(None);
        };

        let ruta = llave.to_string_lossy().replace('\\', "/");
        let ruta = ruta.replace('"', "\\\"");
        comando.env(
            "GIT_SSH_COMMAND",
            format!("ssh -i \"{ruta}\" -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new"),
        );

        let Some(frase) = &self.frase_llave_ssh else {
            return Ok(None);
        };

        let ayudante = AyudanteTemporal::crear()?;
        comando
            .env("SSH_ASKPASS", &ayudante.0)
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env("CUENTAS_CLARAS_SSH_PASSPHRASE", frase);

        #[cfg(unix)]
        comando.env("DISPLAY", ":0");

        Ok(Some(ayudante))
    }

    fn ejecutar_git(
        &self,
        directorio: Option<&Path>,
        argumentos: &[&str],
    ) -> Result<String, String> {
        let mut comando = Command::new("git");
        if let Some(directorio) = directorio {
            comando.arg("-C").arg(directorio);
        }

        let _ayudante = self.configurar_ssh(&mut comando)?;
        let salida = comando
            .args(argumentos)
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .map_err(|_| ERROR_REPOSITORIO.to_string())?;

        if salida.status.success() {
            Ok(String::from_utf8_lossy(&salida.stdout).into_owned())
        } else {
            Err(clasificar_error(&String::from_utf8_lossy(&salida.stderr)))
        }
    }

    fn rama_actual(&self) -> Result<String, String> {
        // `symbolic-ref` funciona también en un clon sin commits, donde
        // `rev-parse HEAD` falla porque todavía no existe la revisión.
        Ok(self
            .git(&["symbolic-ref", "--quiet", "--short", "HEAD"])?
            .trim()
            .to_string())
    }
}

impl TransporteSincronizacion for TransporteGit {
    fn leer_lotes(&self) -> Result<Vec<LoteRecibido>, String> {
        self.asegurar_clon()?;
        self.git(&["fetch", "--quiet", "origin"])?;

        let rama = self.rama_actual()?;
        let referencia_remota = format!("refs/remotes/origin/{rama}");

        if self
            .git(&["rev-parse", "--verify", "--quiet", "HEAD"])
            .is_ok()
        {
            self.git(&["pull", "--quiet", "--no-edit", "--rebase", "origin", &rama])?;
        } else if self
            .git(&["show-ref", "--verify", "--quiet", &referencia_remota])
            .is_ok()
        {
            // El clon está vacío pero el remoto ya tiene commits: adoptamos su rama.
            self.git(&["reset", "--hard", &format!("origin/{rama}")])?;
        }
        // Si ambos están vacíos todavía no hay nada que traer.

        recoger_lotes(&self.directorio)
    }

    fn publicar_lote(&self, dispositivo: &str, contenido: &[u8]) -> Result<(), String> {
        self.asegurar_clon()?;

        let nombre = Path::new(dispositivo)
            .file_name()
            .and_then(|valor| valor.to_str())
            .filter(|valor| !valor.is_empty())
            .unwrap_or("desconocido");
        let carpeta = self.directorio.join(nombre);
        fs::create_dir_all(&carpeta).map_err(|_| ERROR_REPOSITORIO.to_string())?;

        let ruta = carpeta.join(format!("lote-{}.ccbak", Uuid::new_v4()));
        let temporal = ruta.with_extension("tmp");
        // Git puede convertir saltos de línea en archivos de texto. El paquete cifrado
        // autentica su cabecera byte a byte, así que se guarda en base64 sin saltos.
        let contenido_git = STANDARD.encode(contenido);
        fs::write(&temporal, contenido_git).map_err(|_| ERROR_REPOSITORIO.to_string())?;
        fs::rename(&temporal, &ruta).map_err(|_| {
            let _ = fs::remove_file(&temporal);
            ERROR_REPOSITORIO.to_string()
        })?;

        let relativo = ruta
            .strip_prefix(&self.directorio)
            .unwrap_or(&ruta)
            .to_string_lossy()
            .replace('\\', "/");
        self.git(&["add", "--", &relativo])?;
        self.git(&[
            "commit",
            "--quiet",
            "-m",
            "Lote de sincronizacion del libro",
        ])?;

        let rama = self.rama_actual()?;
        if let Err(error) = self.git(&["push", "--quiet", "origin", &rama]) {
            if error == ERROR_AUTENTICACION_SSH {
                return Err(error);
            }

            // El remoto cambió mientras se publicaba: se trae y se reintenta una vez.
            self.git(&["fetch", "--quiet", "origin"])?;
            self.git(&["pull", "--quiet", "--no-edit", "--rebase", "origin", &rama])?;
            self.git(&["push", "--quiet", "origin", &rama])?;
        }

        Ok(())
    }
}

/// Archivo temporal que responde la frase de la llave SSH a `ssh`.
/// El contenido no guarda la frase: la lee de una variable de entorno.
struct AyudanteTemporal(PathBuf);

impl AyudanteTemporal {
    fn crear() -> Result<Self, String> {
        let ruta = std::env::temp_dir()
            .join(format!("cc-askpass-{}", Uuid::new_v4()))
            .with_extension(if cfg!(windows) { "cmd" } else { "sh" });

        // En Windows `cmd` vuelve a interpretar `&`, `|`, `<`, `>` y `^` después
        // de expandir la variable, así que la frase se escribe desde PowerShell,
        // que la lee como valor literal. En Unix basta con `printf`.
        #[cfg(windows)]
        const CONTENIDO: &str = concat!(
            "@echo off\r\n",
            "powershell -NoProfile -NonInteractive -Command ",
            "\"[Console]::Out.Write($env:CUENTAS_CLARAS_SSH_PASSPHRASE)\"\r\n"
        );
        #[cfg(not(windows))]
        const CONTENIDO: &str =
            "#!/bin/sh\nprintf '%s\\n' \"$CUENTAS_CLARAS_SSH_PASSPHRASE\"\n";

        fs::write(&ruta, CONTENIDO).map_err(|_| ERROR_AUTENTICACION_SSH.to_string())?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&ruta, fs::Permissions::from_mode(0o700))
                .map_err(|_| ERROR_AUTENTICACION_SSH.to_string())?;
        }

        Ok(Self(ruta))
    }
}

impl Drop for AyudanteTemporal {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn clasificar_error(stderr: &str) -> String {
    let mensaje = stderr.to_lowercase();
    const AUTENTICACION: [&str; 10] = [
        "authentication failed",
        "could not read username",
        "permission denied (publickey)",
        "terminal prompts disabled",
        "403 forbidden",
        "load key",
        "bad permissions",
        "invalid format",
        "error in libcrypto",
        "no such identity",
    ];

    if AUTENTICACION
        .iter()
        .any(|fragmento| mensaje.contains(fragmento))
    {
        ERROR_AUTENTICACION_SSH.to_string()
    } else {
        ERROR_REPOSITORIO.to_string()
    }
}

fn recoger_lotes(raiz: &Path) -> Result<Vec<LoteRecibido>, String> {
    let mut lotes = Vec::new();
    recoger_en(raiz, raiz, &mut lotes)?;
    lotes.sort_by(|a, b| {
        a.dispositivo
            .cmp(&b.dispositivo)
            .then(a.contenido.cmp(&b.contenido))
    });
    Ok(lotes)
}

fn recoger_en(raiz: &Path, directorio: &Path, lotes: &mut Vec<LoteRecibido>) -> Result<(), String> {
    let entradas = fs::read_dir(directorio).map_err(|_| ERROR_REPOSITORIO.to_string())?;
    for entrada in entradas {
        let entrada = entrada.map_err(|_| ERROR_REPOSITORIO.to_string())?;
        if entrada.file_name().to_string_lossy() == ".git" {
            continue;
        }

        let ruta = entrada.path();
        if ruta.is_dir() {
            recoger_en(raiz, &ruta, lotes)?;
        } else if ruta
            .extension()
            .is_some_and(|extension| extension == "ccbak")
        {
            let texto =
                String::from_utf8(fs::read(&ruta).map_err(|_| ERROR_REPOSITORIO.to_string())?)
                    .map_err(|_| ERROR_REPOSITORIO.to_string())?;
            let limpio: String = texto.chars().filter(|c| *c != '\r' && *c != '\n').collect();
            let contenido = STANDARD
                .decode(limpio)
                .map_err(|_| ERROR_REPOSITORIO.to_string())?;

            lotes.push(LoteRecibido {
                dispositivo: dispositivo_de_ruta(raiz, &ruta),
                contenido,
            });
        }
    }
    Ok(())
}

fn dispositivo_de_ruta(raiz: &Path, ruta: &Path) -> String {
    let relativo = ruta.strip_prefix(raiz).unwrap_or(ruta);
    let mut componentes = relativo.components();
    match (componentes.next(), componentes.next()) {
        (Some(primero), Some(_)) => primero.as_os_str().to_string_lossy().into_owned(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    struct DirTemporal(PathBuf);

    impl DirTemporal {
        fn nueva() -> Self {
            let ruta = std::env::temp_dir().join(format!("cc-git-{}", Uuid::new_v4()));
            fs::create_dir_all(&ruta).unwrap();
            Self(ruta)
        }

        fn ruta(&self, nombre: &str) -> PathBuf {
            self.0.join(nombre)
        }
    }

    impl Drop for DirTemporal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn git_en(directorio: &Path, argumentos: &[&str]) -> String {
        let salida = Command::new("git")
            .arg("-C")
            .arg(directorio)
            .args(argumentos)
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .unwrap();
        assert!(
            salida.status.success(),
            "git {:?} falló: {}",
            argumentos,
            String::from_utf8_lossy(&salida.stderr)
        );
        String::from_utf8_lossy(&salida.stdout).into_owned()
    }

    fn configurar_identidad(directorio: &Path) {
        git_en(
            directorio,
            &["config", "user.email", "pruebas@cuentasclaras.local"],
        );
        git_en(directorio, &["config", "user.name", "Prueba"]);
    }

    #[test]
    fn publica_y_lee_lotes_entre_dispositivos_sin_reescribirlos() {
        let dir = DirTemporal::nueva();
        let remoto = dir.ruta("remoto.git");
        let remoto_texto = remoto.to_string_lossy().into_owned();
        git_en(
            &dir.0,
            &["init", "--bare", "--quiet", remoto_texto.as_str()],
        );

        let ruta_a = dir.ruta("dispositivo-a");
        let transporte_a = TransporteGit::new(remoto_texto.clone(), ruta_a.clone());
        transporte_a.asegurar_clon().unwrap();
        configurar_identidad(&ruta_a);
        transporte_a.publicar_lote("disp-a", b"lote-a").unwrap();

        let ruta_b = dir.ruta("dispositivo-b");
        let transporte_b = TransporteGit::new(remoto_texto, ruta_b.clone());
        transporte_b.asegurar_clon().unwrap();
        configurar_identidad(&ruta_b);

        let lotes = transporte_b.leer_lotes().unwrap();
        assert_eq!(lotes.len(), 1);
        assert_eq!(lotes[0].dispositivo, "disp-a");
        assert_eq!(lotes[0].contenido, b"lote-a");

        transporte_b.publicar_lote("disp-b", b"lote-b").unwrap();

        let lotes = transporte_a.leer_lotes().unwrap();
        assert_eq!(lotes.len(), 2);
        assert!(
            lotes
                .iter()
                .any(|lote| lote.dispositivo == "disp-a" && lote.contenido == b"lote-a")
        );
        assert!(
            lotes
                .iter()
                .any(|lote| lote.dispositivo == "disp-b" && lote.contenido == b"lote-b")
        );

        assert_eq!(transporte_a.leer_lotes().unwrap().len(), 2);
        assert_eq!(transporte_b.leer_lotes().unwrap().len(), 2);
    }

    #[test]
    fn lee_lotes_con_el_remoto_vacio_y_luego_con_un_clon_sin_commits() {
        let dir = DirTemporal::nueva();
        let remoto = dir.ruta("remoto.git");
        let remoto_texto = remoto.to_string_lossy().into_owned();
        git_en(
            &dir.0,
            &["init", "--bare", "--quiet", remoto_texto.as_str()],
        );

        let clon_vacio = dir.ruta("clon-vacio");
        let transporte_vacio = TransporteGit::new(remoto_texto.clone(), clon_vacio.clone());
        assert!(transporte_vacio.leer_lotes().unwrap().is_empty());

        let ruta_a = dir.ruta("dispositivo-a");
        let transporte_a = TransporteGit::new(remoto_texto, ruta_a.clone());
        transporte_a.asegurar_clon().unwrap();
        configurar_identidad(&ruta_a);
        transporte_a.publicar_lote("disp-a", b"lote-a").unwrap();

        // Ese mismo clon sigue sin commits propios: debe adoptar la rama del remoto.
        let lotes = transporte_vacio.leer_lotes().unwrap();
        assert_eq!(lotes.len(), 1);
        assert_eq!(lotes[0].dispositivo, "disp-a");
        assert_eq!(lotes[0].contenido, b"lote-a");
    }

    #[test]
    fn prepara_la_llave_ssh_y_borra_el_ayudante_al_terminar() {
        let transporte = TransporteGit::new("git@example.com:repo.git", "clon")
            .con_llave_ssh("C:\\llaves\\id_ed25519", Some("frase-secreta".to_string()));
        let mut comando = Command::new("git");
        let ayudante = transporte.configurar_ssh(&mut comando).unwrap().unwrap();

        let ssh = comando
            .get_envs()
            .find_map(|(clave, valor)| {
                (clave.to_string_lossy() == "GIT_SSH_COMMAND")
                    .then(|| valor.map(|valor| valor.to_string_lossy().into_owned()))
                    .flatten()
            })
            .unwrap();
        assert!(ssh.contains("id_ed25519"));
        assert!(ssh.contains("IdentitiesOnly=yes"));
        assert!(ssh.contains("StrictHostKeyChecking=accept-new"));

        let ruta = ayudante.0.clone();
        assert!(ruta.exists());
        drop(ayudante);
        assert!(!ruta.exists());
    }

    #[cfg(windows)]
    #[test]
    fn el_ayudante_devuelve_frases_con_caracteres_especiales() {
        let ayudante = AyudanteTemporal::crear().unwrap();
        let frase = "p@ss&word|<>^%\"!";

        let salida = Command::new(&ayudante.0)
            .env("CUENTAS_CLARAS_SSH_PASSPHRASE", frase)
            .output()
            .unwrap();

        assert!(salida.status.success());
        assert_eq!(String::from_utf8_lossy(&salida.stdout), frase);
    }
}
