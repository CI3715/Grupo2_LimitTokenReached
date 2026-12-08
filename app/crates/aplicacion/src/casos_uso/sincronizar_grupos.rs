use crate::casos_uso::{procesar_cola_gastos, sincronizar_cambios};
use crate::puertos::{
    ClienteSocial, ErrorOperacion, Reloj, RepositorioCategorias, RepositorioColaGastos,
    RepositorioCuentas, RepositorioSincronizacion,
};

/// Sincroniza los grupos: primero reintenta los gastos offline y luego trae
/// los cambios del servidor.
///
/// La política de sesión vencida vive aquí: si el servidor responde 401, se
/// marca la sesión como vencida y se deja de sincronizar hasta que el usuario
/// vuelva a iniciar sesión.
pub async fn ejecutar(
    cliente: &dyn ClienteSocial,
    token: String,
    repo_sincronizacion: &dyn RepositorioSincronizacion,
    repo_cuentas: &dyn RepositorioCuentas,
    repo_categorias: &dyn RepositorioCategorias,
    repo_cola: &dyn RepositorioColaGastos,
    reloj: &dyn Reloj,
) -> Result<u64, ErrorOperacion> {
    if let Err(error) = procesar_cola_gastos::ejecutar(cliente, token.clone(), repo_cola).await {
        if error.status == Some(401) {
            let _ = repo_sincronizacion.guardar_sesion_vencida(true);
        }
        return Err(error);
    }

    match sincronizar_cambios::ejecutar(
        cliente,
        token,
        repo_sincronizacion,
        repo_cuentas,
        repo_categorias,
        reloj,
    )
    .await
    {
        Ok(cursor) => {
            let _ = repo_sincronizacion.guardar_sesion_vencida(false);
            Ok(cursor)
        }
        Err(error) => {
            if error.status == Some(401) {
                let _ = repo_sincronizacion.guardar_sesion_vencida(true);
            }
            Err(error)
        }
    }
}
