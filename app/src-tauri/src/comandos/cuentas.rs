use aplicacion::puertos::{RepositorioCuentas, RepositorioMonedas, RepositorioMovimientos};
use contrato::crear_cuenta::CrearCuentaRequest;
use contrato::cuenta::CuentaDTO;
use contrato::cuenta::SaldoInicialCuentaDTO;
use contrato::error_validacion::ErrorValidacionDTO;
use tauri::State;

#[tauri::command]
pub async fn crear_cuenta(
    datos: CrearCuentaRequest,
    repo_cuentas: State<'_, Box<dyn RepositorioCuentas>>,
    repo_monedas: State<'_, Box<dyn RepositorioMonedas>>,
) -> Result<CuentaDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::crear_nueva_cuenta::ejecutar(
        datos,
        repo_cuentas.inner().as_ref(),
        repo_monedas.inner().as_ref(),
    )
    .await
}

#[tauri::command]
pub async fn listar_cuentas(
    repo: tauri::State<'_, Box<dyn aplicacion::puertos::RepositorioCuentas>>,
) -> Result<Vec<CuentaDTO>, String> {
    aplicacion::casos_uso::listar_cuentas::ejecutar(repo.inner().as_ref()).await
}

#[tauri::command]
pub fn obtener_saldo_inicial_cuenta(
    cuenta_id: String,
    repo_cuentas: tauri::State<'_, Box<dyn aplicacion::puertos::RepositorioCuentas>>,
    repo_eventos: tauri::State<'_, Box<dyn aplicacion::puertos::RepositorioEventos>>,
    repo_movimientos: tauri::State<'_, Box<dyn RepositorioMovimientos>>,
) -> Result<SaldoInicialCuentaDTO, String> {
    aplicacion::casos_uso::obtener_saldo_inicial_cuenta::ejecutar(
        &cuenta_id,
        repo_cuentas.inner().as_ref(),
        repo_eventos.inner().as_ref(),
        repo_movimientos.inner().as_ref(),
    )
}
