pub mod autenticacion;
pub mod categoria;
pub mod comandos_sync;
pub mod crear_cuenta;
pub mod cuenta;
pub mod error_validacion;
pub mod errores_e9;
pub mod errores_sync;
pub mod informes;
pub mod moneda;
pub mod movimiento;
pub mod patrimonio;
pub mod ping;
pub mod presupuesto;
pub mod respaldo_sincronizacion;
pub mod sincronizacion;
pub mod social;
pub mod sugerencia;
pub mod tasa;

// Re-exportaciones para uso cómodo desde otros crates
pub use autenticacion::{IniciarSesionRequest, RegistrarUsuarioRequest, SesionDTO, UsuarioDTO};
pub use categoria::{
    ArchivarCategoriaRequest, CategoriaDTO, CrearCategoriaRequest, EliminarCategoriaRequest,
    RenombrarCategoriaRequest, TipoCategoriaDTO,
};
pub use comandos_sync::{
    ConfigRespaldoDTO, DestinoRespaldoDTO, ExportarLibroRequest, ExportarLibroResponse,
    ImportarLibroRequest, ImportarLibroResponse, ResultadoSyncDTO,
};
pub use crear_cuenta::CrearCuentaRequest;
pub use cuenta::{CuentaDTO, TipoCuentaDTO};
pub use error_validacion::ErrorValidacionDTO;
pub use errores_e9::ErrorValidacionE9;
pub use errores_sync::ErrorSincronizacion;
pub use informes::{
    ComposicionPatrimonioCuentaDTO, ConsultarInformeRequest, PuntoEvolucionMensualDTO,
    PuntoPatrimonioMensualDTO, ReporteEvolucionMensualDTO, ReportePatrimonioDTO,
    TasaFaltanteInformeDTO,
};
pub use moneda::{CambiarMonedaBaseRequest, CrearMonedaRequest, EliminarMonedaRequest, MonedaDTO};
pub use movimiento::{
    CorregirMovimientoRequest, MovimientoDTO, RegistrarMovimientoRequest, TipoMovimientoDTO,
};
pub use patrimonio::{
    ConsultarPatrimonioRequest, ConsultarPatrimonioResponse, SaldoCuentaDTO, SubtotalMonedaDTO,
    TasaFaltanteDTO, TasaUsadaDTO,
};
pub use ping::PingRespuesta;
pub use presupuesto::{
    ConsultarReporteCategoriasRequest, DefinirPresupuestoRequest, EliminarPresupuestoRequest,
    EstadoPresupuesto, GastoCategoriaDTO, GastoSubcategoriaDTO, PresupuestoDTO, ReporteAvanceDTO,
    ReporteGastoCategoriasDTO, TasaFaltantePresupuestoDTO,
};
pub use respaldo_sincronizacion::{
    EncabezadoExportacionDTO, EventoRechazadoDTO, ReporteSincronizacionDTO,
};
pub use sincronizacion::{
    CuentaGrupoSeleccionDTO, EstadoSincronizacionDTO, EventoCambioDTO, ObtenerCambiosRequest,
    ParteGrupoPendienteDTO, RespuestaCambiosDTO,
};
pub use social::{
    AmistadCreadaDTO, CrearAmistadRequestDTO, CrearGrupoRequestDTO, DetalleGrupoDTO, GastoColaDTO,
    GastoCreadoDTO, GastoDTO, GrupoDTO, InvitacionAmistadDTO, InvitacionGrupoCreadaDTO,
    InvitarMiembroGrupoRequestDTO, ListaAmistadesDTO, ListaGruposDTO, MiembroGrupoDTO,
    OperacionGastoOfflineDTO, ParteGastoDTO, RegistrarGastoRequestDTO,
    ResponderInvitacionRequestDTO, RespuestaInvitacionDTO, RespuestaInvitacionGrupoDTO,
    UsuarioResumenDTO,
};
pub use sugerencia::{SugerenciaCategoriaDTO, SugerirCategoriaRequest};
pub use tasa::{EliminarTasaRequest, RegistrarTasaRequest, TasaDTO};

// Módulos de pruebas
#[cfg(test)]
mod autenticacion_tests;

#[cfg(test)]
mod crear_cuenta_tests;

#[cfg(test)]
mod movimiento_tests;

#[cfg(test)]
mod tasa_tests;

#[cfg(test)]
mod patrimonio_tests;

#[cfg(test)]
mod social_tests;

#[cfg(test)]
mod sincronizacion_tests;

#[cfg(test)]
mod respaldo_sincronizacion_tests;

#[cfg(test)]
mod errores_sync_tests;

#[cfg(test)]
mod categoria_tests;

#[cfg(test)]
mod presupuesto_tests;

#[cfg(test)]
mod sugerencia_tests;

#[cfg(test)]
mod errores_e9_tests;
