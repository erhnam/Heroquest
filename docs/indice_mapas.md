# Índice de planos y textos de misión

Registro de trabajo de la Fase 0 del rehacer de mapas de expansiones. La regla
es no emparejar plano y descripción por el orden o la cercanía de páginas del
PDF: hay PDF a dos páginas de libro por página (recortes `a` = mitad superior,
`b` = mitad inferior), páginas giradas y planos colocados junto a texto de otra
misión. El emparejamiento se hace por contenido.

Herramienta de extracción:

```bash
python3 tools/split_pdf_pages.py "pdf/.../Libro de Misiones.pdf" /tmp/libro --sheets
```

- Página PDF apaisada (A4 horizontal): se guarda como `pNN.png` (una página de
  libro por página PDF).
- Página PDF vertical con dos páginas de libro apiladas: se separa en `pNNa.png`
  (arriba, página par del libro) y `pNNb.png` (abajo, página impar).

Para contrastar la geometría de un plano ya separado contra un `.txt`:

```bash
python3 tools/map_plan_extract.py /tmp/libro/p15a.png --compare maps/congelado/mision01.txt
```

`tools/map_plan_extract.py` calibra la rejilla 26x19 del plano por proyección
de líneas y compara suelo/roca. Sirve para detectar reconstrucciones antiguas
incorrectas antes de rehacerlas. Primeros avisos: `maps/trowl/mision01.txt`
tiene 23 casillas de suelo/roca distintas del plano real (`p09a`), y
`maps/congelado/mision01.txt` tiene 180 respecto a `p15a` (geometría antigua muy
alejada del plano).

## 05.1 El Retorno del Señor de los Brujos (`trowl`)

PDF: `pdf/05.1. El Retorno del Señor de los Brujos (Expansión)/05.1.1 - El Retorno del Señor de los Brujos - Libro de Misiones.pdf`
(16 páginas PDF verticales = 32 recortes de libro).

| Misión | Plano | Texto / notas | Evidencia |
|---|---|---|---|
| M1 La Puerta Fatídica | PDF p.9a | PDF p.9b (Página 9) | Plano y notas A/C/D en la misma página PDF; forma del plano coincide con `maps/trowl/mision01.txt` en las celdas de suelo/muro. |
| M2 Los Salones Gélidos | PDF p.11a | PDF p.11b (Página 11) | Misma página PDF; sala circular de la ficha `Rotating_room` visible en el plano; notas A–D coinciden. |
| M3 Los Pasajes del Silencio | PDF p.13a | PDF p.13b (Página 13) | Misma página PDF; notas A–F del plano y del texto. |
| M4 Los Salones de la Visión | PDF p.15a | PDF p.15b (Página 15) | Misma página PDF; cuatro salas A, laboratorio B y notas C/D. |
| M5 La Puerta de Bellthor | PDF p.16a | PDF p.16b (Página 17) | Misma página PDF; plano con sala B de Bellthor y notas A–C. |
| M6 Los Panteones | PDF p.14a | PDF p.14b (Página 19) | Misma página PDF; notas A–E y celda/salón del trono. |
| M7 La Legión Olvidada | PDF p.12a | PDF p.12b (Página 21) | Misma página PDF; bloques de hielo y notas A–C. |
| M8 Las Cuevas Prohibidas | PDF p.10a | PDF p.10b (Página 23) | Misma página PDF; celdas X de refuerzos y notas A–D. |
| M9 La Última Puerta | PDF p.8a | PDF p.8b (Página 25) | Misma página PDF; notas A–E, Guardia del Mal y Kessandria. |
| M10 La Corte del Señor de los Brujos | PDF p.7a | PDF p.6b (Página 27) | **No están juntos:** el mapa está en la mitad superior de p.7 y el texto en la inferior de p.6. Se emparejan por las letras A de las cuatro esquinas (Orcos-Estatua), B (Cofre) y la cámara central. |

Notas:

- El antiguo `maps/trowl/mision10.txt` se reconstruyó desde las notas porque
  se creía que faltaba el plano. El plano real sí está en `p07a`; debe
  rehacerse desde él.
- Las páginas de reglas, fichas, galería de artefactos, conclusión y mensajes
  de Mentor van en otras mitades (`p03a` plantilla vacía, `p04a`, `p05b`,
  `p06a`, `p07b`, etc.) y no son planos de misión.
- `p01` y `p02`: cubiertas/contrapartida y tienda; no son mapas.

## 03.1 La Profecía de Telor (`ttp`)

PDF: `pdf/03.1. La Profecía de Telor (Expansión)/03.1.1 - La Profecía de Telor - Libro de Misiones.pdf`
(36 páginas apaisadas; una página de libro por página PDF).

| Misión | Plano | Texto / notas | Evidencia |
|---|---|---|---|
| M1 Retorno al Laberinto de Melar | PDF p.6 | PDF p.7 (Página 7) | Plano inmediatamente anterior; notas A–E. |
| M2 Huida del Laberinto de Melar | PDF p.8 | PDF p.9 (Página 9) | Plano anterior; notas A–F. |
| M3 La Gran Escalera | PDF p.10 (12 paneles de nivel) | PDF p.11 (Página 11) | La misión se presenta como 12 planos pequeños de la misma sala, no un plano único. |
| M4 La Torre de Turekk Tor | PDF p.12 | PDF p.13 (Página 13) | Plano anterior; notas A–F. |
| M5 Las Cámaras de Melar | PDF p.14 | PDF p.15 (Página 15) | Plano anterior; notas A–F. |
| M6 Las Ruinas del Templo de Gilgarreth | PDF p.16 | PDF p.17 (Página 17) | Plano anterior; notas A–F. |
| M7 Los Archivos de Arborenis | PDF p.20 | PDF p.21 (Página 21) | Plano anterior; notas A–E. |
| M8 La Tumba de Telor | PDF p.22 | PDF p.23 (Página 23) | Plano anterior; notas A–G. |
| M9 Salones de los Grandes Magos | PDF p.24 | PDF p.25 (Página 25) | Plano anterior; rótulo «GALERÍA» en el plano y notas A–E. |
| M10 La Arena de Misildia | PDF p.26 | PDF p.27 (Página 27) | Rótulo «La Arena de Misildia» en el plano; notas A–F. |
| M11 Melar Desatado | PDF p.28 | PDF p.29 (Página 29) | Plano anterior; notas A–E. |
| M12 El Resurgir de Fellmarak | PDF p.30 | PDF p.31 (Página 31) | Plano anterior; notas A–E. |
| M13 La Llama de Zargon | PDF p.32 | PDF p.33 (Página 33) | Plano anterior; notas A–E. |

Páginas que no son plano de misión: p.18–19 (trasfondo/reglas), p.34
(Conclusión), p.35 (Referencias de Artefactos), p.36 (contraportada).

## 07.2 El Horror Congelado (`congelado`)

PDF del libro: 20 páginas PDF verticales = 40 recortes (`pNNa` arriba /
`pNNb` abajo). El libro mezcla planos y notas en mitades distintas; emparejado
por rótulos del plano y notas de misión:

| Misión | Plano | Texto / notas | Evidencia |
|---|---|---|---|
| M1 El Paso de Xanon | PDF p.15a | PDF p.15b (Página 15) | Rótulos A–E del plano y notas A–E del texto. |
| M2 La Prueba de Hielo | PDF p.17a | PDF p.17b (Página 17) | Rótulos A–D y túnel de hielo; notas A–E. |
| M3 El Rescate | PDF p.19a | PDF p.19b (Página 19) | Rótulos A–E y notas de Gothar. |
| M4 La Puerta Glacial | PDF p.20a | PDF p.20b (Página 21) | Rótulos A–E; cornisa de hielo y Gremlin enjaulado. |
| M5 Las Letales Profundidades | PDF p.18a | PDF p.18b (Página 23) | Rótulos A–F y notas de vilor/túneles. |
| M6 El Camino Congelado | PDF p.16a | PDF p.16b (Página 25) | Rótulos A–G y notas de gas/cornisa. |
| M7 Los Salones de Kelvinos | PDF p.14a | PDF p.14b (Página 27) | Rótulos A–D y notas de Kelvinos/Niebla Viviente. |
| M8 La Búsqueda del Cetro | PDF p.13a | PDF p.12b (Página 29) | El plano lleva A–G (túneles, estantería, cofre, cornisa, cetro); el texto está en `p12b`, no en `p13b`. |
| M9 El Corazón de Hielo (doble 9–10, notas A–F) | PDF p.11a | PDF p.10b (Página 31) | Plano con notas A–F. |
| M10 El Horror Congelado (notas G–M) | PDF p.9a | PDF p.10b (Página 31) y notas G–M | Plano con notas G–M; la misión doble comparte/introduce el texto en `p10b`. |

Otras mitades: `p12a` es «Un Mensaje de Mentor» (Página 12), no un plano.

## 04.1 El Tormento de la Reina de los Espíritus (`tsqt`)

PDF de 36 páginas apaisadas; una página de libro por PDF. Patrón regular
confirmado en páginas iniciales: para `N = 1..14`, el plano es la página
`2*N + 4` y el texto/notas la página `2*N + 5`.

| Misión | Plano | Texto / notas |
|---|---|---|
| M1 Ruinas de la Fortaleza del Wyvern: Planta Baja | p.6 | p.7 |
| M2 El Cuartel de los Bandidos | p.8 | p.9 |
| M3 La Tumba de Nelath | p.10 | p.11 |
| M4 Las Madrigueras de los Goblins | p.12 | p.13 |
| M5 El Héroe Infiltrado | p.14 | p.15 |
| M6 Huida Peligrosa | p.16 | p.17 |
| M7 El Templo Ahogado | p.18 | p.19 |
| M8 Las Catacumbas Inundadas | p.20 | p.21 |
| M9 El Exilio del Sabio | p.22 | p.23 |
| M10 La Torre de la Tierra | p.24 | p.25 |
| M11 La Torre del Agua | p.26 | p.27 |
| M12 La Torre del Aire | p.28 | p.29 |
| M13 La Torre de Fuego | p.30 | p.31 |
| M14 La Aguja de los Espíritus | p.32 | p.33 |

Páginas finales: p.34–36 (conclusión/créditos/contraportada), no son planos.

## 11.1 La Cripta de la Oscuridad Perpetua (`cripta`)

PDF de 28 páginas apaisadas; una página de libro por PDF. Para `N = 1..10`,
plano en `2*N + 4` y texto/notas en `2*N + 5` (texto confirmado también por
capa de texto del PDF):

| Misión | Plano | Texto / notas |
|---|---|---|
| M1 La Taberna «La Rata y la Vela» | p.6 | p.7 |
| M2 La Fuga | p.8 | p.9 |
| M3 El Pantano de las Penas | p.10 | p.11 |
| M4 La Mina Perdida de Tyjit Shaleaxe | p.12 | p.13 |
| M5 La Ciudad Hundida de Buubhealxea | p.14 | p.15 |
| M6 La Tumba del Odio | p.16 | p.17 |
| M7 Salas de la Perdición | p.18 | p.19 |
| M8 La Forja del Rey de la Montaña | p.20 | p.21 |
| M9 El Trono del Caballero de la Muerte | p.22 | p.23 |
| M10 La Cripta de la Oscuridad Perpetua | p.24 | p.25 |

`p26`–`p28`: material final/contraportada, no son planos.

## Pendiente de completar en próximos bloques

Libros ya localizados y con estructura conocida, pendientes de cerrar tabla
misión ↔ plano ↔ texto con el mismo cotejo:

- `espejo` (20 páginas PDF verticales = 40 mitades), `luna` (20 = 40),
  `toh` (23 = 46): hay que separar mitades y emparejar planos/notas por
  contenido (los planos tienen letras y notas propias).
- `delthrak` (52 páginas apaisadas): pendiente de clasificar planos, textos y
  páginas de reglas.
- Misiones online (`caida`, `norte`, `rogar`, `reinabruja`, `xorxel`, `nc`):
  ficheros pequeños, pendiente de índice propio.
