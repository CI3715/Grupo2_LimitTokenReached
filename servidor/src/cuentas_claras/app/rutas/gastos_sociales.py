from typing import Annotated

from fastapi import APIRouter, Depends, Header, HTTPException, status
from fastapi.responses import JSONResponse

from cuentas_claras.aplicacion.servicios_gastos_sociales import (
    ErrorRegistroGasto,
    ServicioRegistroGasto,
    SolicitudGasto,
)
from cuentas_claras.app.dependencias import obtener_servicio_registro_gasto
from cuentas_claras.app.rutas.autenticacion import obtener_usuario_actual
from cuentas_claras.contrato.social import RegistrarGastoRequest
from cuentas_claras.dominio.usuario import Usuario

router = APIRouter()


def _a_monto(centimos: int) -> str:
    signo = "-" if centimos < 0 else ""
    absoluto = abs(centimos)
    return f"{signo}{absoluto // 100}.{absoluto % 100:02d}"


@router.post("/grupos/{id}/gastos")
def registrar_gasto(
    id: str,
    datos: RegistrarGastoRequest,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    servicio: Annotated[
        ServicioRegistroGasto, Depends(obtener_servicio_registro_gasto)
    ],
    idempotency_key: Annotated[
        str | None,
        Header(alias="Idempotency-Key"),
    ] = None,
) -> JSONResponse:
    if idempotency_key is None:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail="El encabezado Idempotency-Key es obligatorio.",
        )

    solicitud = SolicitudGasto(
        concepto=datos.concepto,
        monto=datos.monto,
        fecha=datos.fecha,
        pagador=datos.pagador,
        regla=datos.regla,
        participantes=tuple(datos.participantes),
        valores=datos.valores,
    )
    try:
        resultado = servicio.registrar(
            grupo_id=id,
            usuario_id=actor.id,
            clave=idempotency_key.strip(),
            datos=solicitud,
        )
    except ErrorRegistroGasto as error:
        raise HTTPException(
            status_code=error.status_code,
            detail=error.mensaje,
        ) from error

    partes = [
        {
            "usuario": parte.usuario,
            "monto": _a_monto(parte.monto_centimos),
            "residuo": parte.residuo,
        }
        for parte in resultado.gasto.partes
    ]
    return JSONResponse(
        status_code=(
            status.HTTP_200_OK if resultado.repetido else status.HTTP_201_CREATED
        ),
        content={"id": resultado.gasto.id, "partes": partes},
    )
