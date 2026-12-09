use serde::{Deserialize, Serialize};

/// Representa una cuenta ya creada, tal como se muestra en la UI
/// El saldo se devuelve como string
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CuentaDTO {
    pub id: String,            // UUID del evento CuentaCreada
    pub nombre: String,        // "Cartera"
    pub tipo: TipoCuentaDTO,   // Efectivo, Banco, BilleteraDigital
    pub moneda_codigo: String, // "VES", "USD", etc.
    pub saldo: String,         // "1250.50" (string, no float)
    pub creada_en: String,     // ISO 8601: "2026-10-15T12:00:00Z"
    pub activa: bool,
}

/// Saldo de apertura, leído de CuentaCreada o reconstruido desde la proyección
/// persistida para cuentas heredadas que todavía no tienen ese evento.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaldoInicialCuentaDTO {
    pub cuenta_id: String,
    pub saldo_inicial: String,
}

/// Tipos de cuenta permitidos
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoCuentaDTO {
    Efectivo,
    Banco,
    BilleteraDigital,
}
