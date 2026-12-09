import os
from importlib import import_module
from pathlib import Path

from alembic import context
from sqlalchemy import engine_from_config, pool

from cuentas_claras.infraestructura.base import Base
from cuentas_claras.infraestructura.url_base_datos import normalizar_url_base_datos

config = context.config
database_url = os.environ.get("DATABASE_URL")
if database_url:
    url = normalizar_url_base_datos(database_url).replace("%", "%%")
    config.set_main_option("sqlalchemy.url", url)
elif config.get_main_option("sqlalchemy.url") == "sqlite://":
    ruta_db = Path(os.environ.get("DATABASE_PATH", "servidor/data/usuarios_auth.db"))
    if not ruta_db.is_absolute():
        ruta_db = Path(__file__).resolve().parents[3] / ruta_db
    ruta_db.parent.mkdir(parents=True, exist_ok=True)
    config.set_main_option("sqlalchemy.url", f"sqlite:///{ruta_db.as_posix()}")

for modulo in (
    "cuentas_claras.infraestructura.modelos_sociales",
    "cuentas_claras.infraestructura.modelos_usuario",
):
    import_module(modulo)

target_metadata = Base.metadata


def run_migrations_offline() -> None:
    url = config.get_main_option("sqlalchemy.url")
    context.configure(
        url=url,
        target_metadata=target_metadata,
        literal_binds=True,
        dialect_opts={"paramstyle": "named"},
    )
    with context.begin_transaction():
        context.run_migrations()


def run_migrations_online() -> None:
    connectable = engine_from_config(
        config.get_section(config.config_ini_section, {}),
        prefix="sqlalchemy.",
        poolclass=pool.NullPool,
    )
    with connectable.connect() as connection:
        context.configure(connection=connection, target_metadata=target_metadata)
        with context.begin_transaction():
            context.run_migrations()


if context.is_offline_mode():
    run_migrations_offline()
else:
    run_migrations_online()
