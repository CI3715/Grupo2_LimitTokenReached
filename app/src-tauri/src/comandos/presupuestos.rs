use aplicacion::puertos::{
    RepositorioCategorias, RepositorioCuentas, RepositorioMovimientos, RepositorioPreferencias,
    RepositorioPresupuestos, RepositorioTasas,
};
use contrato::{
    error_validacion::ErrorValidacionDTO,
    presupuesto::{
        ConsultarReporteCategoriasRequest, DefinirPresupuestoRequest, EliminarPresupuestoRequest,
        PresupuestoDTO, ReporteAvanceDTO, ReporteGastoCategoriasDTO,
    },
};
use tauri::State;

#[tauri::command]
pub async fn definir_presupuesto(
    datos: DefinirPresupuestoRequest,
    repositorio: State<'_, Box<dyn RepositorioPresupuestos>>,
    preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
) -> Result<PresupuestoDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::presupuestos::definir(
        datos,
        repositorio.inner().as_ref(),
        preferencias.inner().as_ref(),
    )
    .await
}

#[tauri::command]
pub async fn eliminar_presupuesto(
    datos: EliminarPresupuestoRequest,
    mes: String,
    repositorio: State<'_, Box<dyn RepositorioPresupuestos>>,
) -> Result<(), ErrorValidacionDTO> {
    aplicacion::casos_uso::presupuestos::eliminar(datos, mes, repositorio.inner().as_ref()).await
}

#[tauri::command]
pub async fn listar_presupuestos(
    mes: String,
    repositorio: State<'_, Box<dyn RepositorioPresupuestos>>,
) -> Result<Vec<PresupuestoDTO>, ErrorValidacionDTO> {
    aplicacion::casos_uso::presupuestos::listar(mes, repositorio.inner().as_ref()).await
}

#[tauri::command]
pub async fn consultar_avances_presupuestos(
    mes: String,
    cuentas: State<'_, Box<dyn RepositorioCuentas>>,
    movimientos: State<'_, Box<dyn RepositorioMovimientos>>,
    categorias: State<'_, Box<dyn RepositorioCategorias>>,
    presupuestos: State<'_, Box<dyn RepositorioPresupuestos>>,
    tasas: State<'_, Box<dyn RepositorioTasas>>,
) -> Result<Vec<ReporteAvanceDTO>, ErrorValidacionDTO> {
    aplicacion::casos_uso::presupuestos::consultar_avances(
        mes,
        cuentas.inner().as_ref(),
        movimientos.inner().as_ref(),
        categorias.inner().as_ref(),
        presupuestos.inner().as_ref(),
        tasas.inner().as_ref(),
    )
    .await
}

#[tauri::command]
pub async fn consultar_reporte_gasto_categorias(
    datos: ConsultarReporteCategoriasRequest,
    cuentas: State<'_, Box<dyn RepositorioCuentas>>,
    movimientos: State<'_, Box<dyn RepositorioMovimientos>>,
    categorias: State<'_, Box<dyn RepositorioCategorias>>,
    presupuestos: State<'_, Box<dyn RepositorioPresupuestos>>,
    tasas: State<'_, Box<dyn RepositorioTasas>>,
    preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
) -> Result<ReporteGastoCategoriasDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::presupuestos::consultar_reporte_categorias(
        datos,
        cuentas.inner().as_ref(),
        movimientos.inner().as_ref(),
        categorias.inner().as_ref(),
        presupuestos.inner().as_ref(),
        tasas.inner().as_ref(),
        preferencias.inner().as_ref(),
    )
    .await
}
