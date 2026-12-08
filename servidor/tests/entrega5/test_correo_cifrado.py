import json

import pytest
from sqlalchemy import create_engine, inspect, text

from cuentas_claras.infraestructura.migrar_correos import migrar_correos
from cuentas_claras.infraestructura.seguridad_correo import (
    cifrar_correo,
    descifrar_correo,
    hash_correo,
)


def test_hash_correo_es_estable_tras_normalizar_y_no_revela_direccion() -> None:
    correo = "Usuario.QA@example.com"

    hash_canonico = hash_correo(correo)
    assert hash_correo("  usuario.qa@EXAMPLE.COM ") == hash_canonico
    assert hash_canonico.startswith("h1:")
    assert correo.casefold() not in hash_canonico


def test_cifrado_correo_usa_nonce_y_vincula_el_cifrado_al_usuario() -> None:
    correo = "usuario.qa@example.com"
    primero = cifrar_correo(correo, "usuario-1")
    segundo = cifrar_correo(correo, "usuario-1")

    assert primero != segundo
    assert correo not in primero
    assert descifrar_correo(primero, "usuario-1") == correo
    with pytest.raises(RuntimeError, match="No se pudo descifrar"):
        descifrar_correo(primero, "usuario-2")


def test_migracion_cifra_correos_legacy_y_es_idempotente() -> None:
    engine = create_engine("sqlite://")
    with engine.begin() as conexion:
        conexion.exec_driver_sql(
            "CREATE TABLE usuarios (id VARCHAR(36) PRIMARY KEY, "
            "correo VARCHAR(320) NOT NULL UNIQUE)"
        )
        conexion.execute(
            text("INSERT INTO usuarios (id, correo) VALUES (:id, :correo)"),
            [
                {"id": "usuario-1", "correo": "uno@example.com"},
                {"id": "usuario-2", "correo": "dos@example.com"},
            ],
        )

    try:
        migrar_correos(engine)
        columnas = {
            columna["name"] for columna in inspect(engine).get_columns("usuarios")
        }
        assert "correo" not in columnas
        assert {"correo_cifrado", "correo_hmac"} <= columnas

        with engine.connect() as conexion:
            filas = conexion.execute(
                text("SELECT id, correo_cifrado, correo_hmac FROM usuarios ORDER BY id")
            ).all()
        originales = {
            "usuario-1": "uno@example.com",
            "usuario-2": "dos@example.com",
        }
        valores_cifrados = {fila.id: fila.correo_cifrado for fila in filas}
        for fila in filas:
            correo = originales[fila.id]
            assert correo not in json.dumps(dict(fila._mapping))
            assert fila.correo_cifrado.startswith("v1:")
            assert descifrar_correo(fila.correo_cifrado, fila.id) == correo
            assert fila.correo_hmac == hash_correo(correo)

        migrar_correos(engine)
        with engine.connect() as conexion:
            migrados_de_nuevo = conexion.execute(
                text("SELECT id, correo_cifrado FROM usuarios ORDER BY id")
            ).all()
        assert {
            fila.id: fila.correo_cifrado for fila in migrados_de_nuevo
        } == valores_cifrados
    finally:
        engine.dispose()


def test_migracion_duplicada_no_deja_schema_ni_correos_a_medio_migrar() -> None:
    engine = create_engine("sqlite://")
    with engine.begin() as conexion:
        conexion.exec_driver_sql(
            "CREATE TABLE usuarios (id VARCHAR(36) PRIMARY KEY, "
            "correo VARCHAR(320) NOT NULL UNIQUE)"
        )
        conexion.execute(
            text("INSERT INTO usuarios (id, correo) VALUES (:id, :correo)"),
            [
                {"id": "usuario-1", "correo": "uno@example.com"},
                {"id": "usuario-2", "correo": "UNO@example.com"},
            ],
        )

    try:
        with pytest.raises(RuntimeError, match="correos duplicados"):
            migrar_correos(engine)
        columnas = {
            columna["name"] for columna in inspect(engine).get_columns("usuarios")
        }
        assert "correo" in columnas
        assert "correo_cifrado" not in columnas
        with engine.connect() as conexion:
            correos = (
                conexion.execute(text("SELECT correo FROM usuarios ORDER BY id"))
                .scalars()
                .all()
            )
        assert correos == ["uno@example.com", "UNO@example.com"]
    finally:
        engine.dispose()
