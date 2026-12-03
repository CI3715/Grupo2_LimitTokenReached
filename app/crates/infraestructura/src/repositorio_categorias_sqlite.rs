use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::json;
use uuid::Uuid;

use aplicacion::puertos::RepositorioCategorias;
use contrato::categoria::{CategoriaDTO, TipoCategoriaDTO};
use dominio::categoria::{Categoria, TipoCategoria};

use crate::bd;

pub struct RepositorioCategoriasSqlite {
    pub conexion: Mutex<Connection>,
}

impl RepositorioCategoriasSqlite {
    pub fn new(conn: Connection) -> Self {
        Self {
            conexion: Mutex::new(conn),
        }
    }
}

fn tipo_a_texto(tipo: TipoCategoria) -> &'static str {
    match tipo {
        TipoCategoria::Gasto => "Gasto",
        TipoCategoria::Ingreso => "Ingreso",
    }
}

fn texto_a_tipo(valor: &str) -> Result<TipoCategoria, String> {
    match valor {
        "Gasto" => Ok(TipoCategoria::Gasto),
        "Ingreso" => Ok(TipoCategoria::Ingreso),
        otro => Err(format!("Tipo de categoría inválido: {otro}")),
    }
}

fn tipo_a_dto(tipo: TipoCategoria) -> TipoCategoriaDTO {
    match tipo {
        TipoCategoria::Gasto => TipoCategoriaDTO::Gasto,
        TipoCategoria::Ingreso => TipoCategoriaDTO::Ingreso,
    }
}

fn tipo_dto_desde_texto(valor: &str) -> Result<TipoCategoriaDTO, String> {
    match valor {
        "Gasto" => Ok(TipoCategoriaDTO::Gasto),
        "Ingreso" => Ok(TipoCategoriaDTO::Ingreso),
        otro => Err(format!("Tipo de categoría inválido: {otro}")),
    }
}

impl RepositorioCategorias for RepositorioCategoriasSqlite {
    fn obtener_categorias(&self) -> Result<Vec<Categoria>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;

        let mut consulta = conexion
            .prepare(
                "
                SELECT c.id, c.nombre, c.tipo, c.padre_id, c.archivada
                FROM categoria c
                LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
                WHERE cp.perfil_id IS NULL OR cp.perfil_id = ?1
                ORDER BY c.tipo, c.nombre
                ",
            )
            .map_err(|e| format!("No se pudieron consultar las categorías: {e}"))?;

        let filas = consulta
            .query_map([&perfil_id], |fila| {
                let id: String = fila.get(0)?;
                let nombre: String = fila.get(1)?;
                let tipo: String = fila.get(2)?;

                Ok((
                    id,
                    nombre,
                    tipo,
                    fila.get::<_, Option<String>>(3)?,
                    fila.get::<_, i64>(4)? != 0,
                ))
            })
            .map_err(|e| format!("No se pudieron leer las categorías: {e}"))?;

        let mut categorias = Vec::new();

        for fila in filas {
            let (id, nombre, tipo, padre_id, archivada) =
                fila.map_err(|e| format!("No se pudo leer una categoría: {e}"))?;

            categorias.push(Categoria {
                id: Uuid::parse_str(&id)
                    .map_err(|e| format!("El id de categoría no es válido: {e}"))?,
                nombre,
                tipo: texto_a_tipo(&tipo)?,
                padre_id: padre_id
                    .map(|id| Uuid::parse_str(&id))
                    .transpose()
                    .map_err(|e| format!("El id de categoría padre no es válido: {e}"))?,
                archivada,
            });
        }

        Ok(categorias)
    }

    fn listar_dtos(&self) -> Result<Vec<CategoriaDTO>, String> {
        self.listar_dtos_filtrados(false)
    }

    fn listar_dtos_incluyendo_archivadas(&self) -> Result<Vec<CategoriaDTO>, String> {
        self.listar_dtos_filtrados(true)
    }

    fn obtener_dto_por_id(&self, id: &str) -> Result<Option<CategoriaDTO>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;
        let fila = conexion
            .query_row(
                "
                SELECT c.id, c.nombre, c.tipo, c.padre_id, c.archivada, c.creada_en
                FROM categoria c
                LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
                WHERE c.id = ?1
                  AND (cp.perfil_id IS NULL OR cp.perfil_id = ?2)
                ",
                params![id, perfil_id],
                |fila| {
                    Ok((
                        fila.get::<_, String>(0)?,
                        fila.get::<_, String>(1)?,
                        fila.get::<_, String>(2)?,
                        fila.get::<_, Option<String>>(3)?,
                        fila.get::<_, i64>(4)? != 0,
                        fila.get::<_, String>(5)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let Some((id, nombre, tipo, padre_id, archivada, creada_en)) = fila else {
            return Ok(None);
        };

        Ok(Some(CategoriaDTO {
            id,
            nombre,
            tipo: tipo_dto_desde_texto(&tipo)?,
            padre_id,
            archivada,
            creada_en,
        }))
    }

    fn guardar_categoria(&self, categoria: &Categoria) -> Result<CategoriaDTO, String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion
            .transaction()
            .map_err(|e| format!("No se pudo iniciar la transacción: {e}"))?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        let creada_en = Utc::now().to_rfc3339();

        let datos_evento = json!({
            "id": categoria.id.to_string(),
            "nombre": categoria.nombre,
            "tipo": tipo_a_texto(categoria.tipo),
            "padre_id": categoria.padre_id.map(|id| id.to_string()),
            "creada_en": creada_en,
        });

        bd::insertar_evento(&transaccion, "CategoriaCreada", &datos_evento)
            .map_err(|e| format!("No se pudo registrar el evento: {e}"))?;

        transaccion
            .execute(
                "
                INSERT INTO categoria (id, nombre, tipo, padre_id, archivada, creada_en)
                VALUES (?1, ?2, ?3, ?4, 0, ?5)
                ",
                params![
                    categoria.id.to_string(),
                    categoria.nombre,
                    tipo_a_texto(categoria.tipo),
                    categoria.padre_id.map(|id| id.to_string()),
                    creada_en,
                ],
            )
            .map_err(|e| {
                if e.to_string().contains("UNIQUE constraint failed") {
                    format!(
                        "Ya existe una categoría con el mismo nombre para el tipo {}.",
                        tipo_a_texto(categoria.tipo)
                    )
                } else {
                    format!("No se pudo guardar la categoría: {e}")
                }
            })?;

        transaccion
            .execute(
                "INSERT INTO categoria_propietario (categoria_id, perfil_id)
                 VALUES (?1, ?2)",
                params![categoria.id.to_string(), perfil_id],
            )
            .map_err(|e| format!("No se pudo asociar la categoría al perfil local: {e}"))?;

        transaccion
            .commit()
            .map_err(|e| format!("No se pudo confirmar la categoría: {e}"))?;

        Ok(CategoriaDTO {
            id: categoria.id.to_string(),
            nombre: categoria.nombre.clone(),
            tipo: tipo_a_dto(categoria.tipo),
            padre_id: categoria.padre_id.map(|id| id.to_string()),
            archivada: false,
            creada_en,
        })
    }
}

impl RepositorioCategoriasSqlite {
    fn listar_dtos_filtrados(&self, incluir_archivadas: bool) -> Result<Vec<CategoriaDTO>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;
        let filtro_archivo = if incluir_archivadas {
            ""
        } else {
            "AND c.archivada = 0"
        };
        let consulta_sql = format!(
            "SELECT c.id, c.nombre, c.tipo, c.padre_id, c.archivada, c.creada_en
             FROM categoria c
             LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
             WHERE (cp.perfil_id IS NULL OR cp.perfil_id = ?1)
               {filtro_archivo}
             ORDER BY c.tipo, c.padre_id, c.nombre"
        );
        let mut consulta = conexion
            .prepare(&consulta_sql)
            .map_err(|e| e.to_string())?;
        let filas = consulta
            .query_map([&perfil_id], |fila| {
                let tipo: String = fila.get(2)?;
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, String>(1)?,
                    tipo,
                    fila.get::<_, Option<String>>(3)?,
                    fila.get::<_, i64>(4)? != 0,
                    fila.get::<_, String>(5)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        filas
            .map(|fila| {
                let (id, nombre, tipo, padre_id, archivada, creada_en) =
                    fila.map_err(|e| e.to_string())?;
                Ok(CategoriaDTO {
                    id,
                    nombre,
                    tipo: match tipo.as_str() {
                        "Gasto" => TipoCategoriaDTO::Gasto,
                        "Ingreso" => TipoCategoriaDTO::Ingreso,
                        _ => return Err(format!("Tipo de categoría inválido: {tipo}")),
                    },
                    padre_id,
                    archivada,
                    creada_en,
                })
            })
            .collect()
    }
}
