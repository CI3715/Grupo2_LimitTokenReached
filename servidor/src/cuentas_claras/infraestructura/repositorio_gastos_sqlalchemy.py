from uuid import uuid4

from sqlalchemy import select
from sqlalchemy.orm import Session

from cuentas_claras.aplicacion.servicios_gastos_sociales import (
    ContextoGrupoGasto,
    GastoRegistrado,
    IdempotenciaRegistrada,
    MiembroGasto,
    NuevoGasto,
    ParteGastoRegistrada,
)
from cuentas_claras.infraestructura.modelos_sociales import (
    CursorCambiosDB,
    EventoCambioDB,
    GastoDB,
    GrupoDB,
    IdempotenciaGastoDB,
    MiembroGrupoDB,
    ParteGastoDB,
)
from cuentas_claras.infraestructura.modelos_usuario import UsuarioDB


class RepositorioGastosSqlAlchemy:
    def __init__(self, sesion: Session) -> None:
        self._sesion = sesion

    def buscar_idempotencia(self, clave: str) -> IdempotenciaRegistrada | None:
        registro = self._sesion.get(IdempotenciaGastoDB, clave)
        if registro is None:
            return None

        gasto = self._sesion.get(GastoDB, registro.gasto_id)
        return IdempotenciaRegistrada(
            usuario_id=registro.usuario_id,
            grupo_id=registro.grupo_id,
            huella_datos=registro.huella_datos,
            gasto=self._leer_gasto(gasto) if gasto is not None else None,
        )

    def obtener_contexto(
        self, grupo_id: str, usuario_id: str
    ) -> ContextoGrupoGasto | None:
        grupo = self._sesion.scalar(
            select(GrupoDB)
            .join(MiembroGrupoDB, MiembroGrupoDB.grupo_id == GrupoDB.id)
            .where(
                GrupoDB.id == grupo_id,
                MiembroGrupoDB.usuario_id == usuario_id,
                MiembroGrupoDB.estado == "aceptada",
            )
        )
        if grupo is None:
            return None

        miembros = self._sesion.scalars(
            select(UsuarioDB)
            .join(MiembroGrupoDB, MiembroGrupoDB.usuario_id == UsuarioDB.id)
            .where(
                MiembroGrupoDB.grupo_id == grupo_id,
                MiembroGrupoDB.estado == "aceptada",
            )
        ).all()
        return ContextoGrupoGasto(
            id=grupo.id,
            moneda=grupo.moneda,
            miembros=tuple(
                MiembroGasto(id=miembro.id, nombre_usuario=miembro.nombre_usuario)
                for miembro in miembros
            ),
        )

    def guardar(self, gasto: NuevoGasto) -> GastoRegistrado:
        modelo_gasto = GastoDB(
            id=gasto.id,
            grupo_id=gasto.grupo_id,
            concepto=gasto.concepto,
            monto_centimos=gasto.monto_centimos,
            fecha=gasto.fecha,
            pagador_id=gasto.pagador_id,
            regla=gasto.regla,
            creado_en=gasto.creado_en,
        )
        self._sesion.add(modelo_gasto)
        self._sesion.flush()

        for parte in gasto.partes:
            self._sesion.add(
                ParteGastoDB(
                    id=str(uuid4()),
                    gasto_id=gasto.id,
                    usuario_id=parte.usuario_id,
                    monto_centimos=parte.monto_centimos,
                    recibio_residuo=parte.residuo,
                )
            )

            cursor = self._sesion.get(CursorCambiosDB, parte.usuario_id)
            if cursor is None:
                cursor = CursorCambiosDB(usuario_id=parte.usuario_id, posicion=0)
                self._sesion.add(cursor)
            cursor.posicion += 1
            self._sesion.add(
                EventoCambioDB(
                    id=str(uuid4()),
                    usuario_id=parte.usuario_id,
                    posicion=cursor.posicion,
                    grupo_id=gasto.grupo_id,
                    gasto_id=gasto.id,
                    tipo="GastoDeGrupoRegistrado",
                    concepto=gasto.concepto,
                    fecha=gasto.fecha,
                    moneda=gasto.moneda,
                    monto_centimos=parte.monto_centimos,
                    incluye_redondeo=parte.residuo,
                    creado_en=gasto.creado_en,
                )
            )

        self._sesion.add(
            IdempotenciaGastoDB(
                clave=gasto.clave,
                usuario_id=gasto.usuario_id,
                grupo_id=gasto.grupo_id,
                gasto_id=gasto.id,
                huella_datos=gasto.huella_datos,
                creada_en=gasto.creado_en,
            )
        )
        self._sesion.commit()
        return GastoRegistrado(id=gasto.id, partes=gasto.partes)

    def _leer_gasto(self, gasto: GastoDB) -> GastoRegistrado:
        filas = self._sesion.execute(
            select(ParteGastoDB, UsuarioDB)
            .join(UsuarioDB, UsuarioDB.id == ParteGastoDB.usuario_id)
            .where(ParteGastoDB.gasto_id == gasto.id)
        ).all()
        partes = tuple(
            sorted(
                (
                    ParteGastoRegistrada(
                        usuario_id=usuario.id,
                        usuario=usuario.nombre_usuario,
                        monto_centimos=parte.monto_centimos,
                        residuo=parte.recibio_residuo,
                    )
                    for parte, usuario in filas
                ),
                key=lambda parte: parte.usuario,
            )
        )
        return GastoRegistrado(id=gasto.id, partes=partes)
