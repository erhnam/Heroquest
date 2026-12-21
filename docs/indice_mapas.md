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

- `maps/trowl/mision10.txt` se reconstruyó el 2026-12-18 desde el plano
  `p07a` (texto `p06b`): 0 discrepancias de roca/muro frente al plano (las 10
  `X` son las 4 estatuas-orco de las esquinas y 6 casillas de escombro del
  plano). Incluye las 11 puertas, 6 trampas de lanza y 7 de foso del plano,
  mobiliario, los 12 esqueletos, 4 zombis, 5 momias, 4 Guerreros del Terror
  (2 Guardia del Mal en el Salón del Trono), el Señor de los Brujos en la
  casilla C (sala 12) y el Cofre de la sala 16 (sala G) con las dos Pociones
  Curativas. Se añadió la sección `[TRAPS]` y la opción `tamano=ANCHOxALTO`
  para conservar la sala de trampas en umbrales y el tamaño real de muebles.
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
| M1 El Paso de Xanon | PDF p.15a | PDF p.15b (Página 15) | Rótulos A–D del plano y notas A–D del texto; reconstruida desde el plano el 2026-12-18 (muros, 17 salas, 24 puertas —2 secretas—, trampas y mobiliario). |
| M2 La Prueba de Hielo | PDF p.17a | PDF p.17b (Página 17) | Rótulos A–D y túnel de hielo; notas A–E. |
| M3 El Rescate | PDF p.18a | PDF p.19b (Página 19) | Rótulos A–E y notas de Gothar (p.18a; p.19a es en realidad el plano de M5). |
| M4 La Puerta Glacial | PDF p.20a | PDF p.20b (Página 21) | Rótulos A–E; cornisa de hielo y Gremlin enjaulado. |
| M5 Las Letales Profundidades | PDF p.19a | PDF p.18b (Página 23) | Rótulos A–F y notas de Vilor/túneles (corregido: el plano es p.19a). |
| M6 El Camino Congelado | PDF p.16a | PDF p.16b (Página 25) | Rótulos A–G y notas de gas/cornisa. |
| M7 Los Salones de Kelvinos | PDF p.14a | PDF p.14b (Página 27) | Rótulos A–D y notas de Kelvinos/Niebla Viviente. |
| M8 La Búsqueda del Cetro | PDF p.13a | PDF p.12b (Página 29) | El plano lleva A–G (túneles, estantería, cofre, cornisa, cetro); el texto está en `p12b`, no en `p13b`. |
| M9 El Corazón de Hielo (doble 9–10, notas A–F) | PDF p.11a | PDF p.10b (Página 31) | Plano con notas A–F. |
| M10 El Horror Congelado (notas G–M) | PDF p.9a | PDF p.10b (Página 31) y notas G–M | Plano con notas G–M; la misión doble comparte/introduce el texto en `p10b`. |

Otras mitades: `p12a` es «Un Mensaje de Mentor» (Página 12), no un plano.

- `maps/congelado/mision01.txt` se reconstruyó el 2026-12-18 desde `p15a`
  (notas `p15b`): muros y salas detectados de las líneas del plano (17 salas;
  las salas G+H del tablero común unidas como sala 17 para que el Estante de
  Armas y la nota D queden juntos), 22 puertas normales + 2 secretas, 1 foso,
  6 hachas oscilantes, 3 estalactitas, 3 trampas de Monstruo Errante, 2
  Ballesteros, 2 Yetis, 4 osos, 5 gárgolas, 6 Gremlins de Hielo, 2 zombis,
  3 momias, 6 esqueletos, 8 orcos, 9 goblins, 4 abominaciones, 6 Guerreros
  del Terror, mobiliario y zonas de hielo coloreadas. Entrada por puerta oeste
  (fila 9) y salida por puerta de madera este (26,19); sin escalera.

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

## 08.1 La Maga del Espejo (`espejo`)

PDF de 20 páginas verticales = 40 mitades (`a` arriba / `b` abajo). Mismo
patrón de maquetación que `congelado`: planos en mitades `a` y textos en `b`,
con algunas misiones desplazadas.

| Misión | Plano | Texto / notas | Evidencia |
|---|---|---|---|
| M1 El Regreso de la Espada Soberana | PDF p.15a | PDF p.15b (Página 15) | Misma página; notas A–D y Puerta de Hierro. |
| M2 En Tierra Sagrada | PDF p.17a | PDF p.17b (Página 17) | Misma página; notas A–F. |
| M3 El Laberinto de Terrellia | PDF p.19a | PDF p.19b (Página 19) | Misma página; notas A–F. |
| M4 El Prospector Élfico | PDF p.20a | PDF p.20b (Página 21) | Misma página; notas A–D y Rastrillo. |
| M5 El Laboratorio del Alquimista | PDF p.18a | PDF p.18b (Página 23) | Misma página; notas A–D y laboratorio. |
| M6 Los Huéspedes de Tormuk | PDF p.16a | PDF p.16b (Página 25) | Misma página; notas A–C y Arqueros. |
| M7 El Pantano de Gliness | PDF p.14a | PDF p.14b (Página 27) | Misma página; notas A–F y Esfera Celestial. |
| M8 Se avecina la Tormenta | PDF p.13a | PDF p.12b (Página 29) | Mapa en `p13a` (A–G, arenas movedizas y Gárgola); texto en `p12b`. |
| M9 La Guarida de Sinestra (1) | PDF p.11a | PDF p.10b (Página 31) | Misión doble 9–10; notas A–F en el mapa de M9. |
| M10 La Guarida de Sinestra (2) | PDF p.9a | PDF p.10b (Página 31) | Notas G–K en `p09a`; el texto de la doble misión está en `p10b`. |

Otras mitades: `p12a` es «Un Mensaje de Mentor» (Página 12), no mapa.

## 09.2 La Luna del Terror (`luna`)

PDF de 20 páginas verticales = 40 mitades. Mismo patrón: planos en `a` y
textos en `b`, con las últimas misiones desplazadas.

| Misión | Plano | Texto / notas | Evidencia |
|---|---|---|---|
| M1 Los Antiguos Canales Subterráneos | PDF p.15a | PDF p.15b (Página 15) | Misma página; notas A–H y salida oeste. |
| M2 La Guardia de los Contrabandistas | PDF p.17a | PDF p.17b (Página 17) | Misma página; notas A–H. |
| M3 Terror bajo la Lluvia | PDF p.19a | PDF p.19b (Página 19) | Misma página; notas A–H y puertas X. |
| M4 Ten amigos hasta en la Cárcel | PDF p.20a | PDF p.20b (Página 21) | Misma página; notas A–G. |
| M5 Caos en las Calles | PDF p.18a | PDF p.18b (Página 23) | Misma página; notas A–I. |
| M6 Los Túneles de la Cuadrilla Secreta | PDF p.16a | PDF p.16b (Página 25) | Misma página; notas A–G. |
| M7 El Templo Élfico de la Luna | PDF p.14a | PDF p.14b (Página 27) | Misma página; notas A–I. |
| M8 Voces del Otro Lado | PDF p.13a | PDF p.12b (Página 29) | Mapa en `p13a`; texto en `p12b`. |
| M9 El Palacio Real os espera | PDF p.11a | PDF p.10b (Página 31) | Mapa en `p11a`; texto en `p10b`. |
| M10 Bajo La Luna del Terror | PDF p.9a | PDF p.8b (Página 33) | Mapa en `p09a`; texto en `p08b`. |

`p12a` es «Un Mensaje de Mentor», no mapa.

## 06.1 La Horda del Ogro (`toh`)

PDF de 23 páginas verticales = 46 mitades. Las 10 misiones siguen el patrón
plano en `a` / texto en `b` desde p.11.

| Misión | Plano | Texto / notas | Evidencia |
|---|---|---|---|
| M1 El Guantelete | PDF p.11a (3 oleadas) | PDF p.11b (Página 10) | Tres diagramas de oleada, no un plano único; texto en `p11b`. |
| M2 Probados Dignos | PDF p.12a | PDF p.12b (Página 11) | Misma página; notas y equipo de la arena. |
| M3 Gloria y Oro | PDF p.13a | PDF p.13b (Página 12) | Misma página; notas y fases de Gruzbella. |
| M4 Infiltración en la Fortaleza de los Ogros | PDF p.14a | PDF p.14b (Página 13) | Misma página; notas A–D y paso secreto. |
| M5 Más Allá de la Puerta | PDF p.15a | PDF p.15b (Página 14) | Misma página; notas A–E. |
| M6 Guardia de la Horda de los Ogros | PDF p.16a | PDF p.16b (Página 15) | Misma página; notas A–E. |
| M7 Pasillos Tumultuosos | PDF p.17a | PDF p.17b (Página 16) | Misma página; notas A–D. |
| M8 El Foso del Terror | PDF p.18a | PDF p.18b (Página 17) | Misma página; notas A–E. |
| M9 La Fortaleza del Señor de los Ogros | PDF p.19a | PDF p.19b (Página 18) | Misma página; notas A–D. |
| M10 Huida a la Superficie | PDF p.20a | PDF p.20b (Página 19) | Misma página; notas A–C. |

`p21a` es la plantilla de tablero, `p21b`–`p23b` reglas/conclusión.

## 10.1 Las Junglas de Delthrak (`delthrak`)

`Libreto_de_Misiones_Las_Junglas_de_Delthrak_HQ21_Español_Heval.pdf`: 52
páginas apaisadas; una página de libro por PDF. Para `N = 1..16`, el plano es
la página `2*N + 10` y el texto/notas la página `2*N + 11` (páginas impresas
pares/impares 12–43), salvo que las páginas de texto son las pares/impares
indicadas en `docs/fuentes/nuevos-heroes-delthrak.md` (pág. 13, 15, …, 43).
Las misiones ramificadas comparten numeración de páginas:

| Misión | Plano | Texto / notas |
|---|---|---|
| M1 Bienvenidos a la jungla | p.12 | p.13 |
| M2 Puesto de Vigilancia de Durlan | p.14 | p.15 |
| M3 Caemos | p.16 | p.17 |
| M4 Los Túmulos de la Maldición | p.18 | p.19 |
| M5 ¡Rescatad a Alegraíz! | p.20 | p.21 |
| M6 Las Cámaras de Kadum-Thrak | p.22 | p.23 |
| M7 Una Morada en Peligro | p.24 | p.25 |
| M8 El Templo en Ruinas | p.26 | p.27 |
| M9 La Necrópolis | p.28 | p.29 |
| M10 La Bruja Fatídica | p.30 | p.31 |
| M11 La Caverna de los Cráneos Brillantes | p.32 | p.33 |
| M12 El Desgarro de la Maldición | p.34 | p.35 |
| M13 El Camposanto | p.36 | p.37 |
| M14 El Vástago Putrefacto | p.38 | p.39 |
| M15 El Puente | p.40 | p.41 |
| M16 La Coronación | p.42 | p.43 |

`p1`–`p11` son portada, índice y reglas; `p44`–`p52` conclusiones/tablas.

## Misiones online

En estos PDF el plano y el texto de misión comparten la misma página; las
páginas extra son reglas/notas/trasfondo (verificado visualmente):

| Campaña | PDF | Plano y texto | Páginas extra |
|---|---|---|---|
| `nc` Nuevos Comienzos | `01.1.2 - Nuevos Comienzos - Libro de Misiones.pdf` | p.1 (plano arriba, Misión Online 0 abajo) | p.2: notas/trasfondo y reglas |
| `rogar` La Cámara de Rógar | `01.2.1 - La Cámara de Rógar - Libro de Misiones.pdf` | p.1 (plano arriba, Misión de Entrenamiento abajo) | — |
| `xorxel` Los Túneles Abandonados de Xor-Xel | `02.1.1 - Los Túneles Abandonados de Xor-Xel - Libro de Misiones.pdf` | p.1 (plano arriba, Misión Online 01 abajo) | — |
| `norte` En las Tierras del Norte | `07.1.1 - En las Tierras del Norte - Libro de Misiones.pdf` | p.1 (plano arriba, Misión Online 2 abajo) | p.2: reglas de aliados/objetivos |
| `caida` La Caída del Caballero | `09.1.1 - La Caída del Caballero - Libro de Misiones.pdf` | p.1 (plano arriba, Misión Online 003 abajo) | p.2: notas y trasfondo |
| `reinabruja` El Regreso de la Reina Bruja | `Misión Online 05. El Regreso de la Reina Bruja.pdf` | p.1 (plano arriba, Misión Online 005 abajo) | p.2: notas, opciones de camino y conclusión |

## Pendiente de completar en próximos bloques

- Cartas: `docs/indice_cartas.md` está en inventario de PDF/páginas y solo
  `trowl` tiene primer inventario visual; falta el cotejo carta a carta (nombre,
  texto, restricciones, usos y estado en motor) del resto de expansiones.
- Fase 2: reconstruir mapas por expansión desde el plano real y sus notas
  emparejadas. Siguiente paso técnico: detectar muros de borde y puertas entre
  salas en los planos (la máscara suelo/roca sola no basta) para generar salas,
  `[TILES]` y `[DOORS]`; después reubicar entidades/objetos/notas desde el
  plano y el texto emparejados.
