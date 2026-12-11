use super::*;

#[test]
fn errores_serializan_codigos_sin_trazas() {
    for (entrada, esperado) in [
        (
            "Frase de paso incorrecta o archivo dañado.",
            "FraseIncorrectaOArchivoDanado",
        ),
        (
            "Versión de formato no soportada: 2.0.",
            "VersionFormatoNoSoportada",
        ),
        (
            "No se pudo llegar a la carpeta; se reintentará.",
            "DestinoInaccesibleOSinConexion",
        ),
        (
            "Las credenciales fueron rechazadas; cómo actualizarlas.",
            "CredencialesGitInvalidas",
        ),
        (
            "No se pudo autenticar con la llave SSH de este perfil; revisa la llave y su frase de paso.",
            "CredencialesGitInvalidas",
        ),
        (
            "Evento con identificador repetido y contenido distinto",
            "EventoConflictoContenido",
        ),
        (
            "Configura un repositorio Git para este perfil antes de sincronizar.",
            "DestinoNoConfigurado",
        ),
        ("panic src/secreto.rs", "ErrorOperacion"),
    ] {
        assert_eq!(
            serde_json::to_value(error_respaldo(entrada.to_string())).unwrap(),
            serde_json::json!({"codigo": esperado})
        );
    }
}

fn rechazado() -> EventoRechazado {
    EventoRechazado {
        id: "evt_conflictivo".to_string(),
        motivo: "Contenido distinto para el mismo ID".to_string(),
    }
}

#[test]
fn la_importacion_informa_nuevos_existentes_y_rechazados_con_motivo() {
    let resumen = ResumenFusion {
        total_recibidos: 4,
        insertados: 2,
        ignorados_duplicados: 1,
        rechazados: vec![rechazado()],
    };

    let informe = mapear_importacion(&resumen, "2026-11-26T12:00:00Z".to_string());

    assert_eq!(informe.eventos_nuevos, 2);
    assert_eq!(informe.eventos_ya_existentes, 1);
    assert_eq!(informe.eventos_rechazados.len(), 1);
    assert_eq!(informe.eventos_rechazados[0].id_evento, "evt_conflictivo");
    assert_eq!(
        informe.eventos_rechazados[0].motivo,
        "Contenido distinto para el mismo ID"
    );
    assert_eq!(informe.fecha_ultima_sincronizacion, "2026-11-26T12:00:00Z");
}

#[test]
fn la_sincronizacion_informa_enviados_recibidos_y_fecha() {
    let reporte = ReporteSincronizacionLibro {
        eventos_enviados: 3,
        eventos_recibidos: 2,
        eventos_ya_existentes: 40,
        rechazados: vec![rechazado()],
        fecha_ultima_sincronizacion: "2026-11-26T13:00:00Z".to_string(),
    };

    let informe = mapear_sincronizacion(&reporte);

    assert!(informe.exitoso);
    assert_eq!(informe.eventos_enviados, 3);
    assert_eq!(informe.eventos_recibidos, 2);
    assert_eq!(informe.eventos_rechazados.len(), 1);
    assert_eq!(informe.fecha_ultima_sync, "2026-11-26T13:00:00Z");
}

use std::path::Path;

use infraestructura::{
    AlmacenArchivosFs, CifradorRespaldoAesGcm, RepositorioEventosSqlite, SerializadorLibroPlano, bd,
};

struct RelojFijo;

impl Reloj for RelojFijo {
    fn ahora(&self) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339("2026-11-26T12:00:00Z")
            .expect("fecha fija válida")
            .with_timezone(&chrono::Utc)
    }
}

struct DirTemporal(PathBuf);

impl DirTemporal {
    fn nueva() -> Self {
        let ruta = std::env::temp_dir().join(format!("cc-respaldo-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    fn ruta(&self, nombre: &str) -> PathBuf {
        self.0.join(nombre)
    }

    fn como_texto(&self, nombre: &str) -> String {
        self.ruta(nombre).to_string_lossy().into_owned()
    }
}

impl Drop for DirTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn repositorio_vacio(ruta: &Path) -> RepositorioEventosSqlite {
    RepositorioEventosSqlite::new(bd::abrir(ruta).unwrap())
}

fn repositorio_con_un_evento(ruta: &Path) -> RepositorioEventosSqlite {
    let conexion = bd::abrir(ruta).unwrap();
    bd::insertar_evento_con_id(
        &conexion,
        "evt-cuenta-1",
        "CuentaCreada",
        "2026-11-20T10:00:00Z",
        "disp-a",
        &serde_json::json!({
            "id": "cuenta-1",
            "nombre": "Efectivo USD",
            "tipo": "Efectivo",
            "moneda_codigo": "USD",
            "saldo_inicial": "100.00",
        }),
    )
    .unwrap();
    RepositorioEventosSqlite::new(conexion)
}

#[test]
fn exportar_plano_e_importar_en_otro_libro_restaura_el_evento() {
    let dir = DirTemporal::nueva();
    let origen = repositorio_con_un_evento(&dir.ruta("origen.db"));
    let serializador = SerializadorLibroPlano::new();
    let cifrador = CifradorRespaldoAesGcm::new();
    let reloj = RelojFijo;
    let almacen = AlmacenArchivosFs::new();
    let ruta_respaldo = dir.como_texto("libro.txt");

    assert_eq!(
        exportar_libro_impl(
            ExportarLibroRequest {
                ruta_destino: String::new(),
                frase_de_paso: None,
                cifrar: false,
            },
            &origen,
            &serializador,
            &cifrador,
            &reloj,
            &almacen,
        )
        .unwrap_err(),
        "La ruta de destino no puede estar vacía."
    );
    assert_eq!(
        exportar_libro_impl(
            ExportarLibroRequest {
                ruta_destino: ruta_respaldo.clone(),
                frase_de_paso: None,
                cifrar: true,
            },
            &origen,
            &serializador,
            &cifrador,
            &reloj,
            &almacen,
        )
        .unwrap_err(),
        "La frase de paso es obligatoria para exportar cifrado."
    );

    let exportado = exportar_libro_impl(
        ExportarLibroRequest {
            ruta_destino: ruta_respaldo.clone(),
            frase_de_paso: None,
            cifrar: false,
        },
        &origen,
        &serializador,
        &cifrador,
        &reloj,
        &almacen,
    )
    .unwrap();
    assert!(exportado.exitoso);
    assert_eq!(exportado.cantidad_eventos, 1);
    assert_eq!(exportado.ruta_archivo, ruta_respaldo);

    let destino = repositorio_vacio(&dir.ruta("destino.db"));
    let importado = importar_libro_impl(
        ImportarLibroRequest {
            ruta_archivo: ruta_respaldo,
            frase_de_paso: String::new(),
        },
        &destino,
        &serializador,
        &cifrador,
        &reloj,
        &almacen,
    )
    .unwrap();
    assert!(importado.exitoso);
    assert_eq!(importado.reporte.eventos_nuevos, 1);
    assert_eq!(importado.reporte.eventos_ya_existentes, 0);
    assert_eq!(destino.listar_eventos_ordenados().unwrap().len(), 1);
}

#[test]
fn el_respaldo_sintetico_de_prueba_se_importa_en_un_libro_vacio() {
    let dir = DirTemporal::nueva();
    let destino = repositorio_vacio(&dir.ruta("destino.db"));
    let serializador = SerializadorLibroPlano::new();
    let cifrador = CifradorRespaldoAesGcm::new();
    let reloj = RelojFijo;
    let almacen = AlmacenArchivosFs::new();
    let ruta_respaldo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("respaldo-prueba.ccbak")
        .to_string_lossy()
        .into_owned();

    let importado = importar_libro_impl(
        ImportarLibroRequest {
            ruta_archivo: ruta_respaldo,
            frase_de_paso: String::new(),
        },
        &destino,
        &serializador,
        &cifrador,
        &reloj,
        &almacen,
    )
    .unwrap();

    assert_eq!(importado.reporte.eventos_nuevos, 2);
    assert_eq!(importado.reporte.eventos_ya_existentes, 0);
    assert!(importado.reporte.eventos_rechazados.is_empty());
    assert_eq!(destino.listar_eventos_ordenados().unwrap().len(), 2);
}

#[test]
fn exportar_cifrado_rechaza_frase_incorrecta_y_no_toca_el_libro() {
    let dir = DirTemporal::nueva();
    let origen = repositorio_con_un_evento(&dir.ruta("origen.db"));
    let serializador = SerializadorLibroPlano::new();
    let cifrador = CifradorRespaldoAesGcm::new();
    let reloj = RelojFijo;
    let almacen = AlmacenArchivosFs::new();
    let ruta_respaldo = dir.como_texto("libro.ccbak");

    exportar_libro_impl(
        ExportarLibroRequest {
            ruta_destino: ruta_respaldo.clone(),
            frase_de_paso: Some("frase-segura-123".to_string()),
            cifrar: true,
        },
        &origen,
        &serializador,
        &cifrador,
        &reloj,
        &almacen,
    )
    .unwrap();

    let contenido = std::fs::read_to_string(&ruta_respaldo).unwrap();
    assert!(contenido.starts_with(aplicacion::puertos::MAGIA_RESPALDO_CIFRADO));
    assert!(!contenido.contains("cuenta-1"));

    let destino = repositorio_vacio(&dir.ruta("destino.db"));
    let error = importar_libro_impl(
        ImportarLibroRequest {
            ruta_archivo: ruta_respaldo.clone(),
            frase_de_paso: "frase-incorrecta-123".to_string(),
        },
        &destino,
        &serializador,
        &cifrador,
        &reloj,
        &almacen,
    )
    .unwrap_err();
    assert_eq!(error, "Frase de paso incorrecta o archivo dañado.");
    assert!(destino.listar_eventos_ordenados().unwrap().is_empty());

    let importado = importar_libro_impl(
        ImportarLibroRequest {
            ruta_archivo: ruta_respaldo,
            frase_de_paso: "frase-segura-123".to_string(),
        },
        &destino,
        &serializador,
        &cifrador,
        &reloj,
        &almacen,
    )
    .unwrap();
    assert_eq!(importado.reporte.eventos_nuevos, 1);
    assert_eq!(destino.listar_eventos_ordenados().unwrap().len(), 1);
}

#[test]
fn sincronizar_carpeta_entre_dos_libros_converge_y_es_idempotente() {
    let dir = DirTemporal::nueva();
    let carpeta = dir.como_texto("compartida");
    let origen = repositorio_con_un_evento(&dir.ruta("origen.db"));
    let destino = repositorio_vacio(&dir.ruta("destino.db"));
    let serializador = SerializadorLibroPlano::new();
    let cifrador = CifradorRespaldoAesGcm::new();
    let reloj = RelojFijo;
    let frase = "frase-sincronizacion-123".to_string();

    assert_eq!(
        sincronizar_carpeta_libro_impl(
            String::new(),
            frase.clone(),
            &origen,
            &serializador,
            &cifrador,
            &reloj,
        )
        .unwrap_err(),
        "La ruta de la carpeta compartida no puede estar vacía."
    );

    let primero = sincronizar_carpeta_libro_impl(
        carpeta.clone(),
        frase.clone(),
        &origen,
        &serializador,
        &cifrador,
        &reloj,
    )
    .unwrap();
    assert!(primero.exitoso);
    assert_eq!(primero.eventos_enviados, 1);
    assert_eq!(primero.eventos_recibidos, 0);

    let segundo = sincronizar_carpeta_libro_impl(
        carpeta.clone(),
        frase.clone(),
        &destino,
        &serializador,
        &cifrador,
        &reloj,
    )
    .unwrap();
    assert_eq!(segundo.eventos_recibidos, 1);
    // El evento recibido ya está en el destino: no se publica otra vez.
    assert_eq!(segundo.eventos_enviados, 0);

    let tercero = sincronizar_carpeta_libro_impl(
        carpeta.clone(),
        frase.clone(),
        &origen,
        &serializador,
        &cifrador,
        &reloj,
    )
    .unwrap();
    assert_eq!(tercero.eventos_enviados, 0);
    assert_eq!(tercero.eventos_recibidos, 0);

    let cuarto =
        sincronizar_carpeta_libro_impl(carpeta, frase, &destino, &serializador, &cifrador, &reloj)
            .unwrap();
    assert_eq!(cuarto.eventos_enviados, 0);
    assert_eq!(cuarto.eventos_recibidos, 0);

    assert_eq!(origen.listar_eventos_ordenados().unwrap().len(), 1);
    assert_eq!(destino.listar_eventos_ordenados().unwrap().len(), 1);
}

fn git_en(directorio: &Path, argumentos: &[&str]) {
    let salida = std::process::Command::new("git")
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
}

fn clon_configurado(dir: &DirTemporal, remoto: &str, nombre: &str) -> PathBuf {
    git_en(&dir.0, &["clone", "--quiet", remoto, nombre]);
    let ruta = dir.ruta(nombre);
    git_en(
        &ruta,
        &["config", "user.email", "pruebas@cuentasclaras.local"],
    );
    git_en(&ruta, &["config", "user.name", "Prueba"]);
    ruta
}

#[test]
fn sincronizar_git_entre_dos_libros_converge_y_es_idempotente() {
    let dir = DirTemporal::nueva();
    let remoto = dir.ruta("remoto.git");
    git_en(
        &dir.0,
        &["init", "--bare", "--quiet", remoto.to_str().unwrap()],
    );
    let remoto_texto = remoto.to_string_lossy().into_owned();

    let clon_a = clon_configurado(&dir, &remoto_texto, "clon-a");
    let clon_b = clon_configurado(&dir, &remoto_texto, "clon-b");

    let origen = repositorio_con_un_evento(&dir.ruta("origen.db"));
    let destino = repositorio_vacio(&dir.ruta("destino.db"));
    let serializador = SerializadorLibroPlano::new();
    let cifrador = CifradorRespaldoAesGcm::new();
    let reloj = RelojFijo;
    let frase = "frase-sincronizacion-git-123";
    let configuracion = ConfigRespaldoDTO {
        tipo: "git".to_string(),
        ruta_o_url: remoto_texto,
        ruta_llave_ssh: None,
        frase_llave_ssh: None,
    };

    assert_eq!(
        sincronizar_git_libro_impl(
            &ConfigRespaldoDTO {
                tipo: "carpeta".to_string(),
                ..configuracion.clone()
            },
            None,
            frase,
            &clon_a,
            &origen,
            &serializador,
            &cifrador,
            &reloj,
        )
        .unwrap_err(),
        "El tipo de destino debe ser \"git\"."
    );
    assert_eq!(
        sincronizar_git_libro_impl(
            &ConfigRespaldoDTO {
                ruta_o_url: String::new(),
                ..configuracion.clone()
            },
            None,
            frase,
            &clon_a,
            &origen,
            &serializador,
            &cifrador,
            &reloj,
        )
        .unwrap_err(),
        "La URL del repositorio no puede estar vacía."
    );

    let primero = sincronizar_git_libro_impl(
        &configuracion,
        None,
        frase,
        &clon_a,
        &origen,
        &serializador,
        &cifrador,
        &reloj,
    )
    .unwrap();
    assert!(primero.exitoso);
    assert_eq!(primero.eventos_enviados, 1);
    assert_eq!(primero.eventos_recibidos, 0);

    let segundo = sincronizar_git_libro_impl(
        &configuracion,
        None,
        frase,
        &clon_b,
        &destino,
        &serializador,
        &cifrador,
        &reloj,
    )
    .unwrap();
    assert_eq!(segundo.eventos_recibidos, 1);
    assert_eq!(segundo.eventos_enviados, 0);

    let tercero = sincronizar_git_libro_impl(
        &configuracion,
        None,
        frase,
        &clon_a,
        &origen,
        &serializador,
        &cifrador,
        &reloj,
    )
    .unwrap();
    assert_eq!(tercero.eventos_enviados, 0);
    assert_eq!(tercero.eventos_recibidos, 0);

    let cuarto = sincronizar_git_libro_impl(
        &configuracion,
        None,
        frase,
        &clon_b,
        &destino,
        &serializador,
        &cifrador,
        &reloj,
    )
    .unwrap();
    assert_eq!(cuarto.eventos_enviados, 0);
    assert_eq!(cuarto.eventos_recibidos, 0);

    assert_eq!(
        origen.listar_eventos_ordenados().unwrap(),
        destino.listar_eventos_ordenados().unwrap()
    );
}

#[test]
fn acepta_urls_ssh_con_cualquier_usuario_y_rechaza_otros_destinos() {
    assert!(es_url_ssh("git@example.com:usuario/repositorio.git"));
    assert!(es_url_ssh("equipo@example.com:repositorios/libro.git"));
    assert!(es_url_ssh("ssh://equipo@example.com:2222/repositorios/libro.git"));
    assert!(!es_url_ssh("https://example.com/repositorio.git"));
    assert!(!es_url_ssh("C:\\datos\\repositorio.git"));
    assert!(!es_url_ssh("example.com:repositorio.git"));
}

#[test]
fn valida_la_url_ssh_y_la_llave_privada_antes_de_guardar() {    let dir = DirTemporal::nueva();
    let llave = dir.ruta("id_ed25519");
    std::fs::write(&llave, "llave-de-prueba").unwrap();
    let llave_texto = llave.to_string_lossy().into_owned();

    let https = ConfigRespaldoDTO {
        tipo: "git".to_string(),
        ruta_o_url: "https://example.com/repo.git".to_string(),
        ruta_llave_ssh: Some(llave_texto.clone()),
        frase_llave_ssh: None,
    };
    assert!(normalizar_destino(https).unwrap_err().contains("URL SSH"));

    let sin_llave = ConfigRespaldoDTO {
        tipo: "git".to_string(),
        ruta_o_url: "git@example.com:usuario/repositorio.git".to_string(),
        ruta_llave_ssh: None,
        frase_llave_ssh: None,
    };
    assert_eq!(
        normalizar_destino(sin_llave).unwrap_err(),
        "Selecciona la llave SSH privada de este perfil."
    );

    let llave_inexistente = ConfigRespaldoDTO {
        tipo: "git".to_string(),
        ruta_o_url: "git@example.com:usuario/repositorio.git".to_string(),
        ruta_llave_ssh: Some("C:\\no\\existe\\id_ed25519".to_string()),
        frase_llave_ssh: None,
    };
    assert!(
        normalizar_destino(llave_inexistente)
            .unwrap_err()
            .contains("No se encontró la llave SSH")
    );

    let (tipo, ruta, llave, frase) = normalizar_destino(ConfigRespaldoDTO {
        tipo: "git".to_string(),
        ruta_o_url: "git@example.com:usuario/repositorio.git".to_string(),
        ruta_llave_ssh: Some(llave_texto.clone()),
        frase_llave_ssh: Some("  frase-secreta  ".to_string()),
    })
    .unwrap();
    assert_eq!(tipo, "git");
    assert_eq!(ruta, "git@example.com:usuario/repositorio.git");
    assert_eq!(llave, Some(llave_texto.clone()));
    assert_eq!(frase.as_deref(), Some("frase-secreta"));

    let (_, ruta, _, _) = normalizar_destino(ConfigRespaldoDTO {
        tipo: "git".to_string(),
        ruta_o_url: "equipo@example.com:repositorios/libro.git".to_string(),
        ruta_llave_ssh: Some(llave_texto.clone()),
        frase_llave_ssh: None,
    })
    .unwrap();
    assert_eq!(ruta, "equipo@example.com:repositorios/libro.git");

    let (_, ruta, _, _) = normalizar_destino(ConfigRespaldoDTO {
        tipo: "git".to_string(),
        ruta_o_url: "ssh://equipo@example.com:2222/repositorios/libro.git".to_string(),
        ruta_llave_ssh: Some(llave_texto),
        frase_llave_ssh: None,
    })
    .unwrap();
    assert_eq!(ruta, "ssh://equipo@example.com:2222/repositorios/libro.git");

    let (tipo, _, llave, frase) = normalizar_destino(ConfigRespaldoDTO {
        tipo: "carpeta".to_string(),
        ruta_o_url: "C:\\datos\\compartida".to_string(),
        ruta_llave_ssh: Some("ignorada".to_string()),
        frase_llave_ssh: Some("ignorada".to_string()),
    })
    .unwrap();
    assert_eq!(tipo, "carpeta");
    assert!(llave.is_none());
    assert!(frase.is_none());
}
