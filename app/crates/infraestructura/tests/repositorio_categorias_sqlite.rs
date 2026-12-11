use rusqlite::{Connection, params};

use aplicacion::puertos::{RepositorioCategorias, RepositorioEventos};
use contrato::categoria::{
    ArchivarCategoriaRequest, DesarchivarCategoriaRequest, EliminarCategoriaRequest,
    RenombrarCategoriaRequest, TipoCategoriaDTO,
};
use dominio::categoria::{Categoria, TipoCategoria};
use infraestructura::bd;
use infraestructura::{RepositorioCategoriasSqlite, RepositorioEventosSqlite};
use uuid::Uuid;

fn crear_repositorio() -> RepositorioCategoriasSqlite {
    let mut conexion = Connection::open_in_memory().expect("No se pudo crear SQLite en memoria");

    bd::migrar(&mut conexion).expect("No se pudieron ejecutar las migraciones");

    RepositorioCategoriasSqlite::new(conexion)
}

#[test]
fn guarda_categoria_nueva() {
    let repositorio = crear_repositorio();

    let categoria = Categoria {
        id: Uuid::from_u128(5000),
        nombre: "Mascotas".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };

    let dto = repositorio
        .guardar_categoria(&categoria)
        .expect("La categoría debería guardarse");

    assert_eq!(dto.id, categoria.id.to_string());
    assert_eq!(dto.nombre, "Mascotas");
    assert_eq!(dto.padre_id, None);
    assert!(!dto.archivada);
    assert!(!dto.creada_en.is_empty());

    let categorias = repositorio
        .obtener_categorias()
        .expect("Las categorías deberían recuperarse");

    assert!(
        categorias
            .iter()
            .any(|item| { item.id == categoria.id && item.nombre == "Mascotas" })
    );
}

#[test]
fn obtiene_categoria_archivada_por_id_con_su_padre() {
    let repositorio = crear_repositorio();

    let padre = Categoria {
        id: Uuid::from_u128(5100),
        nombre: "Padre de prueba".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija = Categoria {
        id: Uuid::from_u128(5101),
        nombre: "Hija de prueba".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre.id),
        archivada: false,
    };

    repositorio
        .guardar_categoria(&padre)
        .expect("El padre debería guardarse");
    let hija_dto = repositorio
        .guardar_categoria(&hija)
        .expect("La hija debería guardarse");
    assert_eq!(hija_dto.padre_id, Some(padre.id.to_string()));

    {
        let conexion = repositorio.conexion.lock().unwrap();
        conexion
            .execute(
                "UPDATE categoria
                 SET padre_id = ?1, archivada = 1
                 WHERE id = ?2",
                params![padre.id.to_string(), hija.id.to_string()],
            )
            .expect("La categoría debería actualizarse");
    }

    let dto = repositorio
        .obtener_dto_por_id(&hija.id.to_string())
        .expect("La consulta debería funcionar")
        .expect("La categoría debería existir");

    assert_eq!(dto.nombre, "Hija de prueba");
    assert_eq!(dto.tipo, TipoCategoriaDTO::Gasto);
    assert_eq!(dto.padre_id, Some(padre.id.to_string()));
    assert!(dto.archivada);
    assert!(
        repositorio
            .obtener_categorias()
            .unwrap()
            .iter()
            .any(|categoria| categoria.id == hija.id && categoria.archivada)
    );

    assert!(
        repositorio
            .obtener_dto_por_id(&Uuid::from_u128(9999).to_string())
            .expect("La consulta debería funcionar")
            .is_none()
    );
}

#[test]
fn sqlite_permite_duplicados_de_categoria_por_nombre() {
    let repositorio = crear_repositorio();

    let primera = Categoria {
        id: Uuid::from_u128(5001),
        nombre: "Mascotas".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };

    let segunda = Categoria {
        id: Uuid::from_u128(5002),
        nombre: "mascotas".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };

    repositorio
        .guardar_categoria(&primera)
        .expect("La primera categoría debería guardarse");

    repositorio
        .guardar_categoria(&segunda)
        .expect("La proyección SQLite debe permitir nombres duplicados");

    let conexion = repositorio.conexion.lock().unwrap();
    let cantidad: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM categoria WHERE nombre IN ('Mascotas', 'mascotas')",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(cantidad, 2);
}

#[test]
fn permite_mismo_nombre_en_tipos_diferentes() {
    let repositorio = crear_repositorio();

    let gasto = Categoria {
        id: Uuid::from_u128(5003),
        nombre: "Premio".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };

    let ingreso = Categoria {
        id: Uuid::from_u128(5004),
        nombre: "premio".to_string(),
        tipo: TipoCategoria::Ingreso,
        padre_id: None,
        archivada: false,
    };

    repositorio
        .guardar_categoria(&gasto)
        .expect("La categoría de gasto debería guardarse");

    repositorio
        .guardar_categoria(&ingreso)
        .expect("La categoría de ingreso debería guardarse");
}

#[test]
fn guarda_subcategoria_con_padre_y_persiste_el_dato_en_el_evento() {
    let repositorio = crear_repositorio();
    let padre = Categoria {
        id: Uuid::from_u128(5100),
        nombre: "Hogar".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    repositorio.guardar_categoria(&padre).unwrap();
    let hija = Categoria {
        id: Uuid::from_u128(5101),
        nombre: "Servicios".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre.id),
        archivada: false,
    };

    let dto = repositorio.guardar_categoria(&hija).unwrap();
    assert_eq!(dto.padre_id.as_deref(), Some(padre.id.to_string().as_str()));

    let conexion = repositorio.conexion.lock().unwrap();
    let padre_evento: String = conexion
        .query_row(
            "SELECT json_extract(datos, '$.padre_id')
             FROM eventos WHERE tipo = 'CategoriaCreada'
             AND json_extract(datos, '$.id') = ?1",
            [hija.id.to_string()],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(padre_evento, padre.id.to_string());
}

#[test]
fn permite_el_mismo_nombre_de_subcategoria_bajo_padres_distintos() {
    let repositorio = crear_repositorio();
    let padre_casa = Categoria {
        id: Uuid::from_u128(5150),
        nombre: "Casa".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let padre_trabajo = Categoria {
        id: Uuid::from_u128(5151),
        nombre: "Trabajo".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    repositorio.guardar_categoria(&padre_casa).unwrap();
    repositorio.guardar_categoria(&padre_trabajo).unwrap();
    let casa = Categoria {
        id: Uuid::from_u128(5152),
        nombre: "Servicios".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre_casa.id),
        archivada: false,
    };
    let trabajo = Categoria {
        id: Uuid::from_u128(5153),
        nombre: "Servicios".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre_trabajo.id),
        archivada: false,
    };

    repositorio.guardar_categoria(&casa).unwrap();
    repositorio.guardar_categoria(&trabajo).unwrap();
}

#[test]
fn archivar_raiz_oculta_tambien_sus_subcategorias_y_conserva_su_visibilidad_historica() {
    let repositorio = crear_repositorio();
    let padre = Categoria {
        id: Uuid::from_u128(5200),
        nombre: "Hogar".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija = Categoria {
        id: Uuid::from_u128(5201),
        nombre: "Servicios".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre.id),
        archivada: false,
    };
    repositorio.guardar_categoria(&padre).unwrap();
    repositorio.guardar_categoria(&hija).unwrap();

    repositorio
        .archivar_categoria(&ArchivarCategoriaRequest {
            categoria_id: padre.id.to_string(),
        })
        .unwrap();

    let activas = repositorio.listar_dtos().unwrap();
    assert!(!activas.iter().any(|categoria| {
        categoria.id == padre.id.to_string() || categoria.id == hija.id.to_string()
    }));
    let historicas = repositorio.listar_dtos_incluyendo_archivadas().unwrap();
    assert!(
        historicas
            .iter()
            .filter(|categoria| {
                categoria.id == padre.id.to_string() || categoria.id == hija.id.to_string()
            })
            .all(|categoria| categoria.archivada)
    );
}

#[test]
fn desarchivar_raiz_restaura_tambien_sus_subcategorias() {
    let repositorio = crear_repositorio();
    let padre = Categoria {
        id: Uuid::from_u128(5210),
        nombre: "Viajes".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija = Categoria {
        id: Uuid::from_u128(5211),
        nombre: "Hospedaje".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre.id),
        archivada: false,
    };
    repositorio.guardar_categoria(&padre).unwrap();
    repositorio.guardar_categoria(&hija).unwrap();
    repositorio
        .archivar_categoria(&ArchivarCategoriaRequest {
            categoria_id: padre.id.to_string(),
        })
        .unwrap();

    let restaurada = repositorio
        .desarchivar_categoria(&DesarchivarCategoriaRequest {
            categoria_id: padre.id.to_string(),
        })
        .unwrap();

    assert!(!restaurada.archivada);
    let activas = repositorio.listar_dtos().unwrap();
    assert!(
        activas
            .iter()
            .any(|categoria| categoria.id == padre.id.to_string())
    );
    assert!(
        activas
            .iter()
            .any(|categoria| categoria.id == hija.id.to_string())
    );
    let conexion = repositorio.conexion.lock().unwrap();
    let cantidad_eventos: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM eventos WHERE tipo = 'CategoriaDesarchivada'
             AND json_extract(datos, '$.id') = ?1",
            [padre.id.to_string()],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(cantidad_eventos, 1);
}

#[test]
fn no_desarchiva_si_ya_existe_una_hermana_activa_equivalente() {
    let repositorio = crear_repositorio();
    let archivada = Categoria {
        id: Uuid::from_u128(5220),
        nombre: "Café".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    repositorio.guardar_categoria(&archivada).unwrap();
    repositorio
        .archivar_categoria(&ArchivarCategoriaRequest {
            categoria_id: archivada.id.to_string(),
        })
        .unwrap();

    let activa = Categoria {
        id: Uuid::from_u128(5221),
        nombre: "Cafe".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    repositorio.guardar_categoria(&activa).unwrap();

    let error = repositorio
        .desarchivar_categoria(&DesarchivarCategoriaRequest {
            categoria_id: archivada.id.to_string(),
        })
        .unwrap_err();
    assert!(error.contains("categoría hermana activa"));
    let dto = repositorio
        .obtener_dto_por_id(&archivada.id.to_string())
        .unwrap()
        .unwrap();
    assert!(dto.archivada);
}

#[test]
fn no_desarchiva_subcategoria_mientras_su_padre_siga_archivado() {
    let repositorio = crear_repositorio();
    let padre = Categoria {
        id: Uuid::from_u128(5230),
        nombre: "Jardín".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija = Categoria {
        id: Uuid::from_u128(5231),
        nombre: "Plantas".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre.id),
        archivada: false,
    };
    repositorio.guardar_categoria(&padre).unwrap();
    repositorio.guardar_categoria(&hija).unwrap();
    repositorio
        .archivar_categoria(&ArchivarCategoriaRequest {
            categoria_id: padre.id.to_string(),
        })
        .unwrap();

    let error = repositorio
        .desarchivar_categoria(&DesarchivarCategoriaRequest {
            categoria_id: hija.id.to_string(),
        })
        .unwrap_err();

    assert!(error.contains("categoría padre"));
}

#[test]
fn renombrar_actualiza_la_proyeccion_y_registra_el_evento() {
    let repositorio = crear_repositorio();
    let categoria = Categoria {
        id: Uuid::from_u128(5250),
        nombre: "Jardinería".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    repositorio.guardar_categoria(&categoria).unwrap();

    let dto = repositorio
        .renombrar_categoria(&RenombrarCategoriaRequest {
            categoria_id: categoria.id.to_string(),
            nuevo_nombre: "Plantas y jardín".to_string(),
        })
        .unwrap();

    assert_eq!(dto.nombre, "Plantas y jardín");
    let conexion = repositorio.conexion.lock().unwrap();
    let evento: String = conexion
        .query_row(
            "SELECT json_extract(datos, '$.nuevo_nombre')
             FROM eventos WHERE tipo = 'CategoriaRenombrada'
             AND json_extract(datos, '$.id') = ?1",
            [categoria.id.to_string()],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(evento, "Plantas y jardín");
}

#[test]
fn reconstruye_eventos_de_ciclo_de_vida_de_categoria() {
    let ruta = std::env::temp_dir().join(format!("categorias-eventos-{}.db", Uuid::new_v4()));
    let categorias = RepositorioCategoriasSqlite::new(bd::abrir(&ruta).unwrap());
    let archivada = Categoria {
        id: Uuid::from_u128(5260),
        nombre: "Casa".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija_archivada = Categoria {
        id: Uuid::from_u128(5261),
        nombre: "Limpieza".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(archivada.id),
        archivada: false,
    };
    categorias.guardar_categoria(&archivada).unwrap();
    categorias.guardar_categoria(&hija_archivada).unwrap();
    categorias
        .renombrar_categoria(&RenombrarCategoriaRequest {
            categoria_id: hija_archivada.id.to_string(),
            nuevo_nombre: "Limpieza del hogar".to_string(),
        })
        .unwrap();
    categorias
        .archivar_categoria(&ArchivarCategoriaRequest {
            categoria_id: archivada.id.to_string(),
        })
        .unwrap();
    categorias
        .desarchivar_categoria(&DesarchivarCategoriaRequest {
            categoria_id: archivada.id.to_string(),
        })
        .unwrap();

    let eliminada = Categoria {
        id: Uuid::from_u128(5262),
        nombre: "Temporal".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija_eliminada = Categoria {
        id: Uuid::from_u128(5263),
        nombre: "Temporal hija".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(eliminada.id),
        archivada: false,
    };
    categorias.guardar_categoria(&eliminada).unwrap();
    categorias.guardar_categoria(&hija_eliminada).unwrap();
    categorias
        .eliminar_categoria(&EliminarCategoriaRequest {
            categoria_id: hija_eliminada.id.to_string(),
        })
        .unwrap();
    categorias
        .eliminar_categoria(&EliminarCategoriaRequest {
            categoria_id: eliminada.id.to_string(),
        })
        .unwrap();
    drop(categorias);

    let eventos = RepositorioEventosSqlite::new(bd::abrir(&ruta).unwrap());
    eventos.reconstruir_proyecciones_desde_eventos().unwrap();
    drop(eventos);
    let reconstruidas = RepositorioCategoriasSqlite::new(bd::abrir(&ruta).unwrap());
    let activas = reconstruidas.listar_dtos().unwrap();
    assert!(
        activas
            .iter()
            .any(|categoria| categoria.id == archivada.id.to_string())
    );
    assert!(
        activas
            .iter()
            .any(|categoria| categoria.id == hija_archivada.id.to_string())
    );
    drop(reconstruidas);

    let categorias = RepositorioCategoriasSqlite::new(bd::abrir(&ruta).unwrap());
    let historial = categorias.listar_dtos_incluyendo_archivadas().unwrap();
    let archivada_dto = historial
        .iter()
        .find(|categoria| categoria.id == archivada.id.to_string())
        .unwrap();
    let hija_archivada_dto = historial
        .iter()
        .find(|categoria| categoria.id == hija_archivada.id.to_string())
        .unwrap();
    assert!(!archivada_dto.archivada);
    assert!(!hija_archivada_dto.archivada);
    assert_eq!(hija_archivada_dto.nombre, "Limpieza del hogar");
    assert!(
        historial
            .iter()
            .all(|categoria| categoria.id != eliminada.id.to_string()
                && categoria.id != hija_eliminada.id.to_string())
    );
    drop(categorias);
    let _ = std::fs::remove_file(&ruta);
    let _ = std::fs::remove_file(ruta.with_extension("db-wal"));
    let _ = std::fs::remove_file(ruta.with_extension("db-shm"));
}

#[test]
fn eliminar_bloquea_categorias_usadas_y_permite_categorias_sin_uso() {
    let repositorio = crear_repositorio();
    let padre = Categoria {
        id: Uuid::from_u128(5300),
        nombre: "Hogar".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija = Categoria {
        id: Uuid::from_u128(5301),
        nombre: "Servicios".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(padre.id),
        archivada: false,
    };
    repositorio.guardar_categoria(&padre).unwrap();
    repositorio.guardar_categoria(&hija).unwrap();
    {
        let conexion = repositorio.conexion.lock().unwrap();
        conexion
            .execute(
                "INSERT INTO eventos (id, tipo, registrado_en, dispositivo, datos)
                 VALUES ('evento-movimiento-categoria', 'MovimientoRegistrado',
                         '2026-12-01T10:00:00Z', 'prueba',
                         json_object('categoria_id', ?1))",
                params![hija.id.to_string()],
            )
            .unwrap();
    }

    let error = repositorio
        .eliminar_categoria(&EliminarCategoriaRequest {
            categoria_id: padre.id.to_string(),
        })
        .unwrap_err();
    assert!(error.contains("fue utilizada"));
    assert_eq!(repositorio.listar_dtos().unwrap().len(), 13);

    let sin_historial = Categoria {
        id: Uuid::from_u128(5302),
        nombre: "Jardín".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    let hija_sin_historial = Categoria {
        id: Uuid::from_u128(5303),
        nombre: "Plantas".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: Some(sin_historial.id),
        archivada: false,
    };
    repositorio.guardar_categoria(&sin_historial).unwrap();
    repositorio.guardar_categoria(&hija_sin_historial).unwrap();
    let request = EliminarCategoriaRequest {
        categoria_id: sin_historial.id.to_string(),
    };
    assert!(repositorio.categoria_tiene_uso(&request).unwrap());
    let error = repositorio
        .eliminar_categoria(&EliminarCategoriaRequest {
            categoria_id: sin_historial.id.to_string(),
        })
        .unwrap_err();
    assert!(error.contains("categoría padre"));

    let conexion = repositorio.conexion.lock().unwrap();
    let cantidad: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM categoria WHERE id IN (?1, ?2)",
            params![
                sin_historial.id.to_string(),
                hija_sin_historial.id.to_string()
            ],
            |fila| fila.get(0),
        )
        .unwrap();
    let eventos_eliminacion: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM eventos WHERE tipo = 'CategoriaEliminada'
             AND json_extract(datos, '$.id') = ?1",
            [sin_historial.id.to_string()],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(cantidad, 2);
    assert_eq!(eventos_eliminacion, 0);
    drop(conexion);

    let sin_uso = Categoria {
        id: Uuid::from_u128(5304),
        nombre: "Temporal".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    repositorio.guardar_categoria(&sin_uso).unwrap();
    let request = EliminarCategoriaRequest {
        categoria_id: sin_uso.id.to_string(),
    };
    assert!(!repositorio.categoria_tiene_uso(&request).unwrap());
    repositorio.eliminar_categoria(&request).unwrap();
}
