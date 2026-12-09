from typing import Annotated

from fastapi import Depends
from sqlalchemy.orm import Session

from cuentas_claras.aplicacion.reloj import Reloj
from cuentas_claras.aplicacion.servicios_gastos_sociales import (
    ServicioRegistroGasto,
)
from cuentas_claras.infraestructura.base_datos import obtener_db
from cuentas_claras.infraestructura.reloj_sistema import RelojSistema
from cuentas_claras.infraestructura.repositorio_gastos_sqlalchemy import (
    RepositorioGastosSqlAlchemy,
)


def obtener_repositorio_gastos(
    sesion: Annotated[Session, Depends(obtener_db)],
) -> RepositorioGastosSqlAlchemy:
    return RepositorioGastosSqlAlchemy(sesion)


def obtener_reloj_gastos() -> Reloj:
    return RelojSistema()


def obtener_servicio_registro_gasto(
    repositorio: Annotated[
        RepositorioGastosSqlAlchemy, Depends(obtener_repositorio_gastos)
    ],
    reloj: Annotated[Reloj, Depends(obtener_reloj_gastos)],
) -> ServicioRegistroGasto:
    return ServicioRegistroGasto(repositorio, reloj)
