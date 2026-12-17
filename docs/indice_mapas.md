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

## Pendiente de completar en próximos bloques

Libros ya localizados y con estructura conocida, pendientes de cerrar tabla
misión ↔ plano ↔ texto con el mismo cotejo:

- `tsqt` (36 páginas apaisadas, una página de libro por PDF): textos desde
  `pdftotext` en p.7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31, 33;
  falta confirmar planos y páginas especiales.
- `cripta` (28 páginas apaisadas): textos en p.7, 9, 11, 13, 15, 17, 19, 21,
  23, 25; falta confirmar planos.
- `congelado` (20 páginas PDF verticales = 40 mitades), `espejo` (20 = 40),
  `luna` (20 = 40), `toh` (23 = 46): hay que separar mitades y emparejar
  planos/notas por contenido (los planos tienen letras y notas propias).
- `delthrak` (52 páginas apaisadas): pendiente de clasificar planos, textos y
  páginas de reglas.
- Misiones online (`caida`, `norte`, `rogar`, `reinabruja`, `xorxel`, `nc`):
  ficheros pequeños, pendiente de índice propio.
