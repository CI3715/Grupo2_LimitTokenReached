from datetime import datetime, timezone
from decimal import Decimal
from typing import Annotated
from uuid import uuid4

from fastapi import APIRouter, Depends, HTTPException, Query, Response, status
from sqlalchemy import and_, or_, select
from sqlalchemy.orm import Session

from cuentas_claras.app.rutas.autenticacion import obtener_usuario_actual
from cuentas_claras.app.rutas.gastos_sociales import router as gastos_router
from cuentas_claras.contrato.sincronizacion import (
    EventoCambioDTO,
    RespuestaCambiosDTO,
)
from cuentas_claras.contrato.social import (
    CrearAmistadRequest,
    CrearGrupoRequest,
    InvitarMiembroRequest,
    RespuestaRequest,
)
from cuentas_claras.dominio.usuario import Usuario
from cuentas_claras.infraestructura.base_datos import obtener_db
from cuentas_claras.infraestructura.modelos_sociales import (
    AmistadDB,
    EventoCambioDB,
    GastoDB,
    GrupoDB,
    MiembroGrupoDB,
    ParteGastoDB,
)
from cuentas_claras.infraestructura.modelos_usuario import UsuarioDB

router = APIRouter()
NO_ES_MIEMBRO = "Grupo no encontrado."


def _error(codigo: int, mensaje: str) -> HTTPException:
    return HTTPException(status_code=codigo, detail=mensaje)


def _evento_cambio_dto(evento: EventoCambioDB) -> EventoCambioDTO:
    return EventoCambioDTO(
        id_evento=evento.id,
        tipo=evento.tipo,
        grupo_id=evento.grupo_id,
        gasto_id=evento.gasto_id,
        concepto=evento.concepto,
        fecha=datetime.combine(
            evento.fecha,
            datetime.min.time(),
            tzinfo=timezone.utc,
        ),
        moneda=evento.moneda,
        monto_parte=Decimal(evento.monto_centimos).scaleb(-2),
        incluye_redondeo=evento.incluye_redondeo,
        posicion_cursor=evento.posicion,
    )


def _usuario_por_nombre(db: Session, nombre: str) -> UsuarioDB:
    usuario = db.scalar(select(UsuarioDB).where(UsuarioDB.nombre_usuario == nombre))
    if usuario is None:
        raise _error(status.HTTP_404_NOT_FOUND, "Usuario no encontrado.")
    return usuario


def _grupo_miembro(db: Session, grupo_id: str, usuario_id: str) -> GrupoDB:
    grupo = db.scalar(
        select(GrupoDB)
        .join(MiembroGrupoDB, MiembroGrupoDB.grupo_id == GrupoDB.id)
        .where(
            GrupoDB.id == grupo_id,
            MiembroGrupoDB.usuario_id == usuario_id,
            MiembroGrupoDB.estado == "aceptada",
        )
    )
    if grupo is None:
        raise _error(status.HTTP_404_NOT_FOUND, NO_ES_MIEMBRO)
    return grupo


def _a_monto(centimos: int) -> str:
    signo = "-" if centimos < 0 else ""
    absoluto = abs(centimos)
    return f"{signo}{absoluto // 100}.{absoluto % 100:02d}"


@router.get("/usuarios")
def buscar_usuario(
    usuario: str,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, str]:
    del actor
    if not usuario:
        raise _error(
            status.HTTP_400_BAD_REQUEST, "El nombre de usuario es obligatorio."
        )
    encontrado = _usuario_por_nombre(db, usuario)
    return {
        "nombre_usuario": encontrado.nombre_usuario,
        "nombre_visible": encontrado.nombre_visible,
    }


@router.post("/amistades", status_code=status.HTTP_201_CREATED)
def invitar_amigo(
    datos: CrearAmistadRequest,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, str]:
    destino = _usuario_por_nombre(db, datos.usuario)
    if destino.id == actor.id:
        raise _error(status.HTTP_400_BAD_REQUEST, "No puedes invitarte a ti mismo.")

    relacion = db.scalar(
        select(AmistadDB).where(
            or_(
                and_(
                    AmistadDB.emisor_id == actor.id,
                    AmistadDB.destinatario_id == destino.id,
                ),
                and_(
                    AmistadDB.emisor_id == destino.id,
                    AmistadDB.destinatario_id == actor.id,
                ),
            ),
            AmistadDB.estado.in_(("pendiente", "aceptada")),
        )
    )
    if relacion is not None:
        raise _error(
            status.HTTP_409_CONFLICT,
            "La invitación ya existe o ya son amigos.",
        )

    invitacion = AmistadDB(
        id=str(uuid4()),
        emisor_id=actor.id,
        destinatario_id=destino.id,
        estado="pendiente",
        creada_en=datetime.now(timezone.utc),
    )
    db.add(invitacion)
    db.commit()
    return {"id": invitacion.id}


@router.post("/amistades/{id}/respuesta")
def responder_amistad(
    id: str,
    datos: RespuestaRequest,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, str]:
    invitacion = db.get(AmistadDB, id)
    if invitacion is None:
        raise _error(status.HTTP_404_NOT_FOUND, "Invitación no encontrada.")
    if invitacion.destinatario_id != actor.id:
        raise _error(status.HTTP_403_FORBIDDEN, "Solo el destinatario puede responder.")
    if invitacion.estado != "pendiente":
        raise _error(status.HTTP_409_CONFLICT, "La invitación ya fue respondida.")
    invitacion.estado = "aceptada" if datos.aceptar else "rechazada"
    db.commit()
    return {"estado": invitacion.estado}


@router.get("/amistades/{nombre_usuario}/id")
def obtener_id_amistad(
    nombre_usuario: str,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, str]:
    destino = _usuario_por_nombre(db, nombre_usuario)
    amistad = db.scalar(
        select(AmistadDB).where(
            AmistadDB.estado == "aceptada",
            or_(
                and_(
                    AmistadDB.emisor_id == actor.id,
                    AmistadDB.destinatario_id == destino.id,
                ),
                and_(
                    AmistadDB.emisor_id == destino.id,
                    AmistadDB.destinatario_id == actor.id,
                ),
            ),
        )
    )
    if amistad is None:
        raise _error(status.HTTP_404_NOT_FOUND, "Amistad no encontrada.")
    return {"id": amistad.id}


@router.get("/amistades")
def listar_amistades(
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, list[dict[str, str]]]:
    relaciones = db.scalars(
        select(AmistadDB).where(
            or_(AmistadDB.emisor_id == actor.id, AmistadDB.destinatario_id == actor.id)
        )
    ).all()
    amigos: list[dict[str, str]] = []
    enviadas: list[dict[str, str]] = []
    recibidas: list[dict[str, str]] = []
    for relacion in relaciones:
        if relacion.estado == "aceptada":
            otro_id = (
                relacion.destinatario_id
                if relacion.emisor_id == actor.id
                else relacion.emisor_id
            )
            otro = db.get(UsuarioDB, otro_id)
            if otro is not None:
                amigos.append(
                    {
                        "nombre_usuario": otro.nombre_usuario,
                        "nombre_visible": otro.nombre_visible,
                    }
                )
        elif relacion.estado == "pendiente":
            otro_id = (
                relacion.destinatario_id
                if relacion.emisor_id == actor.id
                else relacion.emisor_id
            )
            otro = db.get(UsuarioDB, otro_id)
            if otro is not None:
                elemento = {
                    "id": relacion.id,
                    "nombre_usuario": otro.nombre_usuario,
                    "nombre_visible": otro.nombre_visible,
                }
                (enviadas if relacion.emisor_id == actor.id else recibidas).append(
                    elemento
                )
    amigos.sort(key=lambda usuario: usuario["nombre_usuario"])
    enviadas.sort(key=lambda invitacion: invitacion["nombre_usuario"])
    recibidas.sort(key=lambda invitacion: invitacion["nombre_usuario"])
    return {"amigos": amigos, "enviadas": enviadas, "recibidas": recibidas}


@router.delete("/amistades/{id}", status_code=status.HTTP_204_NO_CONTENT)
def eliminar_amistad(
    id: str,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> Response:
    amistad = db.get(AmistadDB, id)
    if amistad is None or amistad.estado != "aceptada":
        raise _error(status.HTTP_404_NOT_FOUND, "Amistad no encontrada.")
    if actor.id not in (amistad.emisor_id, amistad.destinatario_id):
        raise _error(status.HTTP_403_FORBIDDEN, "No puedes eliminar esta amistad.")
    db.delete(amistad)
    db.commit()
    return Response(status_code=status.HTTP_204_NO_CONTENT)


@router.post("/grupos", status_code=status.HTTP_201_CREATED)
def crear_grupo(
    datos: CrearGrupoRequest,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, str | None]:
    nombre = datos.nombre.strip()
    if not nombre:
        raise _error(status.HTTP_400_BAD_REQUEST, "El nombre del grupo es obligatorio.")
    grupo = GrupoDB(
        id=str(uuid4()),
        nombre=nombre,
        descripcion=datos.descripcion,
        moneda=datos.moneda,
        actividad=datos.actividad,
        creador_id=actor.id,
        creado_en=datetime.now(timezone.utc),
    )
    db.add(grupo)
    db.flush()
    db.add(
        MiembroGrupoDB(
            id=str(uuid4()),
            grupo_id=grupo.id,
            usuario_id=actor.id,
            rol="administrador",
            estado="aceptada",
            invitado_por_id=actor.id,
            creada_en=datetime.now(timezone.utc),
        )
    )
    db.commit()
    return {
        "id": grupo.id,
        "nombre": grupo.nombre,
        "descripcion": grupo.descripcion,
        "moneda": grupo.moneda,
        "actividad": grupo.actividad,
    }


@router.get("/grupos")
def listar_grupos(
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, list[dict[str, str | None]]]:
    filas = db.execute(
        select(MiembroGrupoDB, GrupoDB)
        .join(GrupoDB, GrupoDB.id == MiembroGrupoDB.grupo_id)
        .where(MiembroGrupoDB.usuario_id == actor.id)
    ).all()
    miembros: list[dict[str, str | None]] = []
    invitaciones: list[dict[str, str | None]] = []
    for membresia, grupo in filas:
        if membresia.estado not in ("aceptada", "pendiente"):
            continue
        elemento = {
            "id": grupo.id,
            "nombre": grupo.nombre,
            "descripcion": grupo.descripcion,
            "moneda": grupo.moneda,
            "actividad": grupo.actividad,
        }
        (miembros if membresia.estado == "aceptada" else invitaciones).append(elemento)
    miembros.sort(key=lambda grupo: grupo["nombre"] or "")
    invitaciones.sort(key=lambda grupo: grupo["nombre"] or "")
    return {"miembros": miembros, "invitaciones": invitaciones}


@router.post("/grupos/{id}/miembros", status_code=status.HTTP_201_CREATED)
def invitar_miembro(
    id: str,
    datos: InvitarMiembroRequest,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, str]:
    grupo = _grupo_miembro(db, id, actor.id)
    admin = db.scalar(
        select(MiembroGrupoDB).where(
            MiembroGrupoDB.grupo_id == id,
            MiembroGrupoDB.usuario_id == actor.id,
            MiembroGrupoDB.estado == "aceptada",
            MiembroGrupoDB.rol == "administrador",
        )
    )
    if admin is None:
        raise _error(status.HTTP_403_FORBIDDEN, "Solo el administrador puede invitar.")
    destino = _usuario_por_nombre(db, datos.usuario)
    if destino.id == actor.id:
        raise _error(status.HTTP_409_CONFLICT, "El usuario ya es miembro.")
    amistad = db.scalar(
        select(AmistadDB.id).where(
            AmistadDB.estado == "aceptada",
            or_(
                and_(
                    AmistadDB.emisor_id == actor.id,
                    AmistadDB.destinatario_id == destino.id,
                ),
                and_(
                    AmistadDB.emisor_id == destino.id,
                    AmistadDB.destinatario_id == actor.id,
                ),
            ),
        )
    )
    if amistad is None:
        raise _error(status.HTTP_403_FORBIDDEN, "Solo puedes invitar a tus amigos.")
    existente = db.scalar(
        select(MiembroGrupoDB).where(
            MiembroGrupoDB.grupo_id == id, MiembroGrupoDB.usuario_id == destino.id
        )
    )
    if existente is not None:
        if existente.estado in ("pendiente", "aceptada"):
            raise _error(
                status.HTTP_409_CONFLICT, "Ya existe una invitación o membresía."
            )
        existente.estado = "pendiente"
        existente.rol = "miembro"
        existente.invitado_por_id = actor.id
        existente.creada_en = datetime.now(timezone.utc)
    else:
        existente = MiembroGrupoDB(
            id=str(uuid4()),
            grupo_id=id,
            usuario_id=destino.id,
            rol="miembro",
            estado="pendiente",
            invitado_por_id=actor.id,
            creada_en=datetime.now(timezone.utc),
        )
        db.add(existente)
    db.commit()
    return {
        "id": grupo.id,
        "invitacion_id": existente.id,
        "usuario": destino.nombre_usuario,
    }


@router.post("/grupos/{id}/miembros/yo/respuesta")
def responder_invitacion_grupo(
    id: str,
    datos: RespuestaRequest,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, str]:
    grupo = db.get(GrupoDB, id)
    invitacion = db.scalar(
        select(MiembroGrupoDB).where(
            MiembroGrupoDB.grupo_id == id,
            MiembroGrupoDB.usuario_id == actor.id,
        )
    )
    if grupo is None or invitacion is None:
        raise _error(status.HTTP_404_NOT_FOUND, NO_ES_MIEMBRO)
    if invitacion.estado != "pendiente":
        raise _error(status.HTTP_409_CONFLICT, "La invitación ya fue respondida.")
    invitacion.estado = "aceptada" if datos.aceptar else "rechazada"
    db.commit()
    return {"id": grupo.id, "estado": invitacion.estado}


@router.get(
    "/cambios",
    response_model=RespuestaCambiosDTO,
)
def obtener_cambios(
    actor: Annotated[
        Usuario,
        Depends(obtener_usuario_actual),
    ],
    db: Annotated[
        Session,
        Depends(obtener_db),
    ],
    desde: Annotated[
        int,
        Query(ge=0),
    ] = 0,
) -> RespuestaCambiosDTO:
    eventos = db.scalars(
        select(EventoCambioDB)
        .where(
            EventoCambioDB.usuario_id == actor.id,
            EventoCambioDB.posicion > desde,
        )
        .order_by(
            EventoCambioDB.posicion.asc(),
            EventoCambioDB.id.asc(),
        )
        .limit(101)
    ).all()

    hay_mas = len(eventos) > 100
    lote = eventos[:100]

    nuevo_cursor = desde
    if lote:
        nuevo_cursor = lote[-1].posicion

    return RespuestaCambiosDTO(
        eventos=[_evento_cambio_dto(evento) for evento in lote],
        nuevo_cursor=nuevo_cursor,
        hay_mas=hay_mas,
    )


router.include_router(gastos_router)


@router.get("/grupos/{id}")
def ver_grupo(
    id: str,
    actor: Annotated[Usuario, Depends(obtener_usuario_actual)],
    db: Annotated[Session, Depends(obtener_db)],
) -> dict[str, object]:
    grupo = _grupo_miembro(db, id, actor.id)
    miembros = db.execute(
        select(UsuarioDB, MiembroGrupoDB)
        .join(MiembroGrupoDB, MiembroGrupoDB.usuario_id == UsuarioDB.id)
        .where(
            MiembroGrupoDB.grupo_id == id,
            MiembroGrupoDB.estado == "aceptada",
        )
        .order_by(UsuarioDB.nombre_usuario)
    ).all()
    gastos = db.scalars(
        select(GastoDB)
        .where(GastoDB.grupo_id == id)
        .order_by(GastoDB.fecha, GastoDB.creado_en, GastoDB.id)
    ).all()
    balances = {usuario.nombre_usuario: 0 for usuario, _ in miembros}
    gastos_dto: list[dict[str, object]] = []
    ultima_parte: list[dict[str, object]] = []
    for gasto in gastos:
        pagador = db.get(UsuarioDB, gasto.pagador_id)
        if pagador is not None:
            balances[pagador.nombre_usuario] += gasto.monto_centimos
        filas_partes = db.execute(
            select(ParteGastoDB, UsuarioDB)
            .join(UsuarioDB, UsuarioDB.id == ParteGastoDB.usuario_id)
            .where(ParteGastoDB.gasto_id == gasto.id)
            .order_by(UsuarioDB.nombre_usuario)
        ).all()
        partes_dto = []
        for parte, usuario in filas_partes:
            balances[usuario.nombre_usuario] -= parte.monto_centimos
            partes_dto.append(
                {
                    "usuario": usuario.nombre_usuario,
                    "monto": _a_monto(parte.monto_centimos),
                    "residuo": parte.recibio_residuo,
                }
            )
        pagador_nombre = pagador.nombre_usuario if pagador is not None else ""
        gastos_dto.append(
            {
                "id": gasto.id,
                "concepto": gasto.concepto,
                "monto": _a_monto(gasto.monto_centimos),
                "fecha": gasto.fecha.isoformat(),
                "pagador": pagador_nombre,
                "regla": gasto.regla,
                "partes": partes_dto,
            }
        )
        ultima_parte = partes_dto
    return {
        "id": grupo.id,
        "nombre": grupo.nombre,
        "descripcion": grupo.descripcion,
        "moneda": grupo.moneda,
        "actividad": grupo.actividad,
        "miembros": [
            {
                "nombre_usuario": usuario.nombre_usuario,
                "nombre_visible": usuario.nombre_visible,
                "rol": membresia.rol,
            }
            for usuario, membresia in miembros
        ],
        "gastos": gastos_dto,
        "balances": {
            nombre: _a_monto(monto) for nombre, monto in sorted(balances.items())
        },
        "partes": ultima_parte,
    }
