use std::collections::HashSet;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::json;
use uuid::Uuid;

use aplicacion::puertos::{Reloj, RepositorioCategorias};
use contrato::categoria::{CategoriaDTO, TipoCategoriaDTO};
use dominio::categoria::{Categoria, TipoCategoria, nombres_categoria_equivalentes};

use crate::bd;

pub struct RepositorioCategoriasSqlite {
    pub conexion: Mutex<Connection>,
    reloj: Box<dyn Reloj>,
}

impl RepositorioCategoriasSqlite {
    pub fn new(conn: Connection) -> Self {
        Self::nuevo_con_reloj(conn, Box::new(crate::RelojSistema))
    }

    pub fn nuevo_con_reloj(conn: Connection, reloj: Box<dyn Reloj>) -> Self {
        Self {
            conexion: Mutex::new(conn),
            reloj,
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
                    .as_deref()
                    .map(Uuid::parse_str)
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
        let creada_en = self.reloj.ahora().to_rfc3339();

        if let Some(padre_id) = categoria.padre_id {
            let padre: Option<(String, Option<String>, i64)> = transaccion
                .query_row(
                    "SELECT c.tipo, c.padre_id, c.archivada
                     FROM categoria c
                     LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
                     WHERE c.id = ?1
                       AND (cp.perfil_id IS NULL OR cp.perfil_id = ?2)",
                    params![padre_id.to_string(), perfil_id],
                    |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?)),
                )
                .optional()
                .map_err(|e| format!("No se pudo validar la categoría padre: {e}"))?;
            let Some((tipo_padre, padre_del_padre, archivada)) = padre else {
                return Err("La categoría padre no existe o no está disponible.".to_string());
            };
            if tipo_padre != tipo_a_texto(categoria.tipo) {
                return Err(
                    "La subcategoría debe ser del mismo tipo que su categoría padre.".into(),
                );
            }
            if padre_del_padre.is_some() {
                return Err("No se permiten más de dos niveles de categorías.".to_string());
            }
            if archivada != 0 {
                return Err("No se pueden agregar subcategorías a una categoría archivada.".into());
            }
        }

        let datos_evento = json!({
            "id": categoria.id.to_string(),
            "nombre": categoria.nombre,
            "tipo": tipo_a_texto(categoria.tipo),
            "padre_id": categoria.padre_id.map(|id| id.to_string()),
            "creada_en": creada_en,
        });

        bd::insertar_evento(
            &transaccion,
            "CategoriaCreada",
            &datos_evento,
            self.reloj.as_ref(),
        )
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
                    "Ya existe una categoría con ese nombre bajo la misma categoría padre."
                        .to_string()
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

    fn renombrar_categoria(
        &self,
        request: &contrato::categoria::RenombrarCategoriaRequest,
    ) -> Result<CategoriaDTO, String> {
        let nombre = request.nuevo_nombre.trim();
        if nombre.is_empty() {
            return Err("El nombre de la categoría no puede estar vacío.".to_string());
        }
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion
            .transaction()
            .map_err(|e| format!("No se pudo iniciar la transacción: {e}"))?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        let mut categoria = Self::obtener_dto(&transaccion, &perfil_id, &request.categoria_id)?;
        Self::exigir_categoria_propietaria(&transaccion, &perfil_id, &request.categoria_id)?;
        if categoria.nombre == nombre {
            return Ok(categoria);
        }

        let datos_evento = json!({
            "id": categoria.id,
            "nuevo_nombre": nombre,
        });
        bd::insertar_evento(
            &transaccion,
            "CategoriaRenombrada",
            &datos_evento,
            self.reloj.as_ref(),
        )
        .map_err(|e| format!("No se pudo registrar el evento: {e}"))?;
        transaccion
            .execute(
                "UPDATE categoria SET nombre = ?1 WHERE id = ?2",
                params![nombre, request.categoria_id],
            )
            .map_err(|e| {
                if e.to_string().contains("UNIQUE constraint failed") {
                    "Ya existe una categoría con ese nombre bajo la misma categoría padre."
                        .to_string()
                } else {
                    format!("No se pudo renombrar la categoría: {e}")
                }
            })?;
        categoria.nombre = nombre.to_string();
        transaccion
            .commit()
            .map_err(|e| format!("No se pudo confirmar el cambio: {e}"))?;
        Ok(categoria)
    }

    fn archivar_categoria(
        &self,
        request: &contrato::categoria::ArchivarCategoriaRequest,
    ) -> Result<CategoriaDTO, String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion
            .transaction()
            .map_err(|e| format!("No se pudo iniciar la transacción: {e}"))?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        let mut categoria = Self::obtener_dto(&transaccion, &perfil_id, &request.categoria_id)?;
        Self::exigir_categoria_propietaria(&transaccion, &perfil_id, &request.categoria_id)?;
        if categoria.archivada {
            return Ok(categoria);
        }

        let datos_evento = json!({ "id": categoria.id });
        bd::insertar_evento(
            &transaccion,
            "CategoriaArchivada",
            &datos_evento,
            self.reloj.as_ref(),
        )
        .map_err(|e| format!("No se pudo registrar el evento: {e}"))?;
        transaccion
            .execute(
                "WITH RECURSIVE arbol(id) AS (
                    SELECT ?1
                    UNION ALL
                    SELECT hija.id FROM categoria hija
                    JOIN arbol padre ON hija.padre_id = padre.id
                 )
                 UPDATE categoria SET archivada = 1
                 WHERE id IN (SELECT id FROM arbol)",
                [&request.categoria_id],
            )
            .map_err(|e| format!("No se pudo archivar la categoría: {e}"))?;
        categoria.archivada = true;
        transaccion
            .commit()
            .map_err(|e| format!("No se pudo confirmar el archivado: {e}"))?;
        Ok(categoria)
    }

    fn desarchivar_categoria(
        &self,
        request: &contrato::categoria::DesarchivarCategoriaRequest,
    ) -> Result<CategoriaDTO, String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion
            .transaction()
            .map_err(|e| format!("No se pudo iniciar la transacción: {e}"))?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        let mut categoria = Self::obtener_dto(&transaccion, &perfil_id, &request.categoria_id)?;
        Self::exigir_categoria_propietaria(&transaccion, &perfil_id, &request.categoria_id)?;
        if !categoria.archivada {
            return Ok(categoria);
        }

        if let Some(padre_id) = &categoria.padre_id {
            let padre_archivado: Option<i64> = transaccion
                .query_row(
                    "SELECT archivada FROM categoria WHERE id = ?1",
                    [padre_id],
                    |fila| fila.get(0),
                )
                .optional()
                .map_err(|e| format!("No se pudo validar la categoría padre: {e}"))?;
            if padre_archivado.unwrap_or(1) != 0 {
                return Err("Primero debes desarchivar la categoría padre.".to_string());
            }
        }

        type DatosCategoria = (String, String, String, Option<String>, bool);
        let subarbol: Vec<DatosCategoria> = {
            let mut consulta = transaccion
                .prepare(
                    "WITH RECURSIVE arbol(id) AS (
                        SELECT ?1
                        UNION ALL
                        SELECT hija.id FROM categoria hija
                        JOIN arbol padre ON hija.padre_id = padre.id
                     )
                     SELECT c.id, c.nombre, c.tipo, c.padre_id, c.archivada
                     FROM categoria c JOIN arbol a ON a.id = c.id",
                )
                .map_err(|e| e.to_string())?;
            consulta
                .query_map([&request.categoria_id], |fila| {
                    Ok((
                        fila.get(0)?,
                        fila.get(1)?,
                        fila.get(2)?,
                        fila.get(3)?,
                        fila.get::<_, i64>(4)? != 0,
                    ))
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        };
        let ids_subarbol: HashSet<&str> = subarbol
            .iter()
            .map(|categoria| categoria.0.as_str())
            .collect();
        let categorias_activas: Vec<DatosCategoria> = {
            let mut consulta = transaccion
                .prepare(
                    "SELECT c.id, c.nombre, c.tipo, c.padre_id, c.archivada
                     FROM categoria c
                     LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
                     WHERE c.archivada = 0
                       AND (cp.perfil_id IS NULL OR cp.perfil_id = ?1)",
                )
                .map_err(|e| e.to_string())?;
            consulta
                .query_map([&perfil_id], |fila| {
                    Ok((
                        fila.get(0)?,
                        fila.get(1)?,
                        fila.get(2)?,
                        fila.get(3)?,
                        fila.get::<_, i64>(4)? != 0,
                    ))
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        };

        for (id, nombre, tipo, padre_id, archivada) in &subarbol {
            if !archivada {
                continue;
            }
            let conflicto_externo = categorias_activas.iter().any(
                |(otro_id, otro_nombre, otro_tipo, otro_padre_id, _)| {
                    !ids_subarbol.contains(otro_id.as_str())
                        && tipo == otro_tipo
                        && padre_id == otro_padre_id
                        && nombres_categoria_equivalentes(nombre, otro_nombre)
                },
            );
            let conflicto_interno =
                subarbol
                    .iter()
                    .any(|(otro_id, otro_nombre, otro_tipo, otro_padre_id, _)| {
                        id != otro_id
                            && tipo == otro_tipo
                            && padre_id == otro_padre_id
                            && nombres_categoria_equivalentes(nombre, otro_nombre)
                    });
            if conflicto_externo || conflicto_interno {
                return Err(
                    "No se puede desarchivar porque ya existe una categoría hermana activa con ese nombre y tipo."
                        .to_string(),
                );
            }
        }

        let datos_evento = json!({ "id": categoria.id });
        bd::insertar_evento(
            &transaccion,
            "CategoriaDesarchivada",
            &datos_evento,
            self.reloj.as_ref(),
        )
        .map_err(|e| format!("No se pudo registrar el evento: {e}"))?;
        transaccion
            .execute(
                "WITH RECURSIVE arbol(id) AS (
                    SELECT ?1
                    UNION ALL
                    SELECT hija.id FROM categoria hija
                    JOIN arbol padre ON hija.padre_id = padre.id
                 )
                 UPDATE categoria SET archivada = 0
                 WHERE id IN (SELECT id FROM arbol)",
                [&request.categoria_id],
            )
            .map_err(|e| format!("No se pudo desarchivar la categoría: {e}"))?;
        categoria.archivada = false;
        transaccion
            .commit()
            .map_err(|e| format!("No se pudo confirmar el desarchivado: {e}"))?;
        Ok(categoria)
    }

    fn categoria_tiene_uso(
        &self,
        request: &contrato::categoria::EliminarCategoriaRequest,
    ) -> Result<bool, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;
        Self::obtener_dto(&conexion, &perfil_id, &request.categoria_id)?;
        Self::exigir_categoria_propietaria(&conexion, &perfil_id, &request.categoria_id)?;
        Self::tiene_uso_categoria(&conexion, &request.categoria_id)
    }

    fn eliminar_categoria(
        &self,
        request: &contrato::categoria::EliminarCategoriaRequest,
    ) -> Result<(), String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion
            .transaction()
            .map_err(|e| format!("No se pudo iniciar la transacción: {e}"))?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        Self::obtener_dto(&transaccion, &perfil_id, &request.categoria_id)?;
        Self::exigir_categoria_propietaria(&transaccion, &perfil_id, &request.categoria_id)?;

        if Self::tiene_uso_categoria(&transaccion, &request.categoria_id)? {
            return Err(
                "No se puede eliminar porque es una categoría padre o fue utilizada en al menos un evento. Se puede archivar."
                    .to_string(),
            );
        }

        let datos_evento = json!({ "id": request.categoria_id });
        bd::insertar_evento(
            &transaccion,
            "CategoriaEliminada",
            &datos_evento,
            self.reloj.as_ref(),
        )
        .map_err(|e| format!("No se pudo registrar el evento: {e}"))?;

        let ids_descendentes: Vec<String> = {
            let mut consulta = transaccion
                .prepare(
                    "WITH RECURSIVE arbol(id, profundidad) AS (
                        SELECT ?1, 0
                        UNION ALL
                        SELECT hija.id, arbol.profundidad + 1
                        FROM categoria hija JOIN arbol ON hija.padre_id = arbol.id
                     )
                     SELECT id FROM arbol ORDER BY profundidad DESC",
                )
                .map_err(|e| e.to_string())?;
            consulta
                .query_map([&request.categoria_id], |fila| fila.get(0))
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        };
        for id in ids_descendentes {
            transaccion
                .execute(
                    "DELETE FROM categoria_propietario WHERE categoria_id = ?1",
                    [&id],
                )
                .map_err(|e| format!("No se pudo quitar el propietario de categoría: {e}"))?;
            transaccion
                .execute("DELETE FROM categoria WHERE id = ?1", [&id])
                .map_err(|e| format!("No se pudo eliminar la categoría: {e}"))?;
        }

        transaccion
            .commit()
            .map_err(|e| format!("No se pudo confirmar la eliminación: {e}"))
    }
}

impl RepositorioCategoriasSqlite {
    fn tiene_uso_categoria(conexion: &Connection, id: &str) -> Result<bool, String> {
        conexion
            .query_row(
                "WITH RECURSIVE arbol(id) AS (
                    SELECT ?1
                    UNION ALL
                    SELECT hija.id FROM categoria hija
                    JOIN arbol padre ON hija.padre_id = padre.id
                 )
                 SELECT EXISTS (
                    SELECT 1 FROM categoria hija
                    JOIN arbol padre ON hija.padre_id = padre.id
                 ) OR EXISTS (
                    SELECT 1 FROM movimiento m JOIN arbol a ON a.id = m.categoria_id
                 ) OR EXISTS (
                    SELECT 1 FROM presupuesto_evento p JOIN arbol a ON a.id = p.categoria_id
                 ) OR EXISTS (
                    SELECT 1 FROM eventos e JOIN arbol a
                    ON json_extract(e.datos, '$.categoria_id') = a.id
                 )",
                [id],
                |fila| fila.get(0),
            )
            .map_err(|e| format!("No se pudo validar el uso de la categoría: {e}"))
    }

    fn exigir_categoria_propietaria(
        conexion: &Connection,
        perfil_id: &str,
        id: &str,
    ) -> Result<(), String> {
        let propietario: Option<String> = conexion
            .query_row(
                "SELECT perfil_id FROM categoria_propietario WHERE categoria_id = ?1",
                [id],
                |fila| fila.get(0),
            )
            .optional()
            .map_err(|e| format!("No se pudo validar el propietario de categoría: {e}"))?;
        if propietario.as_deref() != Some(perfil_id) {
            return Err("Las categorías predeterminadas no se pueden modificar.".to_string());
        }
        Ok(())
    }

    fn obtener_dto(
        conexion: &Connection,
        perfil_id: &str,
        id: &str,
    ) -> Result<CategoriaDTO, String> {
        let categoria = conexion
            .query_row(
                "SELECT c.id, c.nombre, c.tipo, c.padre_id, c.archivada, c.creada_en
                 FROM categoria c
                 LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
                 WHERE c.id = ?1
                   AND (cp.perfil_id IS NULL OR cp.perfil_id = ?2)",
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
            .map_err(|e| format!("No se pudo consultar la categoría: {e}"))?
            .ok_or_else(|| "No se encontró una categoría de tu perfil.".to_string())?;
        Ok(CategoriaDTO {
            id: categoria.0,
            nombre: categoria.1,
            tipo: match categoria.2.as_str() {
                "Gasto" => TipoCategoriaDTO::Gasto,
                "Ingreso" => TipoCategoriaDTO::Ingreso,
                otro => return Err(format!("Tipo de categoría inválido: {otro}")),
            },
            padre_id: categoria.3,
            archivada: categoria.4,
            creada_en: categoria.5,
        })
    }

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
        let mut consulta = conexion.prepare(&consulta_sql).map_err(|e| e.to_string())?;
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
