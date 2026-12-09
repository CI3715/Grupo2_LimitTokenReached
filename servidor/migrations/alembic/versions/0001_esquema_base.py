import sqlalchemy as sa
from alembic import op
from sqlalchemy import inspect

revision = "0001_esquema_base"
down_revision = None
branch_labels = None
depends_on = None


def _crear_tabla_si_falta(
    nombre: str, *columnas: sa.Column[object], **opciones: object
) -> None:
    if not inspect(op.get_bind()).has_table(nombre):
        op.create_table(nombre, *columnas, **opciones)


def _crear_indice_si_falta(nombre: str, tabla: str, columnas: list[str]) -> None:
    existentes = {
        indice["name"] for indice in inspect(op.get_bind()).get_indexes(tabla)
    }
    if nombre not in existentes:
        op.create_index(nombre, tabla, columnas)


def upgrade() -> None:
    _crear_tabla_si_falta(
        "usuarios",
        sa.Column("id", sa.String(36), nullable=False),
        sa.Column("nombre_usuario", sa.String(30), nullable=False),
        sa.Column("nombre_visible", sa.String(120), nullable=False),
        sa.Column("correo", sa.String(320), nullable=False),
        sa.Column("hash_contrasena", sa.String(255), nullable=False),
        sa.Column("fecha_alta", sa.DateTime(timezone=True), nullable=False),
        sa.PrimaryKeyConstraint("id"),
        sa.UniqueConstraint("nombre_usuario", name="uq_usuarios_nombre"),
        sa.UniqueConstraint("correo", name="uq_usuarios_correo"),
    )
    _crear_tabla_si_falta(
        "amistades",
        sa.Column("id", sa.String(36), nullable=False),
        sa.Column("emisor_id", sa.String(36), nullable=False),
        sa.Column("destinatario_id", sa.String(36), nullable=False),
        sa.Column("estado", sa.String(16), nullable=False),
        sa.Column("creada_en", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["emisor_id"], ["usuarios.id"]),
        sa.ForeignKeyConstraint(["destinatario_id"], ["usuarios.id"]),
        sa.PrimaryKeyConstraint("id"),
    )
    _crear_tabla_si_falta(
        "grupos",
        sa.Column("id", sa.String(36), nullable=False),
        sa.Column("nombre", sa.String(120), nullable=False),
        sa.Column("descripcion", sa.String(1000), nullable=True),
        sa.Column("moneda", sa.String(3), nullable=False),
        sa.Column("actividad", sa.String(200), nullable=True),
        sa.Column("creador_id", sa.String(36), nullable=False),
        sa.Column("creado_en", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["creador_id"], ["usuarios.id"]),
        sa.PrimaryKeyConstraint("id"),
    )
    _crear_tabla_si_falta(
        "miembros_grupo",
        sa.Column("id", sa.String(36), nullable=False),
        sa.Column("grupo_id", sa.String(36), nullable=False),
        sa.Column("usuario_id", sa.String(36), nullable=False),
        sa.Column("rol", sa.String(16), nullable=False),
        sa.Column("estado", sa.String(16), nullable=False),
        sa.Column("invitado_por_id", sa.String(36), nullable=False),
        sa.Column("creada_en", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["grupo_id"], ["grupos.id"]),
        sa.ForeignKeyConstraint(["usuario_id"], ["usuarios.id"]),
        sa.ForeignKeyConstraint(["invitado_por_id"], ["usuarios.id"]),
        sa.PrimaryKeyConstraint("id"),
        sa.UniqueConstraint("grupo_id", "usuario_id", name="uq_miembro_grupo_usuario"),
    )
    _crear_tabla_si_falta(
        "gastos",
        sa.Column("id", sa.String(36), nullable=False),
        sa.Column("grupo_id", sa.String(36), nullable=False),
        sa.Column("concepto", sa.String(200), nullable=False),
        sa.Column("monto_centimos", sa.Integer(), nullable=False),
        sa.Column("fecha", sa.Date(), nullable=False),
        sa.Column("pagador_id", sa.String(36), nullable=False),
        sa.Column("regla", sa.String(16), nullable=False),
        sa.Column("creado_en", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["grupo_id"], ["grupos.id"]),
        sa.ForeignKeyConstraint(["pagador_id"], ["usuarios.id"]),
        sa.PrimaryKeyConstraint("id"),
    )
    _crear_tabla_si_falta(
        "partes_gasto",
        sa.Column("id", sa.String(36), nullable=False),
        sa.Column("gasto_id", sa.String(36), nullable=False),
        sa.Column("usuario_id", sa.String(36), nullable=False),
        sa.Column("monto_centimos", sa.Integer(), nullable=False),
        sa.Column("recibio_residuo", sa.Boolean(), nullable=False),
        sa.ForeignKeyConstraint(["gasto_id"], ["gastos.id"]),
        sa.ForeignKeyConstraint(["usuario_id"], ["usuarios.id"]),
        sa.PrimaryKeyConstraint("id"),
        sa.UniqueConstraint("gasto_id", "usuario_id", name="uq_parte_gasto_usuario"),
    )
    _crear_tabla_si_falta(
        "cursores_cambios",
        sa.Column("usuario_id", sa.String(36), nullable=False),
        sa.Column("posicion", sa.Integer(), nullable=False),
        sa.ForeignKeyConstraint(["usuario_id"], ["usuarios.id"]),
        sa.PrimaryKeyConstraint("usuario_id"),
        sa.UniqueConstraint("usuario_id", name="uq_cursor_cambios_usuario"),
    )
    _crear_tabla_si_falta(
        "eventos_cambio",
        sa.Column("id", sa.String(36), nullable=False),
        sa.Column("usuario_id", sa.String(36), nullable=False),
        sa.Column("posicion", sa.Integer(), nullable=False),
        sa.Column("grupo_id", sa.String(36), nullable=False),
        sa.Column("gasto_id", sa.String(36), nullable=False),
        sa.Column("tipo", sa.String(64), nullable=False),
        sa.Column("concepto", sa.String(200), nullable=False),
        sa.Column("fecha", sa.Date(), nullable=False),
        sa.Column("moneda", sa.String(3), nullable=False),
        sa.Column("monto_centimos", sa.Integer(), nullable=False),
        sa.Column("incluye_redondeo", sa.Boolean(), nullable=False),
        sa.Column("creado_en", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["usuario_id"], ["usuarios.id"]),
        sa.ForeignKeyConstraint(["grupo_id"], ["grupos.id"]),
        sa.ForeignKeyConstraint(["gasto_id"], ["gastos.id"]),
        sa.PrimaryKeyConstraint("id"),
        sa.UniqueConstraint(
            "usuario_id", "posicion", name="uq_evento_cambio_usuario_posicion"
        ),
    )
    _crear_tabla_si_falta(
        "idempotencia_gastos",
        sa.Column("clave", sa.String(36), nullable=False),
        sa.Column("usuario_id", sa.String(36), nullable=False),
        sa.Column("grupo_id", sa.String(36), nullable=False),
        sa.Column("gasto_id", sa.String(36), nullable=False),
        sa.Column("huella_datos", sa.String(64), nullable=False),
        sa.Column("creada_en", sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(["usuario_id"], ["usuarios.id"]),
        sa.ForeignKeyConstraint(["grupo_id"], ["grupos.id"]),
        sa.ForeignKeyConstraint(["gasto_id"], ["gastos.id"]),
        sa.PrimaryKeyConstraint("clave"),
        sa.UniqueConstraint("clave", name="uq_idempotencia_gasto_clave"),
    )

    for tabla, indice, columnas in (
        ("amistades", "ix_amistades_emisor_id", ["emisor_id"]),
        ("amistades", "ix_amistades_destinatario_id", ["destinatario_id"]),
        ("amistades", "ix_amistades_estado", ["estado"]),
        ("miembros_grupo", "ix_miembros_grupo_grupo_id", ["grupo_id"]),
        ("miembros_grupo", "ix_miembros_grupo_usuario_id", ["usuario_id"]),
        ("miembros_grupo", "ix_miembros_grupo_estado", ["estado"]),
        ("gastos", "ix_gastos_grupo_id", ["grupo_id"]),
        ("partes_gasto", "ix_partes_gasto_gasto_id", ["gasto_id"]),
        ("partes_gasto", "ix_partes_gasto_usuario_id", ["usuario_id"]),
        ("eventos_cambio", "ix_eventos_cambio_usuario_id", ["usuario_id"]),
        ("eventos_cambio", "ix_eventos_cambio_grupo_id", ["grupo_id"]),
        ("eventos_cambio", "ix_eventos_cambio_gasto_id", ["gasto_id"]),
        ("idempotencia_gastos", "ix_idempotencia_gastos_usuario_id", ["usuario_id"]),
    ):
        _crear_indice_si_falta(indice, tabla, columnas)


def downgrade() -> None:
    raise NotImplementedError("La migración inicial conserva el esquema existente.")
