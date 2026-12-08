import base64
import hashlib
import hmac
import os

from cryptography.exceptions import InvalidTag
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

from cuentas_claras.dominio.validacion_usuario import normalizar_correo
from cuentas_claras.infraestructura.configuracion import settings


def hash_correo(correo: str) -> str:
    normalizado = normalizar_correo(correo)
    secreto = settings.EMAIL_HMAC_SECRET.get_secret_value().encode("utf-8")
    digest = hmac.new(secreto, normalizado.encode("utf-8"), hashlib.sha256).hexdigest()
    return f"h1:{digest}"


def cifrar_correo(correo: str, usuario_id: str) -> str:
    clave = bytes.fromhex(settings.EMAIL_ENCRYPTION_KEY.get_secret_value())
    nonce = os.urandom(12)
    cifrado = AESGCM(clave).encrypt(
        nonce,
        normalizar_correo(correo).encode("utf-8"),
        usuario_id.encode("utf-8"),
    )
    contenido = base64.urlsafe_b64encode(nonce + cifrado).decode("ascii").rstrip("=")
    return f"v1:{contenido}"


def descifrar_correo(correo_cifrado: str, usuario_id: str) -> str:
    version, separador, contenido = correo_cifrado.partition(":")
    if not separador or version != "v1":
        raise RuntimeError(
            "El correo almacenado tiene una versión de cifrado inválida."
        )

    try:
        relleno = "=" * (-len(contenido) % 4)
        datos = base64.b64decode(
            contenido + relleno,
            altchars=b"-_",
            validate=True,
        )
        nonce, cifrado = datos[:12], datos[12:]
        if len(nonce) != 12 or not cifrado:
            raise ValueError
        clave = bytes.fromhex(settings.EMAIL_ENCRYPTION_KEY.get_secret_value())
        texto = AESGCM(clave).decrypt(
            nonce,
            cifrado,
            usuario_id.encode("utf-8"),
        )
    except (InvalidTag, ValueError):
        raise RuntimeError(
            "No se pudo descifrar el correo; verifica EMAIL_ENCRYPTION_KEY."
        ) from None
    return texto.decode("utf-8")
