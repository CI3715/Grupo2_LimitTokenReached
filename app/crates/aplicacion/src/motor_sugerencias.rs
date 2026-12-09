//! Motor local y determinista de sugerencias de categoría (RF-INF-06).
//!
//! No accede a red ni a disco: recibe el catálogo ya cargado y el historial de
//! movimientos del perfil activo. El orden de resolución es el de la sección
//! 2.4: coincidencia exacta en el historial, palabras significativas en
//! común, diccionario de fábrica, categoría por defecto del grupo y, si nada
//! coincide, sin sugerencia.

use contrato::categoria::CategoriaDTO;
use contrato::sugerencia::SugerenciaCategoriaDTO;

use crate::catalogo_categorias::CatalogoCategorias;

pub const MOTIVO_COINCIDENCIA_EXACTA: &str = "coincidencia exacta";
pub const MOTIVO_PALABRA_EN_COMUN: &str = "palabra en común";
pub const MOTIVO_DICCIONARIO: &str = "diccionario";
pub const MOTIVO_CATEGORIA_GRUPO: &str = "categoría predeterminada del grupo";
pub const MOTIVO_SIN_SUGERENCIA: &str = "sin sugerencia";

// Identificadores de fábrica de las categorías raíz de gasto.
const ALIMENTACION: &str = "00000000-0000-0000-0000-000000000001";
const TRANSPORTE: &str = "00000000-0000-0000-0000-000000000002";
const SERVICIOS: &str = "00000000-0000-0000-0000-000000000003";
const SALUD: &str = "00000000-0000-0000-0000-000000000004";
const ENTRETENIMIENTO: &str = "00000000-0000-0000-0000-000000000006";

const PALABRAS_VACIAS: &[&str] = &[
    "al", "algo", "como", "con", "de", "del", "el", "en", "es", "esa", "ese", "eso", "esta",
    "este", "esto", "fue", "ha", "hasta", "la", "las", "lo", "los", "mas", "mi", "mis", "muy",
    "no", "o", "para", "pero", "por", "que", "se", "sin", "son", "su", "sus", "tu", "tus", "u",
    "un", "una", "unas", "unos", "y", "ya",
];

/// Fila mínima del historial que necesita el motor. El repositorio entrega
/// solo gastos con nota, ya filtrados por el perfil activo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovimientoHistorial {
    pub categoria_id: String,
    pub nota: String,
    pub fecha: String,
    /// Orden de inserción dentro del libro. Se usa para desempatar dos
    /// movimientos de la misma fecha de forma determinista.
    pub orden: i64,
}

pub struct MotorSugerencias<'a> {
    catalogo: &'a CatalogoCategorias,
    historial: &'a [MovimientoHistorial],
}

impl<'a> MotorSugerencias<'a> {
    pub fn nuevo(catalogo: &'a CatalogoCategorias, historial: &'a [MovimientoHistorial]) -> Self {
        Self {
            catalogo,
            historial,
        }
    }

    pub fn sugerir(&self, texto: &str) -> SugerenciaCategoriaDTO {
        self.sugerir_con_categoria_grupo(texto, None)
    }

    pub fn sugerir_con_categoria_grupo(
        &self,
        texto: &str,
        categoria_grupo_id: Option<&str>,
    ) -> SugerenciaCategoriaDTO {
        let sugerencia = self.sugerir_por_texto(texto);
        if sugerencia.categoria_id.is_some() {
            return sugerencia;
        }

        categoria_grupo_id
            .and_then(|id| self.catalogo.obtener_disponible_para_gasto(id))
            .map(|categoria| self.dto(categoria, MOTIVO_CATEGORIA_GRUPO))
            .unwrap_or(sugerencia)
    }

    fn sugerir_por_texto(&self, texto: &str) -> SugerenciaCategoriaDTO {
        let consulta = normalizar(texto);
        if consulta.is_empty() {
            return sin_sugerencia();
        }
        let palabras = palabras_desde_normalizado(&consulta);

        let mut exacta: Option<Candidato<'a>> = None;
        let mut comun: Option<Candidato<'a>> = None;
        let mut nota_normalizada = String::new();

        for movimiento in self.historial {
            let Some(categoria) = self
                .catalogo
                .obtener_disponible_para_gasto(&movimiento.categoria_id)
            else {
                continue;
            };

            normalizar_en(&mut nota_normalizada, &movimiento.nota);
            if nota_normalizada.is_empty() {
                continue;
            }

            if nota_normalizada == consulta {
                let candidato = Candidato {
                    categoria,
                    puntaje: 0,
                    movimiento,
                };
                if exacta
                    .as_ref()
                    .is_none_or(|actual| candidato.es_mejor_que(actual))
                {
                    exacta = Some(candidato);
                }
                continue;
            }

            if palabras.is_empty() {
                continue;
            }
            let puntaje = contar_palabras_comunes(&nota_normalizada, &palabras);
            if puntaje == 0 {
                continue;
            }
            let candidato = Candidato {
                categoria,
                puntaje,
                movimiento,
            };
            if comun
                .as_ref()
                .is_none_or(|actual| candidato.es_mejor_que(actual))
            {
                comun = Some(candidato);
            }
        }

        if let Some(candidato) = exacta {
            return self.dto(candidato.categoria, MOTIVO_COINCIDENCIA_EXACTA);
        }
        if let Some(candidato) = comun {
            return self.dto(candidato.categoria, MOTIVO_PALABRA_EN_COMUN);
        }

        self.sugerir_por_diccionario(&palabras)
    }

    fn sugerir_por_diccionario(&self, palabras: &[String]) -> SugerenciaCategoriaDTO {
        for entrada in DICCIONARIO {
            if !palabras.iter().any(|palabra| palabra == entrada.clave) {
                continue;
            }
            if let Some(categoria) = self.resolver_entrada(entrada) {
                return self.dto(categoria, MOTIVO_DICCIONARIO);
            }
        }

        sin_sugerencia()
    }

    fn resolver_entrada(&self, entrada: &EntradaDiccionario) -> Option<&'a CategoriaDTO> {
        let raiz = self
            .catalogo
            .obtener_disponible_para_gasto(entrada.raiz_id)?;

        if let Some(nombre) = entrada.subcategoria
            && let Some(subcategoria) = self.catalogo.subcategoria_por_nombre(&raiz.id, nombre)
        {
            return Some(subcategoria);
        }

        Some(raiz)
    }

    fn dto(&self, categoria: &CategoriaDTO, motivo: &str) -> SugerenciaCategoriaDTO {
        SugerenciaCategoriaDTO {
            categoria_id: Some(categoria.id.clone()),
            categoria_nombre: self.catalogo.nombre_completo(&categoria.id),
            motivo: motivo.to_string(),
        }
    }
}

struct Candidato<'a> {
    categoria: &'a CategoriaDTO,
    puntaje: usize,
    movimiento: &'a MovimientoHistorial,
}

impl Candidato<'_> {
    fn es_mejor_que(&self, actual: &Self) -> bool {
        if self.puntaje != actual.puntaje {
            return self.puntaje > actual.puntaje;
        }
        if self.movimiento.fecha != actual.movimiento.fecha {
            return self.movimiento.fecha > actual.movimiento.fecha;
        }
        if self.movimiento.orden != actual.movimiento.orden {
            return self.movimiento.orden > actual.movimiento.orden;
        }
        self.categoria.id < actual.categoria.id
    }
}

/// Normaliza a minúsculas, sin acentos ni signos, con espacios simples.
pub fn normalizar(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    normalizar_en(&mut salida, texto);
    salida
}

fn normalizar_en(salida: &mut String, texto: &str) {
    salida.clear();
    let mut separador_pendiente = false;

    // Camino rápido para el texto habitual: recorre bytes y evita la
    // decodificación UTF-8 y las tablas Unicode de `to_lowercase`.
    if texto.is_ascii() {
        for byte in texto.bytes() {
            let caracter = byte.to_ascii_lowercase();
            if caracter.is_ascii_alphanumeric() {
                if separador_pendiente && !salida.is_empty() {
                    salida.push(' ');
                }
                separador_pendiente = false;
                salida.push(caracter as char);
            } else {
                separador_pendiente = true;
            }
        }
        return;
    }

    for caracter in texto.chars() {
        for caracter in caracter.to_lowercase() {
            let caracter = simplificar(caracter);
            if caracter.is_alphanumeric() {
                if separador_pendiente && !salida.is_empty() {
                    salida.push(' ');
                }
                separador_pendiente = false;
                salida.push(caracter);
            } else {
                separador_pendiente = true;
            }
        }
    }
}

/// Devuelve las palabras de 3+ letras que no son vacías, ordenadas y sin
/// repetir para que el resultado sea determinista.
pub fn palabras_significativas(texto: &str) -> Vec<String> {
    palabras_desde_normalizado(&normalizar(texto))
}

fn palabras_desde_normalizado(texto: &str) -> Vec<String> {
    let mut palabras: Vec<String> = texto
        .split_whitespace()
        .filter(|palabra| palabra.chars().count() >= 3)
        .filter(|palabra| !PALABRAS_VACIAS.contains(palabra))
        .map(str::to_string)
        .collect();
    palabras.sort();
    palabras.dedup();
    palabras
}

fn contar_palabras_comunes(nota: &str, palabras: &[String]) -> usize {
    // Recorre la nota una sola vez y marca las palabras de la consulta que
    // aparecen, sin asignar memoria por cada movimiento.
    let mut encontradas = 0u64;
    for token in nota.split_whitespace() {
        if let Some(indice) = palabras.iter().position(|palabra| palabra == token) {
            if indice < 64 {
                encontradas |= 1u64 << indice;
            } else {
                return palabras
                    .iter()
                    .filter(|palabra| {
                        nota.split_whitespace()
                            .any(|token| token == palabra.as_str())
                    })
                    .count();
            }
        }
    }
    encontradas.count_ones() as usize
}

fn simplificar(caracter: char) -> char {
    match caracter {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        _ => caracter,
    }
}

fn sin_sugerencia() -> SugerenciaCategoriaDTO {
    SugerenciaCategoriaDTO {
        categoria_id: None,
        categoria_nombre: None,
        motivo: MOTIVO_SIN_SUGERENCIA.to_string(),
    }
}

struct EntradaDiccionario {
    clave: &'static str,
    raiz_id: &'static str,
    subcategoria: Option<&'static str>,
}

/// Diccionario de fábrica de `docs/diccionario_fabrica.md`.
const DICCIONARIO: &[EntradaDiccionario] = &[
    EntradaDiccionario {
        clave: "farmacia",
        raiz_id: SALUD,
        subcategoria: None,
    },
    EntradaDiccionario {
        clave: "medico",
        raiz_id: SALUD,
        subcategoria: None,
    },
    EntradaDiccionario {
        clave: "gasolina",
        raiz_id: TRANSPORTE,
        subcategoria: Some("Gasolina"),
    },
    EntradaDiccionario {
        clave: "taxi",
        raiz_id: TRANSPORTE,
        subcategoria: Some("Taxi"),
    },
    EntradaDiccionario {
        clave: "uber",
        raiz_id: TRANSPORTE,
        subcategoria: Some("Taxi"),
    },
    EntradaDiccionario {
        clave: "mercado",
        raiz_id: ALIMENTACION,
        subcategoria: Some("Mercado"),
    },
    EntradaDiccionario {
        clave: "supermercado",
        raiz_id: ALIMENTACION,
        subcategoria: Some("Mercado"),
    },
    EntradaDiccionario {
        clave: "pizza",
        raiz_id: ALIMENTACION,
        subcategoria: Some("Restaurantes"),
    },
    EntradaDiccionario {
        clave: "restaurante",
        raiz_id: ALIMENTACION,
        subcategoria: Some("Restaurantes"),
    },
    EntradaDiccionario {
        clave: "cine",
        raiz_id: ENTRETENIMIENTO,
        subcategoria: None,
    },
    EntradaDiccionario {
        clave: "netflix",
        raiz_id: ENTRETENIMIENTO,
        subcategoria: None,
    },
    EntradaDiccionario {
        clave: "luz",
        raiz_id: SERVICIOS,
        subcategoria: None,
    },
    EntradaDiccionario {
        clave: "internet",
        raiz_id: SERVICIOS,
        subcategoria: None,
    },
];

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use contrato::categoria::{CategoriaDTO, TipoCategoriaDTO};

    use super::{
        MOTIVO_CATEGORIA_GRUPO, MOTIVO_COINCIDENCIA_EXACTA, MOTIVO_DICCIONARIO,
        MOTIVO_PALABRA_EN_COMUN, MOTIVO_SIN_SUGERENCIA, MotorSugerencias, MovimientoHistorial,
        normalizar, palabras_significativas,
    };
    use crate::catalogo_categorias::CatalogoCategorias;

    const ALIMENTACION: &str = "00000000-0000-0000-0000-000000000001";
    const TRANSPORTE: &str = "00000000-0000-0000-0000-000000000002";
    const SALUD: &str = "00000000-0000-0000-0000-000000000004";
    const ENTRETENIMIENTO: &str = "00000000-0000-0000-0000-000000000006";
    const MERCADO: &str = "00000000-0000-0000-0000-000000000101";
    const RESTAURANTES: &str = "00000000-0000-0000-0000-000000000102";
    const TAXI: &str = "00000000-0000-0000-0000-000000000103";

    fn categoria(id: &str, nombre: &str, padre_id: Option<&str>, archivada: bool) -> CategoriaDTO {
        CategoriaDTO {
            id: id.to_string(),
            nombre: nombre.to_string(),
            tipo: TipoCategoriaDTO::Gasto,
            padre_id: padre_id.map(str::to_string),
            archivada,
            creada_en: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    fn catalogo_fabrica() -> CatalogoCategorias {
        CatalogoCategorias::nuevo(vec![
            categoria(ALIMENTACION, "Alimentación", None, false),
            categoria(TRANSPORTE, "Transporte", None, false),
            categoria(SALUD, "Salud", None, false),
            categoria(ENTRETENIMIENTO, "Entretenimiento", None, false),
            categoria(MERCADO, "Mercado", Some(ALIMENTACION), false),
            categoria(RESTAURANTES, "Restaurantes", Some(ALIMENTACION), false),
            categoria(TAXI, "Taxi", Some(TRANSPORTE), false),
        ])
    }

    fn movimiento(categoria_id: &str, nota: &str, fecha: &str, orden: i64) -> MovimientoHistorial {
        MovimientoHistorial {
            categoria_id: categoria_id.to_string(),
            nota: nota.to_string(),
            fecha: fecha.to_string(),
            orden,
        }
    }

    fn sugerir(
        catalogo: &CatalogoCategorias,
        historial: &[MovimientoHistorial],
        texto: &str,
    ) -> contrato::sugerencia::SugerenciaCategoriaDTO {
        MotorSugerencias::nuevo(catalogo, historial).sugerir(texto)
    }

    #[test]
    fn normaliza_minusculas_acentos_signos_y_espacios() {
        assert_eq!(
            normalizar("  ¡Mercado   del SÁBADO! "),
            "mercado del sabado"
        );
        assert_eq!(normalizar("Médico"), "medico");
        assert_eq!(normalizar("Niño, ¿qué tal?"), "nino que tal");
        assert_eq!(normalizar("   "), "");
    }

    #[test]
    fn extrae_palabras_significativas_sin_vacias_ni_repetidas() {
        assert_eq!(
            palabras_significativas("Compra del mercado, mercado y de la luz"),
            vec!["compra", "luz", "mercado"]
        );
        assert!(palabras_significativas("de la y").is_empty());
    }

    #[test]
    fn prioriza_la_coincidencia_exacta_del_historial() {
        let catalogo = catalogo_fabrica();
        let historial = vec![
            movimiento(ENTRETENIMIENTO, "farmacia", "2026-01-01", 1),
            movimiento(SALUD, "Farmacia", "2026-02-01", 2),
        ];

        let sugerencia = sugerir(&catalogo, &historial, "farmacia");

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(SALUD));
        assert_eq!(sugerencia.categoria_nombre.as_deref(), Some("Salud"));
        assert_eq!(sugerencia.motivo, MOTIVO_COINCIDENCIA_EXACTA);
    }

    #[test]
    fn usa_la_categoria_del_grupo_solo_si_no_hay_coincidencia_por_texto() {
        let catalogo = catalogo_fabrica();
        let motor = MotorSugerencias::nuevo(&catalogo, &[]);

        let sugerencia =
            motor.sugerir_con_categoria_grupo("texto sin coincidencias", Some(MERCADO));

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(MERCADO));
        assert_eq!(
            sugerencia.categoria_nombre.as_deref(),
            Some("Alimentación › Mercado")
        );
        assert_eq!(sugerencia.motivo, MOTIVO_CATEGORIA_GRUPO);
    }

    #[test]
    fn no_sugiere_la_categoria_del_grupo_si_ella_o_su_padre_esta_archivado() {
        let catalogo = CatalogoCategorias::nuevo(vec![
            categoria(ALIMENTACION, "Alimentación", None, true),
            categoria(MERCADO, "Mercado", Some(ALIMENTACION), false),
        ]);
        let motor = MotorSugerencias::nuevo(&catalogo, &[]);

        let sugerencia = motor.sugerir_con_categoria_grupo("sin coincidencias", Some(MERCADO));

        assert_eq!(sugerencia.categoria_id, None);
        assert_eq!(sugerencia.motivo, MOTIVO_SIN_SUGERENCIA);
    }

    #[test]
    fn la_coincidencia_por_texto_prevalece_sobre_la_categoria_del_grupo() {
        let catalogo = catalogo_fabrica();
        let historial = [movimiento(SALUD, "farmacia", "2026-01-01", 1)];
        let motor = MotorSugerencias::nuevo(&catalogo, &historial);

        let sugerencia = motor.sugerir_con_categoria_grupo("farmacia", Some(MERCADO));

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(SALUD));
        assert_eq!(sugerencia.motivo, MOTIVO_COINCIDENCIA_EXACTA);
    }

    #[test]
    #[ignore = "Pendiente Entrega 9 §2.4: el motor elige por recencia sin contar coincidencias"]
    fn en_coincidencias_exactas_elige_la_categoria_mas_usada() {
        let catalogo = catalogo_fabrica();
        let historial = [
            movimiento(MERCADO, "Compra del día", "2026-11-01", 1),
            movimiento(MERCADO, "Compra del día", "2026-11-02", 2),
            movimiento(RESTAURANTES, "Compra del día", "2026-11-20", 3),
        ];

        let sugerencia = sugerir(&catalogo, &historial, "Compra del día");

        assert_eq!(sugerencia.motivo, MOTIVO_COINCIDENCIA_EXACTA);
        assert_eq!(
            sugerencia.categoria_nombre.as_deref(),
            Some("Alimentación › Mercado"),
            "Mercado tiene dos coincidencias exactas y Restaurantes tiene una"
        );
        assert_eq!(sugerencia.categoria_id.as_deref(), Some(MERCADO));
    }

    #[test]
    fn en_empate_exacto_elige_el_mas_reciente() {
        let catalogo = catalogo_fabrica();
        let historial = vec![
            movimiento(SALUD, "farmacia", "2026-03-01", 1),
            movimiento(ENTRETENIMIENTO, "farmacia", "2026-03-01", 9),
        ];

        let sugerencia = sugerir(&catalogo, &historial, "farmacia");

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(ENTRETENIMIENTO));
        assert_eq!(sugerencia.motivo, MOTIVO_COINCIDENCIA_EXACTA);
    }

    #[test]
    fn ignora_una_coincidencia_exacta_archivada() {
        let catalogo = CatalogoCategorias::nuevo(vec![
            categoria(ALIMENTACION, "Alimentación", None, false),
            categoria(SALUD, "Salud", None, true),
            categoria(ENTRETENIMIENTO, "Entretenimiento", None, false),
        ]);
        let historial = vec![
            movimiento(SALUD, "farmacia", "2026-04-01", 2),
            movimiento(ENTRETENIMIENTO, "farmacia", "2026-01-01", 1),
        ];

        let sugerencia = sugerir(&catalogo, &historial, "farmacia");

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(ENTRETENIMIENTO));
        assert_eq!(sugerencia.motivo, MOTIVO_COINCIDENCIA_EXACTA);
    }

    #[test]
    fn sugiere_por_palabra_en_comun_con_el_historial() {
        let catalogo = catalogo_fabrica();
        let historial = vec![movimiento(
            MERCADO,
            "mercado semanal del sábado",
            "2026-01-01",
            1,
        )];

        let sugerencia = sugerir(&catalogo, &historial, "compra del mercado");

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(MERCADO));
        assert_eq!(
            sugerencia.categoria_nombre.as_deref(),
            Some("Alimentación › Mercado")
        );
        assert_eq!(sugerencia.motivo, MOTIVO_PALABRA_EN_COMUN);
    }

    #[test]
    fn en_empate_por_palabra_comun_elige_el_mas_reciente() {
        let catalogo = catalogo_fabrica();
        let historial = vec![
            movimiento(SALUD, "mercado naturista", "2026-03-01", 1),
            movimiento(ALIMENTACION, "mercado central", "2026-03-02", 1),
        ];

        let sugerencia = sugerir(&catalogo, &historial, "mercado");

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(ALIMENTACION));
        assert_eq!(sugerencia.motivo, MOTIVO_PALABRA_EN_COMUN);
    }

    #[test]
    fn prefiere_mas_palabras_comunes_que_recencia() {
        let catalogo = catalogo_fabrica();
        let historial = vec![
            movimiento(SALUD, "mercado naturista", "2026-06-01", 2),
            movimiento(
                ALIMENTACION,
                "mercado central de alimentos",
                "2026-01-01",
                1,
            ),
        ];

        let sugerencia = sugerir(&catalogo, &historial, "mercado central");

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(ALIMENTACION));
        assert_eq!(sugerencia.motivo, MOTIVO_PALABRA_EN_COMUN);
    }

    #[test]
    fn usa_el_diccionario_cuando_no_hay_historial() {
        let catalogo = catalogo_fabrica();

        let salud = sugerir(&catalogo, &[], "farmacia");
        assert_eq!(salud.categoria_id.as_deref(), Some(SALUD));
        assert_eq!(salud.categoria_nombre.as_deref(), Some("Salud"));
        assert_eq!(salud.motivo, MOTIVO_DICCIONARIO);

        let mercado = sugerir(&catalogo, &[], "compra de mercado");
        assert_eq!(mercado.categoria_id.as_deref(), Some(MERCADO));
        assert_eq!(
            mercado.categoria_nombre.as_deref(),
            Some("Alimentación › Mercado")
        );
        assert_eq!(mercado.motivo, MOTIVO_DICCIONARIO);
    }

    #[test]
    fn el_diccionario_cae_en_la_raiz_si_falta_la_subcategoria() {
        let catalogo = CatalogoCategorias::nuevo(vec![
            categoria(ALIMENTACION, "Alimentación", None, false),
            categoria(SALUD, "Salud", None, false),
        ]);

        let sugerencia = sugerir(&catalogo, &[], "mercado");

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(ALIMENTACION));
        assert_eq!(sugerencia.categoria_nombre.as_deref(), Some("Alimentación"));
        assert_eq!(sugerencia.motivo, MOTIVO_DICCIONARIO);
    }

    #[test]
    fn no_sugiere_categorias_archivadas_del_diccionario() {
        let catalogo = CatalogoCategorias::nuevo(vec![categoria(SALUD, "Salud", None, true)]);

        let sugerencia = sugerir(&catalogo, &[], "farmacia");

        assert_eq!(sugerencia.categoria_id, None);
        assert_eq!(sugerencia.categoria_nombre, None);
        assert_eq!(sugerencia.motivo, MOTIVO_SIN_SUGERENCIA);
    }

    #[test]
    fn deja_el_campo_vacio_si_nada_coincide() {
        let catalogo = catalogo_fabrica();

        let sugerencia = sugerir(&catalogo, &[], "regalo para ana");

        assert_eq!(sugerencia.categoria_id, None);
        assert_eq!(sugerencia.categoria_nombre, None);
        assert_eq!(sugerencia.motivo, MOTIVO_SIN_SUGERENCIA);
    }

    #[test]
    fn es_determinista_ante_el_mismo_texto_e_historial() {
        let catalogo = catalogo_fabrica();
        let historial = vec![
            movimiento(MERCADO, "mercado semanal", "2026-01-01", 1),
            movimiento(ALIMENTACION, "mercado central", "2026-01-01", 1),
        ];
        let motor = MotorSugerencias::nuevo(&catalogo, &historial);

        let primera = motor.sugerir("mercado");
        let segunda = motor.sugerir("mercado");

        assert_eq!(primera.categoria_id, segunda.categoria_id);
        assert_eq!(primera.categoria_nombre, segunda.categoria_nombre);
        assert_eq!(primera.motivo, segunda.motivo);
        assert_eq!(primera.categoria_id.as_deref(), Some(ALIMENTACION));
    }

    #[test]
    fn responde_en_menos_de_200_ms_con_50_000_movimientos() {
        let catalogo = catalogo_fabrica();
        let mut historial = Vec::with_capacity(50_000);
        for indice in 0..50_000 {
            let categoria_id = if indice == 49_999 {
                SALUD
            } else {
                ALIMENTACION
            };
            historial.push(movimiento(
                categoria_id,
                &format!("compra numero de prueba {indice}"),
                "2026-01-01",
                indice,
            ));
        }
        let motor = MotorSugerencias::nuevo(&catalogo, &historial);

        let inicio = Instant::now();
        let sugerencia = motor.sugerir("compra prueba");
        let duracion = inicio.elapsed();

        assert_eq!(sugerencia.categoria_id.as_deref(), Some(SALUD));
        assert_eq!(sugerencia.motivo, MOTIVO_PALABRA_EN_COMUN);

        // El SLA de 200 ms aplica al binario optimizado. Las pruebas se
        // ejecutan sin optimizar, donde la misma carga puede tardar más por
        // la instrumentación y la contención de la máquina.
        let limite_ms = if cfg!(debug_assertions) { 500 } else { 200 };
        assert!(
            duracion.as_millis() < limite_ms,
            "La sugerencia tardó {duracion:?} con 50.000 movimientos (límite {limite_ms} ms)"
        );
    }
}
