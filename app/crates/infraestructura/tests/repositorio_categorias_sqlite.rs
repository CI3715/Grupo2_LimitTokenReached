use contrato::categoria::TipoCategoriaDTO;
use rusqlite::{Connection, params};

use aplicacion::puertos::RepositorioCategorias;
use dominio::categoria::{Categoria, TipoCategoria};
use infraestructura::RepositorioCategoriasSqlite;
use infraestructura::bd;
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
fn sqlite_rechaza_mismo_nombre_ignorando_mayusculas_en_mismo_tipo() {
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

    let resultado = repositorio.guardar_categoria(&segunda);

    assert!(resultado.is_err());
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
