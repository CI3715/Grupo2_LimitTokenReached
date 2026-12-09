from collections.abc import Generator
from pathlib import Path

from sqlalchemy import create_engine
from sqlalchemy.orm import Session, sessionmaker

from cuentas_claras.infraestructura.base import Base as Base
from cuentas_claras.infraestructura.configuracion import BASE_DIR, settings
from cuentas_claras.infraestructura.url_base_datos import normalizar_url_base_datos

if settings.DATABASE_URL:
    engine = create_engine(
        normalizar_url_base_datos(settings.DATABASE_URL),
        pool_pre_ping=True,
    )
else:
    ruta_db = Path(settings.DATABASE_PATH)
    if not ruta_db.is_absolute():
        ruta_db = BASE_DIR / ruta_db
    ruta_db.parent.mkdir(parents=True, exist_ok=True)
    engine = create_engine(
        f"sqlite:///{ruta_db.as_posix()}",
        connect_args={"check_same_thread": False},
    )
SessionLocal = sessionmaker(bind=engine, autoflush=False, expire_on_commit=False)


def obtener_db() -> Generator[Session, None, None]:
    db = SessionLocal()
    try:
        yield db
    finally:
        db.close()
