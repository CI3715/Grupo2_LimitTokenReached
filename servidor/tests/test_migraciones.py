from importlib import import_module

from sqlalchemy import create_engine, inspect, text

from cuentas_claras.infraestructura.base_datos import Base
from cuentas_claras.infraestructura.migraciones import aplicar_migraciones

import_module("cuentas_claras.infraestructura.modelos_sociales")
import_module("cuentas_claras.infraestructura.modelos_usuario")


def test_migracion_crea_esquema_en_base_nueva(tmp_path) -> None:
    engine = create_engine(f"sqlite:///{tmp_path / 'nueva.db'}")
    try:
        aplicar_migraciones(engine)
        tablas = set(inspect(engine).get_table_names())
        assert {
            "usuarios",
            "amistades",
            "grupos",
            "miembros_grupo",
            "gastos",
            "partes_gasto",
            "cursores_cambios",
            "eventos_cambio",
            "idempotencia_gastos",
            "alembic_version",
        } <= tablas
    finally:
        engine.dispose()


def test_migracion_adopta_esquema_existente_sin_perder_usuarios(tmp_path) -> None:
    engine = create_engine(f"sqlite:///{tmp_path / 'existente.db'}")
    try:
        Base.metadata.create_all(engine)
        with engine.begin() as conexion:
            conexion.execute(
                text(
                    "INSERT INTO usuarios "
                    "(id, nombre_usuario, nombre_visible, correo, "
                    "hash_contrasena, fecha_alta) "
                    "VALUES ('id-existente', 'ana', 'Ana', 'ana@example.com', "
                    "'hash', '2026-12-08 00:00:00')"
                )
            )

        aplicar_migraciones(engine)

        with engine.connect() as conexion:
            usuario = conexion.execute(
                text("SELECT nombre_usuario FROM usuarios WHERE id = 'id-existente'")
            ).scalar_one()
        assert usuario == "ana"
    finally:
        engine.dispose()
