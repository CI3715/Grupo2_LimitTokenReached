from sqlalchemy import Connection, Engine, inspect, text

from cuentas_claras.dominio.validacion_usuario import normalizar_correo
from cuentas_claras.infraestructura.seguridad_correo import descifrar_correo


def _tiene_indice_unico_correo(conexion: Connection) -> bool:
    inspector = inspect(conexion)
    if any(
        indice["unique"] and indice["column_names"] == ["correo"]
        for indice in inspector.get_indexes("usuarios")
    ):
        return True
    return any(
        restriccion["column_names"] == ["correo"]
        for restriccion in inspector.get_unique_constraints("usuarios")
    )


def restaurar_correos_en_claro(engine: Engine) -> None:
    with engine.connect() as conexion:
        transaccion = conexion.begin()
        try:
            if engine.dialect.name == "sqlite":
                conexion.exec_driver_sql("BEGIN IMMEDIATE")
            inspector = inspect(conexion)
            if not inspector.has_table("usuarios"):
                transaccion.commit()
                return

            if engine.dialect.name == "postgresql":
                conexion.exec_driver_sql("LOCK TABLE usuarios IN ACCESS EXCLUSIVE MODE")

            columnas = {
                columna["name"] for columna in inspect(conexion).get_columns("usuarios")
            }
            tiene_correo_cifrado = "correo_cifrado" in columnas
            if not tiene_correo_cifrado and "correo" not in columnas:
                raise RuntimeError(
                    "No se encontró una columna de correo que se pueda restaurar."
                )

            columna_origen = "correo" if "correo" in columnas else "correo_cifrado"
            filas = conexion.execute(
                text(f"SELECT id, {columna_origen} AS correo_guardado FROM usuarios")
            ).all()
            correos: list[tuple[str, str]] = []
            ids_por_correo: dict[str, str] = {}
            for fila in filas:
                usuario_id = str(fila.id)
                correo_guardado = fila.correo_guardado
                if not isinstance(correo_guardado, str) or not correo_guardado:
                    raise RuntimeError(
                        "No se pueden restaurar usuarios con un correo vacío."
                    )

                if columna_origen == "correo_cifrado" and correo_guardado.startswith(
                    "v1:"
                ):
                    correo = descifrar_correo(correo_guardado, usuario_id)
                else:
                    correo = correo_guardado
                correo = normalizar_correo(correo)

                id_existente = ids_por_correo.get(correo)
                if id_existente is not None and id_existente != usuario_id:
                    raise RuntimeError(
                        "No se pueden restaurar correos duplicados tras normalizarlos."
                    )
                ids_por_correo[correo] = usuario_id
                correos.append((usuario_id, correo))

            if "correo_hmac" in columnas:
                conexion.exec_driver_sql("DROP INDEX IF EXISTS uq_usuarios_correo_hmac")
            if "correo" not in columnas:
                conexion.exec_driver_sql(
                    "ALTER TABLE usuarios RENAME COLUMN correo_cifrado TO correo"
                )

            for usuario_id, correo in correos:
                conexion.execute(
                    text("UPDATE usuarios SET correo = :correo WHERE id = :usuario_id"),
                    {"correo": correo, "usuario_id": usuario_id},
                )

            columnas = {
                columna["name"] for columna in inspect(conexion).get_columns("usuarios")
            }
            if "correo_hmac" in columnas:
                conexion.exec_driver_sql("ALTER TABLE usuarios DROP COLUMN correo_hmac")
            if "correo_cifrado" in columnas:
                conexion.exec_driver_sql(
                    "ALTER TABLE usuarios DROP COLUMN correo_cifrado"
                )

            if not _tiene_indice_unico_correo(conexion):
                conexion.exec_driver_sql(
                    "CREATE UNIQUE INDEX uq_usuarios_correo ON usuarios (correo)"
                )
            transaccion.commit()
        except Exception:
            transaccion.rollback()
            raise
