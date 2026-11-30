# Diccionario de Fábrica de Categorías

Este documento define las palabras clave base que el motor de sugerencias local utiliza 
cuando no hay coincidencias en el historial del usuario (RF-INF-06).

## Reglas de Normalización
Antes de buscar en el diccionario, el texto se normaliza de este modo:
1. Minúsculas.
2. Sin acentos ni signos de puntuación.
3. Espacios simples.

## Tabla de Palabras Clave

| Palabra Clave | Categoría Sugerida | Subcategoría Sugerida |
|---------------|--------------------|-----------------------|
| farmacia      | Salud              | (Raíz)                |
| médico        | Salud              | (Raíz)                |
| gasolina      | Transporte         | Gasolina              |
| taxi          | Transporte         | Taxi                  |
| uber          | Transporte         | Taxi                  |
| mercado       | Alimentación       | Mercado               |
| supermercado  | Alimentación       | Mercado               |
| pizza         | Alimentación       | Restaurantes          |
| restaurante   | Alimentación       | Restaurantes          |
| cine          | Entretenimiento    | (Raíz)                |
| netflix       | Entretenimiento    | (Raíz)                |
| luz           | Servicios          | (Raíz)                |
| internet      | Servicios          | (Raíz)                |
