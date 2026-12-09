import hashlib
import json
from dataclasses import dataclass
from datetime import date, datetime
from typing import Protocol
from uuid import UUID, uuid4

from cuentas_claras.aplicacion.reloj import Reloj
from cuentas_claras.dominio.gasto_compartido import (
    ErrorGastoCompartido,
    dividir_gasto,
    monto_positivo_a_centimos,
)


@dataclass(frozen=True)
class SolicitudGasto:
    concepto: str
    monto: str
    fecha: date
    pagador: str
    regla: str
    participantes: tuple[str, ...]
    valores: dict[str, str]


@dataclass(frozen=True)
class MiembroGasto:
    id: str
    nombre_usuario: str


@dataclass(frozen=True)
class ContextoGrupoGasto:
    id: str
    moneda: str
    miembros: tuple[MiembroGasto, ...]


@dataclass(frozen=True)
class ParteGastoRegistrada:
    usuario_id: str
    usuario: str
    monto_centimos: int
    residuo: bool


@dataclass(frozen=True)
class GastoRegistrado:
    id: str
    partes: tuple[ParteGastoRegistrada, ...]


@dataclass(frozen=True)
class IdempotenciaRegistrada:
    usuario_id: str
    grupo_id: str
    huella_datos: str
    gasto: GastoRegistrado | None


@dataclass(frozen=True)
class NuevoGasto:
    id: str
    grupo_id: str
    usuario_id: str
    clave: str
    huella_datos: str
    concepto: str
    monto_centimos: int
    fecha: date
    pagador_id: str
    regla: str
    moneda: str
    creado_en: datetime
    partes: tuple[ParteGastoRegistrada, ...]


class RepositorioGastosCompartidos(Protocol):
    def buscar_idempotencia(self, clave: str) -> IdempotenciaRegistrada | None: ...

    def obtener_contexto(
        self, grupo_id: str, usuario_id: str
    ) -> ContextoGrupoGasto | None: ...

    def guardar(self, gasto: NuevoGasto) -> GastoRegistrado: ...


class ErrorRegistroGasto(Exception):
    def __init__(self, status_code: int, mensaje: str) -> None:
        super().__init__(mensaje)
        self.status_code = status_code
        self.mensaje = mensaje


@dataclass(frozen=True)
class ResultadoRegistroGasto:
    gasto: GastoRegistrado
    repetido: bool


def _huella_gasto(grupo_id: str, usuario_id: str, datos: SolicitudGasto) -> str:
    contenido = {
        "grupo": grupo_id,
        "usuario": usuario_id,
        "concepto": datos.concepto.strip(),
        "monto": datos.monto,
        "fecha": datos.fecha.isoformat(),
        "pagador": datos.pagador,
        "regla": datos.regla,
        "participantes": sorted(datos.participantes),
        "valores": dict(sorted(datos.valores.items())),
    }
    serializado = json.dumps(
        contenido,
        ensure_ascii=False,
        separators=(",", ":"),
        sort_keys=True,
    )
    return hashlib.sha256(serializado.encode("utf-8")).hexdigest()


class ServicioRegistroGasto:
    def __init__(
        self,
        repositorio: RepositorioGastosCompartidos,
        reloj: Reloj,
    ) -> None:
        self._repositorio = repositorio
        self._reloj = reloj

    def registrar(
        self,
        grupo_id: str,
        usuario_id: str,
        clave: str,
        datos: SolicitudGasto,
    ) -> ResultadoRegistroGasto:
        try:
            UUID(clave)
        except ValueError:
            raise ErrorRegistroGasto(
                400, "Idempotency-Key debe ser un UUID válido."
            ) from None

        huella = _huella_gasto(grupo_id, usuario_id, datos)
        existente = self._repositorio.buscar_idempotencia(clave)
        if existente is not None:
            if (
                existente.usuario_id != usuario_id
                or existente.grupo_id != grupo_id
                or existente.huella_datos != huella
            ):
                raise ErrorRegistroGasto(
                    409,
                    "La clave de idempotencia ya fue usada con datos distintos.",
                )
            if existente.gasto is None:
                raise ErrorRegistroGasto(
                    409,
                    "La operación idempotente no tiene un gasto asociado.",
                )
            return ResultadoRegistroGasto(existente.gasto, repetido=True)

        contexto = self._repositorio.obtener_contexto(grupo_id, usuario_id)
        if contexto is None:
            raise ErrorRegistroGasto(404, "Grupo no encontrado.")

        por_nombre = {miembro.nombre_usuario: miembro for miembro in contexto.miembros}
        if len(set(datos.participantes)) != len(datos.participantes):
            raise ErrorRegistroGasto(400, "Hay participantes duplicados.")
        pagador = por_nombre.get(datos.pagador)
        if pagador is None or any(
            nombre not in por_nombre for nombre in datos.participantes
        ):
            raise ErrorRegistroGasto(
                400,
                "El pagador y todos los participantes deben ser miembros aceptados.",
            )

        try:
            monto_centimos = monto_positivo_a_centimos(datos.monto, "El monto")
        except ErrorGastoCompartido as error:
            raise ErrorRegistroGasto(400, str(error)) from error

        concepto = datos.concepto.strip()
        if not concepto:
            raise ErrorRegistroGasto(400, "El concepto es obligatorio.")
        if datos.regla == "iguales" and datos.valores:
            raise ErrorRegistroGasto(400, "Valores no permitidos para partes iguales.")
        try:
            asignaciones = dividir_gasto(
                monto_centimos,
                datos.regla,
                datos.valores,
                list(datos.participantes),
            )
        except ErrorGastoCompartido as error:
            raise ErrorRegistroGasto(400, str(error)) from error

        partes = tuple(
            ParteGastoRegistrada(
                usuario_id=por_nombre[nombre].id,
                usuario=nombre,
                monto_centimos=asignaciones[nombre][0],
                residuo=asignaciones[nombre][1],
            )
            for nombre in sorted(datos.participantes)
        )
        nuevo = NuevoGasto(
            id=str(uuid4()),
            grupo_id=grupo_id,
            usuario_id=usuario_id,
            clave=clave,
            huella_datos=huella,
            concepto=concepto,
            monto_centimos=monto_centimos,
            fecha=datos.fecha,
            pagador_id=pagador.id,
            regla=datos.regla,
            moneda=contexto.moneda,
            creado_en=self._reloj.ahora(),
            partes=partes,
        )
        return ResultadoRegistroGasto(
            self._repositorio.guardar(nuevo),
            repetido=False,
        )
