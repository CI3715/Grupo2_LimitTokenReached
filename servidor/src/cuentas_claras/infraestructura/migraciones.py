from sqlalchemy.engine import Engine

from cuentas_claras.infraestructura.configuracion import BASE_DIR


def aplicar_migraciones(engine: Engine) -> None:
    from alembic import command
    from alembic.config import Config

    config = Config(str(BASE_DIR / "servidor" / "alembic.ini"))
    url = engine.url.render_as_string(hide_password=False).replace("%", "%%")
    config.set_main_option("sqlalchemy.url", url)
    command.upgrade(config, "head")
