from decimal import Decimal, InvalidOperation


class ErrorGastoCompartido(ValueError):
    pass


def monto_positivo_a_centimos(valor: str, campo: str) -> int:
    try:
        numero = Decimal(valor)
    except InvalidOperation:
        raise ErrorGastoCompartido(f"{campo} no es un decimal válido.") from None

    exponente = numero.as_tuple().exponent
    if (
        not numero.is_finite()
        or numero <= 0
        or not isinstance(exponente, int)
        or exponente < -2
    ):
        raise ErrorGastoCompartido(
            f"{campo} debe ser positivo y tener como máximo dos decimales."
        )
    return int(numero * 100)


def _valores_en_decimal(
    valores: dict[str, str], participantes: set[str]
) -> dict[str, Decimal]:
    if set(valores) != participantes:
        raise ErrorGastoCompartido(
            "Los valores deben corresponder exactamente a los participantes."
        )

    resultado: dict[str, Decimal] = {}
    for usuario, valor in valores.items():
        try:
            numero = Decimal(valor)
        except InvalidOperation:
            raise ErrorGastoCompartido(
                f"El valor de {usuario} no es un decimal válido."
            ) from None
        exponente = numero.as_tuple().exponent
        if (
            not numero.is_finite()
            or numero < 0
            or not isinstance(exponente, int)
            or exponente < -2
        ):
            raise ErrorGastoCompartido(
                f"El valor de {usuario} debe ser no negativo y tener "
                "como máximo dos decimales."
            )
        resultado[usuario] = numero
    return resultado


def dividir_gasto(
    monto_centimos: int,
    regla: str,
    valores: dict[str, str],
    participantes: list[str],
) -> dict[str, tuple[int, bool]]:
    nombres = sorted(participantes)
    if not nombres:
        raise ErrorGastoCompartido("Debe haber al menos un participante.")
    if len(set(nombres)) != len(nombres):
        raise ErrorGastoCompartido("Hay participantes duplicados.")

    if regla == "iguales":
        if valores:
            raise ErrorGastoCompartido(
                "La división en partes iguales no recibe valores adicionales."
            )
        valores_decimales: dict[str, Decimal] = {}
        base, residuo = divmod(monto_centimos, len(nombres))
        partes = {nombre: base for nombre in nombres}
    elif regla == "porcentajes":
        valores_decimales = _valores_en_decimal(valores, set(nombres))
        suma = sum(valores_decimales.values(), Decimal(0))
        diferencia_porcentual = Decimal(100) - suma
        if suma != Decimal(100):
            verbo = "faltan" if diferencia_porcentual > 0 else "sobran"
            raise ErrorGastoCompartido(
                f"Los porcentajes suman {suma}; {verbo} "
                f"{abs(diferencia_porcentual)}."
            )
        partes = {
            nombre: int(
                (Decimal(monto_centimos) * valores_decimales[nombre]) / Decimal(100)
            )
            for nombre in nombres
        }
        residuo = monto_centimos - sum(partes.values())
    elif regla == "fijos":
        valores_decimales = _valores_en_decimal(valores, set(nombres))
        montos = {nombre: int(valores_decimales[nombre] * 100) for nombre in nombres}
        suma_centimos = sum(montos.values())
        diferencia_centimos = monto_centimos - suma_centimos
        if diferencia_centimos != 0:
            verbo = "faltan" if diferencia_centimos > 0 else "sobran"
            absoluto = abs(diferencia_centimos)
            diferencia = f"{absoluto // 100}.{absoluto % 100:02d}"
            total = f"{suma_centimos // 100}.{suma_centimos % 100:02d}"
            raise ErrorGastoCompartido(
                f"Los montos suman {total}; {verbo} {diferencia}."
            )
        partes = montos
        residuo = 0
    else:
        raise ErrorGastoCompartido("La regla de división no es válida.")

    resultado = {nombre: (parte, False) for nombre, parte in partes.items()}
    for nombre in nombres[:residuo]:
        monto_parte, _ = resultado[nombre]
        resultado[nombre] = (monto_parte + 1, True)
    return resultado
