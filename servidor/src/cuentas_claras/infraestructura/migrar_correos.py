from sqlalchemy import Engine, inspect, text

from cuentas_claras.dominio.validacion_usuario import normalizar_correo
from cuentas_claras.infraestructura.seguridad_correo import (
    cifrar_correo,
    descifrar_correo,
    hash_correo,
)


def migrar_correos(engine: Engine) -> None:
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

            inspector = inspect(conexion)
            columnas = {
                columna["name"] for columna in inspector.get_columns("usuarios")
            }
            columna_correo = (
                "correo_cifrado" if "correo_cifrado" in columnas else "correo"
            )
            if columna_correo not in columnas:
                raise RuntimeError(
                    "No se encontró la columna de correo esperada en usuarios."
                )

            tiene_hmac = "correo_hmac" in columnas
            consulta = (
                f"SELECT id, {columna_correo} AS correo_guardado"
                + (", correo_hmac" if tiene_hmac else "")
                + " FROM usuarios"
            )
            filas = conexion.execute(text(consulta)).all()
            migrados: list[tuple[str, str, str]] = []
            hashes_por_correo: dict[str, str] = {}
            for fila in filas:
                usuario_id = str(fila.id)
                correo_guardado = fila.correo_guardado
                if not isinstance(correo_guardado, str) or not correo_guardado:
                    raise RuntimeError(
                        "No se puede migrar usuarios con un correo vacío."
                    )

                if correo_guardado.startswith("v1:"):
                    correo = descifrar_correo(correo_guardado, usuario_id)
                    correo_cifrado = correo_guardado
                else:
                    correo = normalizar_correo(correo_guardado)
                    correo_cifrado = cifrar_correo(correo, usuario_id)

                correo_hmac = hash_correo(correo)
                id_existente = hashes_por_correo.get(correo_hmac)
                if id_existente is not None and id_existente != usuario_id:
                    raise RuntimeError(
                        "No se pueden migrar correos duplicados tras normalizarlos."
                    )
                hashes_por_correo[correo_hmac] = usuario_id
                migrados.append((usuario_id, correo_cifrado, correo_hmac))

            if columna_correo == "correo":
                conexion.exec_driver_sql(
                    "ALTER TABLE usuarios RENAME COLUMN correo TO correo_cifrado"
                )
            if not tiene_hmac:
                conexion.exec_driver_sql(
                    "ALTER TABLE usuarios ADD COLUMN correo_hmac VARCHAR(67)"
                )
            if engine.dialect.name == "postgresql":
                conexion.exec_driver_sql(
                    "ALTER TABLE usuarios ALTER COLUMN correo_cifrado TYPE TEXT"
                )

            for usuario_id, correo_cifrado, correo_hmac in migrados:
                conexion.execute(
                    text(
                        "UPDATE usuarios "
                        "SET correo_cifrado = :correo_cifrado, "
                        "correo_hmac = :correo_hmac "
                        "WHERE id = :usuario_id"
                    ),
                    {
                        "correo_cifrado": correo_cifrado,
                        "correo_hmac": correo_hmac,
                        "usuario_id": usuario_id,
                    },
                )

            conexion.exec_driver_sql(
                "CREATE UNIQUE INDEX IF NOT EXISTS uq_usuarios_correo_hmac "
                "ON usuarios (correo_hmac)"
            )
            transaccion.commit()
        except Exception:
            transaccion.rollback()
            raise
