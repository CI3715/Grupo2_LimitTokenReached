use aplicacion::puertos::Reloj; // Importa el Trait definido en aplicacion
use chrono::{DateTime, Local, NaiveDate, Utc};
// Módulo para el repositorio en memoria (Pruebas QA)
pub mod repositorio_memoria;
//

pub mod almacen_archivos_fs;
pub mod autenticacion_http;
pub mod bd;
pub mod criptografia_respaldo;
mod fechas;
pub mod repositorio_categorias_sqlite;
pub mod repositorio_cola_gastos_sqlite;
pub mod repositorio_cuentas_sqlite;
pub mod repositorio_eventos_sqlite;
pub mod repositorio_monedas_sqlite;
pub mod repositorio_movimientos_sqlite;
pub mod repositorio_patrimonio_sqlite;
mod repositorio_perfiles_sqlite;
pub mod repositorio_preferencias_sqlite;
pub mod repositorio_presupuestos_sqlite;
pub mod repositorio_sincronizacion_sqlite;
pub mod repositorio_tasas_sqlite;
pub mod serializador_libro;
pub mod social_http;
pub mod transporte_carpeta;
pub mod transporte_git;
pub mod transporte_memoria;

pub use almacen_archivos_fs::AlmacenArchivosFs;
pub use autenticacion_http::{
    ClienteAutenticacionHttp, ErrorApi, InicioSesionHttp, RegistroUsuarioHttp, SesionHttp,
    UsuarioHttp,
};

pub use criptografia_respaldo::CifradorRespaldoAesGcm;
pub use repositorio_categorias_sqlite::RepositorioCategoriasSqlite;
pub use repositorio_cola_gastos_sqlite::RepositorioColaGastosSqlite;
pub use repositorio_cuentas_sqlite::RepositorioCuentasSqlite;
pub use repositorio_eventos_sqlite::RepositorioEventosSqlite;
pub use repositorio_monedas_sqlite::RepositorioMonedasSqlite;
pub use repositorio_movimientos_sqlite::RepositorioMovimientosSqlite;
pub use repositorio_patrimonio_sqlite::RepositorioPatrimonioSqlite;
pub use repositorio_perfiles_sqlite::{
    DestinoRespaldoGuardado, RepositorioPerfilesSqlite,
};
pub use repositorio_preferencias_sqlite::RepositorioPreferenciasSqlite;
pub use repositorio_presupuestos_sqlite::RepositorioPresupuestosSqlite;
pub use repositorio_sincronizacion_sqlite::RepositorioSincronizacionSqlite;
pub use repositorio_tasas_sqlite::RepositorioTasasSqlite;
pub use serializador_libro::SerializadorLibroPlano;
pub use social_http::{ClienteSocialHttp, SocialError};
pub use transporte_carpeta::TransporteCarpeta;
pub use transporte_git::TransporteGit;
pub use transporte_memoria::AdaptadorMemoria;

// Adaptador Real del Reloj del Sistema
pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn ahora(&self) -> DateTime<Utc> {
        Utc::now()
    }

    fn fecha_local(&self) -> NaiveDate {
        Local::now().date_naive()
    }
}
