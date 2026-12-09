//! Integración del libro de presupuestos entre instalaciones locales (Entrega 9).
//! Usa SQLite, el serializador y el transporte por carpeta reales.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use aplicacion::casos_uso::sincronizar_libro;
use aplicacion::puertos::{
    CifradorRespaldo, Reloj, RepositorioEventos, RepositorioPresupuestos, SerializadorLibro,
};
use contrato::presupuesto::DefinirPresupuestoRequest;
use infraestructura::{
    RepositorioEventosSqlite, RepositorioPresupuestosSqlite, SerializadorLibroPlano,
    TransporteCarpeta, bd,
};
use uuid::Uuid;

const CATEGORIA: &str = "00000000-0000-0000-0000-000000000001";

struct CarpetaTemporal(PathBuf);
impl CarpetaTemporal {
    fn nueva() -> Self {
        let ruta = std::env::temp_dir().join(format!("cc-e9-sync-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }
}
impl Drop for CarpetaTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Dispositivo {
    eventos: RepositorioEventosSqlite,
    presupuestos: RepositorioPresupuestosSqlite,
}
impl Dispositivo {
    fn nuevo(ruta: &Path, id: &str) -> Self {
        let conexion = bd::abrir(ruta).unwrap();
        conexion.execute(
            "INSERT INTO perfiles_locales (id, usuario_auth_id, creado_en) VALUES ('perfil-prueba', 'auth-prueba', '2026-11-01T00:00:00Z')", [],
        ).unwrap();
        conexion
            .execute(
                "UPDATE meta SET valor = 'perfil-prueba' WHERE clave = 'perfil_activo'",
                [],
            )
            .unwrap();
        conexion
            .execute(
                "INSERT OR REPLACE INTO meta (clave, valor) VALUES ('dispositivo', ?1)",
                [id],
            )
            .unwrap();
        Self {
            eventos: RepositorioEventosSqlite::new(conexion),
            presupuestos: RepositorioPresupuestosSqlite::new(bd::abrir(ruta).unwrap()),
        }
    }
    fn definir(&self, limite: i64, mes: &str) {
        self.presupuestos
            .definir(
                &DefinirPresupuestoRequest {
                    categoria_id: CATEGORIA.into(),
                    limite,
                    umbral_porcentaje: 80,
                    mes: mes.into(),
                },
                "VES",
            )
            .unwrap();
    }
}

// El transporte se prueba con bytes opacos; la criptografía tiene su propia suite.
struct CifradorPrueba;
impl CifradorRespaldo for CifradorPrueba {
    fn cifrar(&self, datos: &[u8], _: &str) -> Result<Vec<u8>, String> {
        Ok(datos.to_vec())
    }
    fn descifrar(&self, datos: &[u8], _: &str) -> Result<Vec<u8>, String> {
        Ok(datos.to_vec())
    }
}
struct RelojPrueba(AtomicU64);
impl Reloj for RelojPrueba {
    fn ahora(&self) -> chrono::DateTime<chrono::Utc> {
        let base = chrono::DateTime::parse_from_rfc3339("2026-12-01T00:00:00Z")
            .expect("fecha base válida")
            .with_timezone(&chrono::Utc);
        let segundo = self.0.fetch_add(1, Ordering::Relaxed) as i64;
        base + chrono::Duration::seconds(segundo)
    }
}

fn sincronizar(
    dispositivo: &Dispositivo,
    destino: &TransporteCarpeta,
    reloj: &RelojPrueba,
) -> aplicacion::puertos::ReporteSincronizacionLibro {
    sincronizar_libro::ejecutar(
        destino,
        "prueba",
        &dispositivo.eventos,
        &SerializadorLibroPlano::new(),
        &CifradorPrueba,
        reloj,
    )
    .unwrap()
}

#[test]
fn presupuestos_creados_en_dos_dispositivos_convergen_sin_duplicarse() {
    probar_orden(true);
    probar_orden(false);
}

fn probar_orden(a_primero: bool) {
    let temp = CarpetaTemporal::nueva();
    let a = Dispositivo::nuevo(&temp.0.join("a.sqlite"), "a");
    let b = Dispositivo::nuevo(&temp.0.join("b.sqlite"), "b");
    let destino = TransporteCarpeta::new(temp.0.join("compartida"));
    let reloj = RelojPrueba(AtomicU64::new(0));
    a.definir(6_000_000_000_000, "2026-11");
    b.definir(7_000_000_000_000, "2026-12");

    let (primero, segundo) = if a_primero { (&a, &b) } else { (&b, &a) };
    sincronizar(primero, &destino, &reloj);
    sincronizar(segundo, &destino, &reloj);
    sincronizar(primero, &destino, &reloj);
    let antes = a.eventos.listar_eventos_ordenados().unwrap();
    assert_eq!(antes, b.eventos.listar_eventos_ordenados().unwrap());
    assert_eq!(
        antes
            .iter()
            .filter(|e| e.tipo == "PresupuestoDefinido")
            .count(),
        2
    );
    assert_eq!(
        a.presupuestos.obtener_para_mes("2026-11").unwrap()[0].limite,
        6_000_000_000_000
    );
    assert_eq!(
        b.presupuestos.obtener_para_mes("2026-12").unwrap()[0].limite,
        7_000_000_000_000
    );
    let repeticion = sincronizar(&b, &destino, &reloj);
    assert_eq!(repeticion.eventos_recibidos, 0);
    assert_eq!(repeticion.eventos_enviados, 0);
    assert_eq!(antes, b.eventos.listar_eventos_ordenados().unwrap());
}

#[test]
fn exportacion_plana_conserva_los_campos_del_evento_de_presupuesto() {
    let temp = CarpetaTemporal::nueva();
    let dispositivo = Dispositivo::nuevo(&temp.0.join("origen.sqlite"), "a");
    dispositivo.definir(6_000_000_000_000, "2026-11");
    let eventos = dispositivo.eventos.listar_eventos_ordenados().unwrap();
    let serializador = SerializadorLibroPlano::new();
    let archivo = serializador
        .serializar_plano("a", "2026-12-01T00:00:00Z", &eventos)
        .unwrap();
    let libro = serializador.deserializar_plano(&archivo).unwrap();
    assert_eq!(libro.eventos, eventos);
    let presupuesto = libro
        .eventos
        .iter()
        .find(|e| e.tipo == "PresupuestoDefinido")
        .unwrap();
    let datos: serde_json::Value = serde_json::from_str(&presupuesto.datos_canonicos).unwrap();
    assert_eq!(datos["categoria_id"], CATEGORIA);
    assert_eq!(datos["limite"], 6_000_000_000_000_i64);
    assert_eq!(datos["umbral_porcentaje"], 80);
    assert_eq!(datos["mes"], "2026-11");
    assert_eq!(datos["moneda_base"], "VES");
}

#[test]
fn conflicto_de_id_en_presupuesto_se_rechaza_sin_perder_el_original() {
    let temp = CarpetaTemporal::nueva();
    let dispositivo = Dispositivo::nuevo(&temp.0.join("local.sqlite"), "a");
    dispositivo.definir(6_000_000_000_000, "2026-11");
    let antes = dispositivo.eventos.listar_eventos_ordenados().unwrap();
    let mut conflicto = antes
        .iter()
        .find(|e| e.tipo == "PresupuestoDefinido")
        .unwrap()
        .clone();
    let mut datos: serde_json::Value = serde_json::from_str(&conflicto.datos_canonicos).unwrap();
    datos["limite"] = 1.into();
    conflicto.datos_canonicos = serde_json::to_string(&datos).unwrap();
    let resultado = dispositivo
        .eventos
        .fusionar_lote_transaccional(&[conflicto])
        .unwrap();
    assert_eq!(resultado.insertados, 0);
    assert_eq!(resultado.rechazados.len(), 1);
    assert_eq!(
        dispositivo.eventos.listar_eventos_ordenados().unwrap(),
        antes
    );
    assert_eq!(
        dispositivo
            .presupuestos
            .obtener_para_mes("2026-11")
            .unwrap()[0]
            .limite,
        6_000_000_000_000
    );
}

#[test]
fn se_puede_definir_un_presupuesto_con_perfil_local_sin_autenticacion() {
    let temp = CarpetaTemporal::nueva();
    let conexion = bd::abrir(&temp.0.join("sin-sesion.sqlite")).unwrap();
    assert_eq!(
        bd::obtener_perfil_activo(&conexion).unwrap().as_deref(),
        Some(bd::PERFIL_LEGADO_ID)
    );
    let repo = RepositorioPresupuestosSqlite::new(conexion);
    let resultado = repo.definir(
        &DefinirPresupuestoRequest {
            categoria_id: CATEGORIA.into(),
            limite: 6_000_000_000_000,
            umbral_porcentaje: 80,
            mes: "2026-11".into(),
        },
        "VES",
    );
    assert!(
        resultado.is_ok(),
        "RNF-03 exige trabajar sin sesión: {resultado:?}"
    );
}

#[test]
fn cambios_concurrentes_del_mismo_mes_convergen_en_ambos_ordenes() {
    let temp = CarpetaTemporal::nueva();
    let a = Dispositivo::nuevo(&temp.0.join("concurrente-a.sqlite"), "a");
    let b = Dispositivo::nuevo(&temp.0.join("concurrente-b.sqlite"), "b");
    a.definir(6_000_000_000_000, "2026-11");
    b.definir(7_000_000_000_000, "2026-11");
    let eventos_a = a.eventos.listar_eventos_ordenados().unwrap();
    let eventos_b = b.eventos.listar_eventos_ordenados().unwrap();

    let informe_a = a.eventos.fusionar_lote_transaccional(&eventos_b).unwrap();
    let informe_b = b.eventos.fusionar_lote_transaccional(&eventos_a).unwrap();
    assert!(informe_a.rechazados.is_empty());
    assert!(informe_b.rechazados.is_empty());
    assert_eq!(
        a.eventos.listar_eventos_ordenados().unwrap(),
        b.eventos.listar_eventos_ordenados().unwrap()
    );
    let a_estado = a.presupuestos.obtener_para_mes("2026-11").unwrap();
    let b_estado = b.presupuestos.obtener_para_mes("2026-11").unwrap();
    assert_eq!(a_estado.len(), 1);
    assert_eq!(b_estado.len(), 1);
    assert_eq!(a_estado[0].id, b_estado[0].id);
    assert_eq!(a_estado[0].limite, b_estado[0].limite);
}

#[test]
fn eventos_de_categorias_se_exportan_con_los_campos_reales() {
    use aplicacion::puertos::RepositorioCategorias;
    use contrato::categoria::{
        ArchivarCategoriaRequest, EliminarCategoriaRequest, RenombrarCategoriaRequest,
    };
    use dominio::categoria::{Categoria, TipoCategoria};
    use infraestructura::RepositorioCategoriasSqlite;

    let temp = CarpetaTemporal::nueva();
    let ruta = temp.0.join("categorias.sqlite");
    let dispositivo = Dispositivo::nuevo(&ruta, "a");
    let categorias = RepositorioCategoriasSqlite::new(bd::abrir(&ruta).unwrap());
    let crear = |id: u128, nombre: &str| Categoria {
        id: Uuid::from_u128(id),
        nombre: nombre.into(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(Uuid::from_u128(1)),
        archivada: false,
    };
    let mercado = crear(901, "Mercado");
    let temporal = crear(902, "Temporal");
    categorias.guardar_categoria(&mercado).unwrap();
    categorias
        .renombrar_categoria(&RenombrarCategoriaRequest {
            categoria_id: mercado.id.to_string(),
            nuevo_nombre: "Mercado semanal".into(),
        })
        .unwrap();
    categorias
        .archivar_categoria(&ArchivarCategoriaRequest {
            categoria_id: mercado.id.to_string(),
        })
        .unwrap();
    categorias.guardar_categoria(&temporal).unwrap();
    categorias
        .eliminar_categoria(&EliminarCategoriaRequest {
            categoria_id: temporal.id.to_string(),
        })
        .unwrap();

    let serializador = SerializadorLibroPlano::new();
    let eventos = dispositivo.eventos.listar_eventos_ordenados().unwrap();
    let bytes = serializador
        .serializar_plano("a", "2026-12-01T00:00:00Z", &eventos)
        .unwrap();
    let exportados = serializador.deserializar_plano(&bytes).unwrap().eventos;
    assert_eq!(eventos, exportados);
    let buscar = |tipo: &str, id: Uuid| -> serde_json::Value {
        let evento =
            exportados
                .iter()
                .find(|evento| {
                    evento.tipo == tipo
                        && serde_json::from_str::<serde_json::Value>(&evento.datos_canonicos)
                            .unwrap()["id"]
                            == id.to_string()
                })
                .unwrap();
        serde_json::from_str(&evento.datos_canonicos).unwrap()
    };
    let creacion = buscar("CategoriaCreada", mercado.id);
    assert_eq!(creacion["nombre"], "Mercado");
    assert_eq!(creacion["tipo"], "Gasto");
    assert_eq!(creacion["padre_id"], Uuid::from_u128(1).to_string());
    assert!(creacion["creada_en"].as_str().is_some());
    assert_eq!(
        buscar("CategoriaRenombrada", mercado.id)["nuevo_nombre"],
        "Mercado semanal"
    );
    assert_eq!(
        buscar("CategoriaArchivada", mercado.id)["id"],
        mercado.id.to_string()
    );
    assert_eq!(
        buscar("CategoriaEliminada", temporal.id)["id"],
        temporal.id.to_string()
    );
}

#[test]
fn hermanas_duplicadas_creadas_offline_se_conservan_en_ambos_dispositivos() {
    use aplicacion::puertos::RepositorioCategorias;
    use dominio::categoria::{Categoria, TipoCategoria};
    use infraestructura::RepositorioCategoriasSqlite;

    let temp = CarpetaTemporal::nueva();
    let ruta_a = temp.0.join("hermanas-a.sqlite");
    let ruta_b = temp.0.join("hermanas-b.sqlite");
    let a = Dispositivo::nuevo(&ruta_a, "a");
    let b = Dispositivo::nuevo(&ruta_b, "b");
    let categoria = |id| Categoria {
        id: Uuid::from_u128(id),
        nombre: "Mercado".into(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(Uuid::from_u128(1)),
        archivada: false,
    };
    let cat_a = categoria(910);
    let cat_b = categoria(911);
    let repo_a = RepositorioCategoriasSqlite::new(bd::abrir(&ruta_a).unwrap());
    let repo_b = RepositorioCategoriasSqlite::new(bd::abrir(&ruta_b).unwrap());
    repo_a.guardar_categoria(&cat_a).unwrap();
    repo_b.guardar_categoria(&cat_b).unwrap();
    let eventos_a = a.eventos.listar_eventos_ordenados().unwrap();
    let eventos_b = b.eventos.listar_eventos_ordenados().unwrap();
    a.eventos
        .fusionar_lote_transaccional(&eventos_b)
        .expect("la fusión debe conservar ambas hermanas");
    b.eventos
        .fusionar_lote_transaccional(&eventos_a)
        .expect("la fusión debe conservar ambas hermanas");
    for repo in [&repo_a, &repo_b] {
        let lista = repo.listar_dtos().unwrap();
        assert!(lista.iter().any(|c| c.id == cat_a.id.to_string()));
        assert!(lista.iter().any(|c| c.id == cat_b.id.to_string()));
    }
}
