# Tabla de Casos: Sugerencia de Categoría (Entrega 9)

Casos de aceptación para la sugerencia automática de categoría (RF-INF-06, sección 2.4). Las pruebas automatizadas en [`app/scripts/movements.test.mjs`](../app/scripts/movements.test.mjs) ejercitan el motor que usa el formulario de movimientos en esta rama. El formulario y la auditoría de red se verifican en el [flujo de QA](../qa/entrega9/README.md).

## Orden que sigue el motor
1. Normalizar el texto (minúsculas, sin acentos ni signos, espacios simples).
2. Si hay coincidencias exactas en el historial, elegir la categoría más usada entre ellas.
3. Buscar palabras en común con el historial (3 letras o más, sin palabras vacías) y elegir la categoría con más coincidencias.
4. Buscar en el diccionario de fábrica.
5. Si nada coincide, el campo queda vacío. No se adivina "Otros gastos".

Los empates los gana la categoría usada más recientemente. Nunca se sugiere una categoría archivada y la sugerencia nunca se aplica sin confirmación.

## Ejemplo de la sección 2.4

Historial de partida: `Mercado del sábado` en **Mercado**, `Gasolina bomba Las Mercedes` en **Gasolina** y `Pizza con amigos` en **Restaurantes**.

| Nota | Sugerencia esperada | Motivo |
| --- | --- | --- |
| `MERCADO DEL SÁBADO` | Alimentación › Mercado | Coincidencia exacta tras normalizar |
| `mercado` | Alimentación › Mercado | Palabra en común |
| `gasolina` | Transporte › Gasolina | Palabra en común |
| `farmacia` | Salud | Diccionario de fábrica |
| `regalo para ana` | Campo vacío | Sin coincidencias |

## Caso 1: Normalización
1. Escribir `  MERCADO  `.
   - *Resultado*: se normaliza a `mercado` y sugiere **Alimentación › Mercado**.
2. Escribir `Médico!!`.
   - *Resultado*: se normaliza a `medico` y sugiere **Salud**.
3. Escribir `farmacia   del   centro`.
   - *Resultado*: se normaliza a `farmacia del centro` y sugiere **Salud**.
4. Escribir un texto vacío, solo espacios o `123 !!!`.
   - *Resultado*: sin sugerencia.

## Caso 2: Coincidencia exacta con el historial
Historial: `mercado del sabado` en **Alimentación › Mercado**.
1. Escribir `Mercado del sábado`.
   - *Resultado*: **Alimentación › Mercado** (Motivo: "coincidencia exacta").
2. Historial: `pizza` guardada en **Entretenimiento** (el usuario la corrigió). Escribir `pizza`.
   - *Resultado*: **Entretenimiento**, no Restaurantes. Gana el historial sobre el diccionario.
3. Historial: `mercado` en **Mercado** (01/11) y en **Restaurantes** (20/11). Escribir `mercado`.
   - *Resultado*: **Restaurantes**, por ser la más reciente entre dos categorías con la misma frecuencia.
4. Los mismos movimientos del punto 3, guardados en orden contrario.
   - *Validación*: el resultado es el mismo.
5. Historial: `compra del día` en **Mercado** (01/11 y 02/11) y en **Restaurantes** (20/11).
   - *Resultado*: **Mercado**, por tener dos coincidencias exactas frente a una.

## Caso 3: Palabras en común
Historial: `compra de cafe en panaderia` en **Alimentación › Mercado**.
1. Escribir `cafe con leche`.
   - *Resultado*: **Alimentación › Mercado** (Motivo: "palabra en común").
2. Escribir `Café`.
   - *Resultado*: lo mismo. La tilde no estorba.
3. Historial: `regalo para ana`. Escribir `pan para mama`.
   - *Resultado*: sin sugerencia, porque `para` es palabra vacía.
4. Historial: `tv nueva` en **Entretenimiento**. Escribir `tv usada`.
   - *Resultado*: sin sugerencia, porque `tv` tiene menos de 3 letras.
5. Historial: `cafe negro` en **Mercado** (01/11) y `cafe frio` en **Restaurantes** (20/11). Escribir `cafe fuerte`.
   - *Resultado*: **Restaurantes** (empate, gana la más reciente).

## Caso 4: Diccionario de fábrica
Sin historial. Escribir cada palabra:
1. `farmacia` o `médico` -> **Salud**.
2. `gasolina` -> **Transporte › Gasolina**.
3. `taxi al aeropuerto` o `uber` -> **Transporte › Taxi**.
4. `mercado` o `supermercado` -> **Alimentación › Mercado**.
5. `pizza` o `restaurante` -> **Alimentación › Restaurantes**.
6. `cine` o `netflix` -> **Entretenimiento**.
7. `luz` o `internet` -> **Servicios**.
8. `pizzeria` -> sin sugerencia (se compara por palabra completa).
   - *Validación*: cuando hay sugerencia, el motivo indica que viene del diccionario.

## Caso 5: Sin coincidencia
1. Escribir `regalo para ana` sin coincidencias en el historial ni en el diccionario.
   - *Resultado*: sin sugerencia (campo vacío). No se sugiere "Otros gastos".

## Caso 6: Categorías archivadas
1. Archivar **Mercado** y escribir `mercado del sábado`.
   - *Resultado*: no se sugiere Mercado.
2. Archivar **Restaurantes** y escribir `pizza`.
   - *Resultado*: no se sugiere Restaurantes.
3. Empate entre una categoría archivada (la más reciente) y una activa.
   - *Resultado*: se sugiere la activa.
4. Desarchivar **Mercado** y escribir `mercado del sábado`.
   - *Validación*: vuelve a sugerirse.

## Caso 7: Determinismo
1. Escribir el mismo texto 100 veces con el mismo libro.
   - *Validación*: siempre sale la misma categoría y el mismo motivo.
2. Cargar los mismos movimientos en otro orden.
   - *Validación*: el resultado no cambia.

## Caso 8: Privacidad y confirmación
1. Activar Modo Avión y escribir una nota.
   - *Resultado*: la sugerencia aparece igual (RNF-03).
2. Escribir una nota con la red vigilada.
   - *Validación*: no sale ninguna petición con el texto (RNF-02, INV-16).
3. Dejar la sugerencia sin aceptar.
   - *Validación*: la categoría del gasto no cambia.
4. Cuando hay sugerencia, el motivo nunca va vacío.

## Caso 9: Rendimiento
Con 50.000 movimientos en el historial:
1. Escribir un texto con coincidencia exacta.
   - *Resultado*: responde en menos de 200 ms.
2. Escribir un texto sin ninguna coincidencia (recorre todo el historial y el diccionario).
   - *Resultado*: menos de 200 ms.
3. Escribir un texto largo (20 palabras).
   - *Resultado*: menos de 200 ms.

Las mediciones usan el historial ya cargado en memoria y comprueban la categoría devuelta además del tiempo. La latencia percibida incluye también la carga de datos y la espera del formulario.

Medición del motor TypeScript el 03/12/2026, con Windows y Node.js 22.23.4, sobre `e83ebaf` con estas pruebas:

| Escenario | Tiempo | Umbral < 200 ms |
| --- | ---: | --- |
| Coincidencia exacta | 114,69 ms | Cumple |
| Sin coincidencias | 205,14 ms | Superado |
| Nota de 20 palabras | 1.633,54 ms | Superado |

## Ejecución en PowerShell

Desde `app`, con las dependencias instaladas:

```powershell
npm.cmd run test:movements
```

Los casos de frecuencia en coincidencias exactas y de subcategoría por diccionario se ejecutan como `TODO` por las discrepancias del motor actual. Para exigir estos resultados al validar la integración del motor:

```powershell
$env:CUENTAS_CLARAS_E9_ESTRICTO = '1'
node --test --test-name-pattern 'Entrega 9:' scripts/movements.test.mjs
Remove-Item Env:CUENTAS_CLARAS_E9_ESTRICTO
```

Para ejecutar solo las tres mediciones con 50.000 movimientos:

```powershell
$env:CUENTAS_CLARAS_E9_RENDIMIENTO = '1'
node --test --test-name-pattern 'Rendimiento E9:' scripts/movements.test.mjs
Remove-Item Env:CUENTAS_CLARAS_E9_RENDIMIENTO
```

