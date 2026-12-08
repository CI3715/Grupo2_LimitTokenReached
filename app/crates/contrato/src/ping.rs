use serde::{Deserialize, Serialize};

/// Respuesta del endpoint `/ping` del servidor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingRespuesta {
    pub estado: String,
    pub mensaje: String,
    pub version: String,
    pub timestamp: String,
}
