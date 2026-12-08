use aplicacion::puertos::{
    Reloj, RepositorioCuentas, RepositorioMonedas, RepositorioMovimientos, RepositorioPatrimonio,
    RepositorioPreferencias, RepositorioTasas,
};
use contrato::{
    error_validacion::ErrorValidacionDTO,
    informes::{ConsultarInformeRequest, ReporteEvolucionMensualDTO, ReportePatrimonioDTO},
};
use tauri::State;

#[tauri::command]
pub fn consultar_evolucion_mensual(
    datos: ConsultarInformeRequest,
    cuentas: State<'_, Box<dyn RepositorioCuentas>>,
    movimientos: State<'_, Box<dyn RepositorioMovimientos>>,
    tasas: State<'_, Box<dyn RepositorioTasas>>,
    preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
) -> Result<ReporteEvolucionMensualDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::informes::consultar_evolucion_mensual(
        datos,
        cuentas.inner().as_ref(),
        movimientos.inner().as_ref(),
        tasas.inner().as_ref(),
        preferencias.inner().as_ref(),
    )
}

#[tauri::command]
pub async fn consultar_reporte_patrimonio(
    datos: ConsultarInformeRequest,
    cuentas: State<'_, Box<dyn RepositorioCuentas>>,
    patrimonio: State<'_, Box<dyn RepositorioPatrimonio>>,
    tasas: State<'_, Box<dyn RepositorioTasas>>,
    preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
    monedas: State<'_, Box<dyn RepositorioMonedas>>,
    reloj: State<'_, Box<dyn Reloj>>,
) -> Result<ReportePatrimonioDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::informes::consultar_reporte_patrimonio(
        datos,
        cuentas.inner().as_ref(),
        patrimonio.inner().as_ref(),
        tasas.inner().as_ref(),
        preferencias.inner().as_ref(),
        monedas.inner().as_ref(),
        reloj.inner().as_ref(),
    )
    .await
}
