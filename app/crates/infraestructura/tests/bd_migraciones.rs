use infraestructura::bd;
use rusqlite::Connection;

#[test]
fn migracion_de_monedas_limita_decimales_a_ocho() {
    let mut conexion = Connection::open_in_memory().unwrap();

    bd::migrar(&mut conexion).unwrap();

    let resultado = conexion.execute(
        "INSERT INTO moneda
         (codigo, nombre, simbolo, decimales)
         VALUES ('TEST', 'Moneda de prueba', 'T', 9)",
        [],
    );

    assert!(
        resultado.is_err(),
        "SQLite debe rechazar más de 8 decimales"
    );
}

#[test]
fn migracion_de_monedas_acepta_ocho_decimales() {
    let mut conexion = Connection::open_in_memory().unwrap();

    bd::migrar(&mut conexion).unwrap();

    let resultado = conexion.execute(
        "INSERT INTO moneda
         (codigo, nombre, simbolo, decimales)
         VALUES ('TEST', 'Moneda de prueba', 'T', 8)",
        [],
    );

    assert!(resultado.is_ok());
}

#[test]
fn migracion_de_categorias_permite_duplicados_para_sincronizacion() {
    let mut conexion = Connection::open_in_memory().unwrap();
    bd::migrar(&mut conexion).unwrap();

    let indice_anterior: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'index' AND name = 'ux_categoria_tipo_nombre'",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(indice_anterior, 0);

    let indice_nuevo_es_unico: i64 = conexion
        .query_row(
            "SELECT [unique] FROM pragma_index_list('categoria')
             WHERE name = 'idx_categoria_tipo_padre_archivada_nombre'",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(indice_nuevo_es_unico, 0);

    conexion
        .execute_batch(
            "INSERT INTO categoria (id, nombre, tipo, archivada) VALUES
                ('padre-a', 'Padre A', 'Gasto', 0),
                ('padre-b', 'Padre B', 'Gasto', 0);

             INSERT INTO categoria (id, nombre, tipo, padre_id, archivada) VALUES
                ('hermana-a', 'Café', 'Gasto', 'padre-a', 0),
                ('hermana-b', 'Café', 'Gasto', 'padre-a', 0),
                ('otra-rama', 'Café', 'Gasto', 'padre-b', 0),
                ('archivada', 'Café', 'Gasto', 'padre-a', 1);",
        )
        .unwrap();

    let duplicadas: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM categoria WHERE nombre = 'Café'",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(duplicadas, 4);
}
