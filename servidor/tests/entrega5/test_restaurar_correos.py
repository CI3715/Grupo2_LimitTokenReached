import base64
import os

import pytest
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from sqlalchemy import create_engine, inspect, text

from cuentas_claras.infraestructura.configuracion import settings
from cuentas_claras.infraestructura.restaurar_correos import (
    restaurar_correos_en_claro,
)


def _correo_cifrado(correo: str, usuario_id: str) -> str:
    clave = bytes.fromhex(settings.EMAIL_ENCRYPTION_KEY.get_secret_value())
    nonce = os.urandom(12)
    cifrado = AESGCM(clave).encrypt(
        nonce,
        correo.encode("utf-8"),
        usuario_id.encode("utf-8"),
    )
    contenido = base64.urlsafe_b64encode(nonce + cifrado).decode("ascii").rstrip("=")
    return f"v1:{contenido}"


def _crear_esquema_cifrado(engine) -> None:  # type: ignore[no-untyped-def]
    with engine.begin() as conexion:
        conexion.exec_driver_sql(
            "CREATE TABLE usuarios ("
            "id VARCHAR(36) PRIMARY KEY, "
            "correo_cifrado TEXT NOT NULL, "
            "correo_hmac VARCHAR(67) NOT NULL)"
        )
        conexion.exec_driver_sql(
            "CREATE UNIQUE INDEX uq_usuarios_correo_hmac " "ON usuarios (correo_hmac)"
        )


def test_restaurar_correos_cifrados_a_texto_claro_es_idempotente() -> None:
    engine = create_engine("sqlite://")
    _crear_esquema_cifrado(engine)
    correos = {
        "usuario-1": "uno@example.com",
        "usuario-2": "dos@example.com",
    }
    with engine.begin() as conexion:
        for usuario_id, correo in correos.items():
            conexion.execute(
                text(
                    "INSERT INTO usuarios (id, correo_cifrado, correo_hmac) "
                    "VALUES (:id, :correo_cifrado, :correo_hmac)"
                ),
                {
                    "id": usuario_id,
                    "correo_cifrado": _correo_cifrado(correo, usuario_id),
                    "correo_hmac": f"h1:{usuario_id}",
                },
            )

    try:
        restaurar_correos_en_claro(engine)
        columnas = {
            columna["name"] for columna in inspect(engine).get_columns("usuarios")
        }
        assert "correo" in columnas
        assert "correo_cifrado" not in columnas
        assert "correo_hmac" not in columnas

        with engine.connect() as conexion:
            filas = conexion.execute(
                text("SELECT id, correo FROM usuarios ORDER BY id")
            ).all()
        assert {fila.id: fila.correo for fila in filas} == correos

        restaurar_correos_en_claro(engine)
        with engine.connect() as conexion:
            filas_repetidas = conexion.execute(
                text("SELECT id, correo FROM usuarios ORDER BY id")
            ).all()
        assert {fila.id: fila.correo for fila in filas_repetidas} == correos
    finally:
        engine.dispose()


def test_restauracion_con_correo_duplicado_revierte_la_transaccion() -> None:
    engine = create_engine("sqlite://")
    _crear_esquema_cifrado(engine)
    with engine.begin() as conexion:
        for usuario_id, correo in (
            ("usuario-1", "uno@example.com"),
            ("usuario-2", "UNO@example.com"),
        ):
            conexion.execute(
                text(
                    "INSERT INTO usuarios (id, correo_cifrado, correo_hmac) "
                    "VALUES (:id, :correo_cifrado, :correo_hmac)"
                ),
                {
                    "id": usuario_id,
                    "correo_cifrado": _correo_cifrado(correo, usuario_id),
                    "correo_hmac": f"h1:{usuario_id}",
                },
            )

    try:
        with pytest.raises(RuntimeError, match="correos duplicados"):
            restaurar_correos_en_claro(engine)
        columnas = {
            columna["name"] for columna in inspect(engine).get_columns("usuarios")
        }
        assert "correo_cifrado" in columnas
        assert "correo_hmac" in columnas
        assert "correo" not in columnas
    finally:
        engine.dispose()
