use uuid::Uuid;

use crate::errores::ErrorDominio;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoCategoria {
    Gasto,
    Ingreso,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Categoria {
    pub id: Uuid,
    pub nombre: String,
    pub tipo: TipoCategoria,
    pub padre_id: Option<Uuid>,
    pub archivada: bool,
}

const GASTOS_DE_FABRICA: [&str; 7] = [
    "Alimentación",
    "Transporte",
    "Servicios",
    "Salud",
    "Educación",
    "Entretenimiento",
    "Otros gastos",
];

const INGRESOS_DE_FABRICA: [&str; 4] = ["Salario", "Ventas", "Regalos", "Otros ingresos"];

fn normalizar(nombre: &str) -> String {
    nombre.trim().to_lowercase()
}

/// Categorías incluidas de fábrica. Los ids son fijos para que sean
/// iguales en cualquier dispositivo.
pub fn catalogo_de_fabrica() -> Vec<Categoria> {
    let gastos = GASTOS_DE_FABRICA.iter().map(|n| (*n, TipoCategoria::Gasto));
    let ingresos = INGRESOS_DE_FABRICA
        .iter()
        .map(|n| (*n, TipoCategoria::Ingreso));

    gastos
        .chain(ingresos)
        .enumerate()
        .map(|(i, (nombre, tipo))| Categoria {
            id: Uuid::from_u128(i as u128 + 1),
            nombre: nombre.to_string(),
            tipo,
            padre_id: None,
            archivada: false,
        })
        .collect()
}

/// Valida y construye una categoría nueva. El id llega de afuera
/// para que el dominio siga siendo puro y fácil de probar.
pub fn crear_categoria(
    existentes: &[Categoria],
    id: Uuid,
    nombre: &str,
    tipo: TipoCategoria,
) -> Result<Categoria, ErrorDominio> {
    crear_categoria_jerarquica(existentes, id, nombre, tipo, None)
}

/// Valida una categoría raíz o subcategoría. La jerarquía admite dos niveles
/// y cada nombre debe ser único entre las hermanas del mismo tipo.
pub fn crear_categoria_jerarquica(
    existentes: &[Categoria],
    id: Uuid,
    nombre: &str,
    tipo: TipoCategoria,
    padre_id: Option<Uuid>,
) -> Result<Categoria, ErrorDominio> {
    let limpio = nombre.trim();
    if limpio.is_empty() {
        return Err(ErrorDominio::NombreCategoriaVacio);
    }

    if let Some(id_padre) = padre_id {
        let padre = existentes
            .iter()
            .find(|categoria| categoria.id == id_padre && !categoria.archivada)
            .ok_or(ErrorDominio::CategoriaInexistente)?;
        if padre.tipo != tipo {
            return Err(ErrorDominio::CategoriaTipoIncorrecto);
        }
        if padre.padre_id.is_some() {
            return Err(ErrorDominio::CategoriaTercerNivel);
        }
    }

    let buscado = normalizar(limpio);
    let repetida = existentes.iter().any(|categoria| {
        categoria.tipo == tipo
            && categoria.padre_id == padre_id
            && normalizar(&categoria.nombre) == buscado
    });
    if repetida {
        return Err(ErrorDominio::CategoriaDuplicada);
    }

    Ok(Categoria {
        id,
        nombre: limpio.to_string(),
        tipo,
        padre_id,
        archivada: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_trae_siete_gastos_y_cuatro_ingresos() {
        let c = catalogo_de_fabrica();
        let gastos = c.iter().filter(|x| x.tipo == TipoCategoria::Gasto).count();
        let ingresos = c
            .iter()
            .filter(|x| x.tipo == TipoCategoria::Ingreso)
            .count();
        assert_eq!(gastos, 7);
        assert_eq!(ingresos, 4);
    }

    #[test]
    fn nombre_vacio_se_rechaza_en_el_campo_nombre() {
        let err =
            crear_categoria(&[], Uuid::from_u128(100), "   ", TipoCategoria::Gasto).unwrap_err();
        assert_eq!(err, ErrorDominio::NombreCategoriaVacio);
        assert_eq!(err.campo(), "nombre");
    }

    #[test]
    fn duplicada_en_el_mismo_tipo_sin_distinguir_mayusculas() {
        let existentes = catalogo_de_fabrica();
        let err = crear_categoria(
            &existentes,
            Uuid::from_u128(100),
            "  ALIMENTACIÓN ",
            TipoCategoria::Gasto,
        )
        .unwrap_err();
        assert_eq!(err, ErrorDominio::CategoriaDuplicada);
    }

    #[test]
    fn mismo_nombre_en_otro_tipo_si_se_permite() {
        let existentes = catalogo_de_fabrica();
        let nueva = crear_categoria(
            &existentes,
            Uuid::from_u128(100),
            "Salud",
            TipoCategoria::Ingreso,
        );
        assert!(nueva.is_ok());
    }

    #[test]
    fn categoria_nueva_valida_se_crea_con_nombre_limpio() {
        let nueva = crear_categoria(
            &catalogo_de_fabrica(),
            Uuid::from_u128(100),
            " Mascotas ",
            TipoCategoria::Gasto,
        )
        .unwrap();
        assert_eq!(nueva.nombre, "Mascotas");
    }

    #[test]
    fn permite_nombres_iguales_en_padres_distintos() {
        let mut existentes = catalogo_de_fabrica();
        let padre_1 = Uuid::from_u128(100);
        let padre_2 = Uuid::from_u128(101);
        existentes.push(Categoria {
            id: padre_1,
            nombre: "Casa".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            archivada: false,
        });
        existentes.push(Categoria {
            id: padre_2,
            nombre: "Trabajo".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            archivada: false,
        });
        existentes.push(Categoria {
            id: Uuid::from_u128(104),
            nombre: "Servicios".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some(padre_1),
            archivada: false,
        });

        assert_eq!(
            crear_categoria_jerarquica(
                &existentes,
                Uuid::from_u128(105),
                " servicios ",
                TipoCategoria::Gasto,
                Some(padre_1),
            )
            .unwrap_err(),
            ErrorDominio::CategoriaDuplicada
        );
        assert!(
            crear_categoria_jerarquica(
                &existentes,
                Uuid::from_u128(103),
                "Servicios",
                TipoCategoria::Gasto,
                Some(padre_2),
            )
            .is_ok()
        );
    }

    #[test]
    fn rechaza_padre_de_tipo_distinto_o_archivado() {
        let padre_gasto = Uuid::from_u128(100);
        let padre_archivado = Uuid::from_u128(101);
        let existentes = vec![
            Categoria {
                id: padre_gasto,
                nombre: "Casa".to_string(),
                tipo: TipoCategoria::Gasto,
                padre_id: None,
                archivada: false,
            },
            Categoria {
                id: padre_archivado,
                nombre: "Antigua".to_string(),
                tipo: TipoCategoria::Ingreso,
                padre_id: None,
                archivada: true,
            },
        ];

        assert_eq!(
            crear_categoria_jerarquica(
                &existentes,
                Uuid::from_u128(102),
                "Salario",
                TipoCategoria::Ingreso,
                Some(padre_gasto),
            )
            .unwrap_err(),
            ErrorDominio::CategoriaTipoIncorrecto
        );
        assert_eq!(
            crear_categoria_jerarquica(
                &existentes,
                Uuid::from_u128(103),
                "Alquiler",
                TipoCategoria::Ingreso,
                Some(padre_archivado),
            )
            .unwrap_err(),
            ErrorDominio::CategoriaInexistente
        );
    }

    #[test]
    fn rechaza_un_tercer_nivel() {
        let padre_id = Uuid::from_u128(100);
        let subcategoria_id = Uuid::from_u128(101);
        let existentes = vec![
            Categoria {
                id: padre_id,
                nombre: "Casa".to_string(),
                tipo: TipoCategoria::Gasto,
                padre_id: None,
                archivada: false,
            },
            Categoria {
                id: subcategoria_id,
                nombre: "Servicios".to_string(),
                tipo: TipoCategoria::Gasto,
                padre_id: Some(padre_id),
                archivada: false,
            },
        ];

        assert_eq!(
            crear_categoria_jerarquica(
                &existentes,
                Uuid::from_u128(102),
                "Internet",
                TipoCategoria::Gasto,
                Some(subcategoria_id),
            )
            .unwrap_err(),
            ErrorDominio::CategoriaTercerNivel
        );
    }
}
