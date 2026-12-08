import base64

from cryptography.exceptions import InvalidTag
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

from cuentas_claras.infraestructura.configuracion import settings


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
            "No se pudo restaurar el correo; verifica EMAIL_ENCRYPTION_KEY."
        ) from None
    return texto.decode("utf-8")
