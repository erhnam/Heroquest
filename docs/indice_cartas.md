# Índice de cartas y efectos

Fase 0 del catálogo de cartas. La fuente es cada PDF de cartas de la
expansión revisado visualmente; `docs/fuentes/` es apoyo, no verdad
automática.

**Textos completos:** el fichero raíz `cartas.txt` es la fuente de verdad para
el nombre y la descripción completa de cada carta que se muestra en el juego.
Se carga en `src/game/cartas.rs` (`parse`, `todas`, `por_nombre`,
`por_nombre_y_tipo`, `por_id`, `titulo`, `titulo_o`, `texto`, `texto_de`,
`texto_o`, `texto_o_tipo`) y se usa como fuente preferente de **título y texto**
en las pantallas del juego: listas y descripciones de hechizos/pergaminos,
habilidades de Caballero, selección y uso de pociones, avisos modales al
encontrar tesoro/armas/armaduras/artefactos, uso de artefactos, cartas del mazo
de eventos, tienda, ficha/inventario y registro de sucesos (`gfx` y `ui`). Los
alias de nombres históricos del motor (`Anillo del Retorno` → `Anillo de
Retorno`, `Cráneo de Zafiros` → `El Cráneo de Zafiros`) se resuelven en el
catálogo. El formato se explica en la cabecera de `cartas.txt`:
bloques `=== Nombre ===` con `id` (opcional), `tipo`, `expansion`, `grupo`
(opcional), `precio` (opcional), `copias` (opcional) y `texto`. Las cartas
homónimas de distinto tipo se distinguen por `tipo` o `id` (p. ej. `Tempestad`
de Héroe y de Terror; dos `Oro!`, dos `Peligro!` y dos `El Señor de los Brujos`
con `id` explícito). Solo se añaden cartas cotejadas; las dudosas se marcan y no
se inventan.

Estado actual del `cartas.txt`: **458 bloques**, todos con texto. Desglose:

| Expansión (`expansion`) | Bloques | Contenido volcado |
|---|---:|---|
| `Base` | 82 | Sistema base oficial (héroes, monstruos, hechizos, tesoro, equipo, artefactos) |
| `Base (Extra FM)` | 1 | Fimir (extra fan) |
| `Base (Bruja Demoníaca y Druida Oso, FM)` | 2 | Bruja Demoníaca y Druida Oso |
| `Mythic (FM)` | 32 | Héroes Bardo/Bruja/Druida, sus hechizos, Aliento Ácido, jefes extra, artefactos, equipo/pociones, objetos |
| `Jefes Finales (FM)` | 11 | Jefes finales base; Fimir ya está aparte |
| `El Retorno del Señor de los Brujos` | 14 | 5 pergaminos, 5 artefactos, 4 pociones (oficial) |
| `La Torre de Kellar` | 9 | 8 pergaminos + Anillo de Fuego (oficial) |
| `La Torre de Kellar - Jefes Finales (FM)` | 6 | Esqueleto del Antiguo Rey Enano, Borokk, Gragor, Ograk, Armadura Encantada, Guardián del Risco de Grin |
| `La Profecía de Telor` | 10 | Bruja, Fellmarak, Varita, 3 hechizos de Bruja y 4 pociones |
| `El Tormento de la Reina de los Espíritus` | 8 | Bardo, Estoque, 3 hechizos de Bardo, Reina de Espíritus, Hoja Fantasma, Pluma Anti Veneno |
| `El Retorno del Señor de los Brujos - Jefes Finales (FM)` | 7 | Niebla Mortal, Kessandria, El Señor de los Brujos, Bellthor, Jinete Espectral, Guardia del Mal, Skulmar |
| `Nuevos Comienzos - Jefes Finales (FM)` | 7 | Criatura del Inframundo, Xor-Xel, Zoryana, Gor-Garak, Jracksfot, Lobo Zombi, Guanteletes |
| `El Horror Congelado` | 36 | 6 pergaminos, 6 hechizos de Terror, 3 artefactos, Raquetas, 6 pociones, ¡Veneno! ×2, Bárbara, 4 mercenarios, 4 monstruos, Krag, Gothar, Vilor (libro), Kelvinos |
| `El Horror Congelado - Extra (FM)` | 5 | Armadura de Hierro Frío, Escudo con Pinchos, Cuerno de Guerra de Mando, Lanza de la Reina de Hielo, Lobo |
| `El Horror Congelado - Jefes Finales (FM)` | 4 | Kelvinos, Vilor (FM), Gothar, Krag |
| `La Maga del Espejo` | 34 | 7 artefactos, 4 monstruos, 4 pociones, 7 hechizos de Terror, 8 hechizos élficos, 4 cartas de tesoro/adición |
| `La Maga del Espejo - Jefes Finales (FM)` | 3 | Tormuk, Alquimista, Sinestra |
| `La Luna del Terror` | 56 | 20 pociones de Alquimia, 7 artefactos, 5 objetos/equipo, 3 habilidades de Caballero, 3 hechizos de Terror, 4 reactivos/tesoro, Caballero, 4 mercenarios, 7 monstruos y Sir Ragnar/Magrian |
| `Las Junglas de Delthrak` | 35 | 4 pociones, 5 artefactos, 2 tesoros, 23 monstruos/jefes y Alegraíz |
| `La Cripta de la Oscuridad Perpetua` | 18 | 4 pociones, 3 artefactos, Lanza de dragón, 2 pergaminos, Aliento Ácido (Venim), 7 monstruos/jefes |
| `La Horda del Ogro` | 17 | 13 monstruos/jefes, Lobo aliado y los 3 Hechizos de Terror mentales (Parálisis Mental, Subyugación y Explosión Mental; textos del libreto, sin PDF de cartas) |
| `Mazo de Eventos (opcional)` | 46 | Las 46 cartas del mazo de eventos de `src/game/dungeon.rs` / `docs/eventos.md` (texto del motor) |
| `Héroes HQ21 (Pícaro y Monje)` | 15 | Pícaro, Pícara y Monje; Bandolera; 3 Habilidades de Pícaro y las 8 Técnicas de Estilo Elemental del Monje |

Criterios aplicados al volcado:

- Cada carta nueva lleva `id` explícito y estable; los nombres repetidos entre
  expansiones o tipos se distinguen por `id`/`tipo` (p. ej. `Escalofrío` de
  Pergamino y de Terror en Horror Congelado; `Miedo` de Héroe/Terror; `Bola de
  Fuego` de Kellar/Trowl/base).
- No se duplican reimpresiones exactas ya presentes (Kellar: Daga Mágica
  Arrojadiza y pociones ya en Trowl; Cripta: Druida, Daga y hechizos ya en
  Mythic/FM; Espejo: Elfo base; Luna: cartas cuyo texto coincide con otro bloque
  ya volcado). Las variantes con texto distinto sí se conservan con `id` propio.
- Archivos FM de la carpeta base y de expansiones se etiquetan `(FM)` en
  `expansion`. Las estadísticas de carta y las del libro se conservan por
  separado cuando discrepan; no se mezclan.

Discrepancias de fuentes detectadas al cotejar visualmente (prevalecen las
cartas impresas):

- **La Maga del Espejo:** los textos de `docs/fuentes/expansiones-07-11.md`
  para artefactos, pociones y hechizos no coinciden con el PDF de cartas
  (`Báculo Ancestral`, `Arco Élfico de la Venganza`, `Botas Élficas`,
  `Contrahechizo`, `Espejo Mágico`, `Estallido Mental`, `Restaurar Terror`,
  `Poción de Restauración Superior`, `Poción de Velocidad`/`Visión`/`Recuerdo`,
  etc.). Se transcribieron desde las páginas renderizadas del PDF de cartas.
  `Cartas (Alquimia).pdf` reimprime las mismas planchas (no se duplican cartas).
  El `Elfo` de la plancha es la carta base reimpresa, no el texto nuevo que
  figuraba en `docs/fuentes`.
- **Trowl - Jefes Finales (FM):** la carta impresa de `El Señor de los Brujos`
  da `10 / 5 / 6 / 4 / 6` (Mente 6); el libro recoge Mente 5. Se conserva el
  valor de la carta en `trowl_fm_senor_brujos`.
- **Horror Congelado:** `Cartas.pdf` tiene capa de texto parcial; se contrastó
  con el render. Las cartas `Extra (FM)` reales difieren de `docs/fuentes` en
  `Lanza de la Reina de Hielo` (2 dados, o 3 contra Oso de Guerra Polar; no 3
  fijos ni restricción de Escudo/Elfo) y en los textos de `Armadura de Hierro
  Frío`, `Escudo con Pinchos` y `Cuerno de Guerra de Mando`.
- **Vilor, Alquimista:** las cartas FM dan a Vilor `8 / 2 / 5 / 3 / 7` frente a
  `8 / 4 / 3 / 4 / 5` del libro; el Alquimista FM da `6 / 3 / 3 / 4 / 4` frente
  a `8 / 3 / 3 / 4 / 4` del libro (Gran Alquimista). Ambas versiones quedan
  registradas por separado.
- **Luna del Terror:** el PDF contiene **20** pociones de Alquimia, no 18; se
  volcaron las 20. `Poción de Fuerza Gélida` y otras comparten nombre con
  cartas de otras expansiones pero cambian el texto/precio; se conservan con
  `id` propio.
- **Delthrak:** el libreto no trae cartas físicas ni textos de los hechizos de
  Terror; se volcaron las cartas de equipo/tesoro/pociones/artefactos y los
  perfiles de monstruos/jefes literales del libreto.
- **Pícaro/Pícara y Monje (HQ21):** releídos directamente del PDF
  `HQ21 Rogue print ES V1.0.pdf` renderizado a 150 dpi y de los PNG de
  `HQ21 Monjes ES v1.0/` a tamaño completo. Corrige los `[DUDOSO]/[ILEGIBLE]`
  de `docs/fuentes/nuevos-heroes-delthrak.md`: el PDF de Pícara trae Pícaro
  (M) y Pícara (F), Bandolera (300), Daga y 3 Habilidades (Ambidiestra, Ataque
  de Oportunidad, Movilidad de Combate); no trae cartas de Capa/Ballesta/
  Herramientas. El Monje tiene Cuerpo 6 (no 7) y 8 Técnicas reales en 4
  Estilos Elementales (Aire: Ojo de la Tormenta/Dragón Volador; Tierra:
  Hablar con la Piedra/Fuerza de Montaña; Agua: Torrente Giratorio/Marejada;
  Fuego: Espíritu Ardiente/Toque de Infierno Infinito), con la regla de que
  Fuego exige haber agotado Aire, Agua y Tierra. Las cartas de héroe (y sus
  habilidades/hechizos propios + el pack HQ21) están siempre incluidas en
  cualquier `CardPool`.
- **Horda del Ogro:** no hay PDF de cartas; se volcaron los perfiles de
  monstruos/jefe/aliado con mecánica literal del libreto. Los 3 hechizos
  mentales (`Parálisis Mental`, `Subyugación`, `Explosión Mental`) se
  incorporaron como `Hechizo de Terror` a partir de las reglas literales del
  libro (el libreto no incluye las cartas físicas; se indica en su `grupo:
  Mental`).

## Selección de cartas por expansión o misión personalizada

El módulo `src/game/card_pool.rs` (`CardPool`, `CardCategory`) define qué
cartas están activas en una partida:

- **Campañas oficiales:** `CardPool::for_campaign(clave)` incluye siempre
  Base (oficial + Fimir extra) más la expansión de la campaña (`ltdk`, `ttp`,
  `tsqt`, `trowl`, `toh`, `congelado`, `espejo`, `luna`, `delthrak`, `cripta`,
  misiones online `nc/rogar/xorxel/norte/caida/reinabruja`). Los packs FM de la
  expansión se incluyen con ella.
- **Cartas de héroe siempre disponibles:** todas las cartas de tipo
  `Carta de Héroe`, `Habilidad` y `Hechizo de Héroe` (más todo el pack
  `Héroes HQ21 (Pícaro y Monje)`) se añaden a cualquier pool, sea Base o una
  expansión; no se pueden desmarcar en el selector.
- **Misiones personalizadas:** antes de elegir héroes se abre el selector
  `CardPoolPicker` (gfx) o preguntas de consola (TUI) con las categorías
  Tesoro, Artefactos, Hechizos de Terror/Caos, Hechizos de Héroe, Pergaminos,
  Equipo, Pociones, Monstruos, Héroes, Habilidades, Reactivos, Mercenarios,
  Aliados y Eventos. Permite marcar/desmarcar cartas, activar/desactivar una
  categoría entera o aplicar atajos (solo Base, todo, etc.). La selección se
  guarda en `SaveData.card_pool` (y por tanto en perfiles).
- **Uso real:** `TreasureDeck::from_pool` construye el mazo de Tesoro con las
  cartas de tipo Tesoro incluidas (Base + expansión o selección personalizada),
  respetando `copias`; las cartas especiales de expansión se conservan con su
  id y texto real. La **Tienda del Alquimista/Armería** (`shop::catalog_for_pool`)
  filtra el catálogo por el pool y añade dinámicamente las cartas de equipo y
  poción con precio de la expansión seleccionada. Las pociones de expansión
  tienen efecto propio (`potion::from_card`): restauración Cuerpo+Mente,
  recuperación de hechizos, Batalla con repetición de tirada, Celeridad, Grog
  Ogro y Visión (revela trampas/puertas secretas en la Línea de Visión), además
  de las ya existentes. El resto de categorías quedan disponibles para
  catálogos y selectores del juego a través del mismo pool.

## Monje HQ21: reglas implementadas en el motor

- Carta de héroe: Ataque 1* (2 dados al atacar sin arma), Defensa 3,
  Corporales 6, Mentales 4, Movimiento 2 Dados Rojos, sin arma inicial.
- 4 Estilos Elementales × 2 Técnicas: Aire (Ojo de la Tormenta / Dragón
  Volador), Tierra (Hablar con la Piedra / Fuerza de Montaña), Agua (Torrente
  Giratorio / Marejada), Fuego (Espíritu Ardiente / Toque de Infierno
  Infinito). Una Técnica por turno; al usarla su Estilo queda agotado.
- Fuego solo se desbloquea cuando Aire, Tierra y Agua están agotados.
- Al comienzo del turno del Monje, si no hay Monstruos en su Línea de visión,
  recupera todos los Estilos agotados.
- Automáticas: Dragón Volador (éxito automático al saltar una trampa), Fuerza
  de Montaña (+2 dados en ataque sin arma) y Torrente Giratorio (cancela el
  Daño, incluso en turno de monstruo). Marejada permite mover antes y después
  de la acción sin cerrar el turno.
- Implementación: `SpellEffect::Monk*` en `spell.rs`, estado
  `monk_styles_exhausted`/`monk_technique_used` en `Entity`, lógica en
  `magic.rs`, `combat.rs`, `board.rs`, `ai.rs` y recuperación en `state.rs`.
  Pruebas en `tests/monk.rs`.

## Inventario por expansión

| Expansión | PDF | Páginas | Contenido revisado | Estado |
|---|---|---:|---|---|
| `trowl` | `05.1.2 - El Retorno del Señor de los Brujos - Cartas.pdf` | 4 | 5 pergaminos, 5 artefactos, 4 pociones | Volcado (14 bloques) |
| `trowl` FM | `05.1.2 - El Retorno del Señor de los Brujos - Cartas - Jefes Finales (FM).pdf` | 2 | 7 jefes/monstruos revisados visualmente | Volcado (7 bloques); discrepancia Señor Mente 6 vs libro 5 |
| `kellar` | `02.2.2 - La Torre de Kellar - Cartas.pdf` | 4 | 8 pergaminos + Anillo de Fuego; reversos/reimpresiones | Volcado (9 bloques; reimpresiones no duplicadas) |
| `kellar` FM | `02.2.2 - La Torre de Kellar - Cartas - Jefes Finales (FM).pdf` | 2 | 6 jefes revisados visualmente | Volcado (6 bloques) |
| `ttp` | `03.1.2 - La Profecía de Telor - Cartas - Bruja y Fellmarak.pdf` | 2 | Bruja, Fellmarak, Varita, 3 hechizos; pociones del libro | Volcado (10 bloques) |
| `tsqt` | `04.1.2 - El Tormento de la Reina de los Espíritus - Cartas.pdf` | 2 | Bardo, Estoque, 3 hechizos, Reina de Espíritus; artefactos del libro | Volcado (8 bloques; reimpresiones no duplicadas) |
| `toh` | — | — | Libreto sin PDF de cartas (29 cartas ausentes) | Perfiles de monstruos/jefes/aliado volcados (14); hechizos mentales pendientes |
| `congelado` | `07.2.2 - El Horror Congelado - Cartas.pdf` | 8 | Pergaminos, Terror, artefactos, pociones, equipo, monstruos, Bárbara y mercenarios | Volcado (36 bloques; textos extraídos y verificados) |
| `congelado` Extra FM | `07.2.2 - Horror Congelado - Cartas - Extra.pdf` | 2 | 5 cartas revisadas visualmente | Volcado (5 bloques; textos corregidos frente a docs/fuentes) |
| `congelado` FM | `07.2.2. Horror Congelado - Cartas - Jefes Finales (FM).pdf` | 2 | Kelvinos, Vilor, Gothar, Krag | Volcado (4 bloques; Vilor FM discrepante del libro) |
| `espejo` | `08.1.2 - La Maga del Espejo - Cartas.pdf` | 8 | 35 anversos visuales: artefactos, monstruos, pociones, Terror, hechizos élficos, tesoros; Elfo reimpreso | Volcado (34 bloques; textos corregidos visualmente respecto a docs/fuentes) |
| `espejo` Alquimia | `08.1.2 - La Maga del Espejo - Cartas (Alquimia).pdf` | 8 | Reimpresión de las mismas planchas de `Cartas.pdf` | Sin cartas nuevas que duplicar |
| `espejo` FM | `08.1.2 - La Maga del Espejo - Cartas - Jefes Finales (FM).pdf` | 2 | Tormuk (×3 arte), Alquimista (×2), Sinestra (×2) | Volcado (3 bloques; Alquimista FM discrepante del libro) |
| `luna` | `09.2.2 - Luna del Terror -  Cartas.pdf` | 14 | 7 planchas de anverso revisadas visualmente | Volcado (56 bloques; 20 pociones, no 18) |
| `delthrak` | — (libreto `HQ21 Las Junglas de Delthrak`) + HQ21 Rogue/Monjes | 52 | Cartas de equipo/tesoro/pociones/artefactos y perfiles de monstruos | Volcado (35 bloques) |
| `HQ21` | `HQ21 Rogue print ES V1.0.pdf` + `HQ21 Monjes ES v1.0/*.png` | 4 + 17 PNG | Pícaro/Pícara, Monje, Bandolera, 3 habilidades de Pícaro, 8 técnicas de Monje | Volcado (15 bloques, revisado a alta resolución); siempre disponibles en cualquier pool |
| `cripta` | `11.1.2 ... Cartas - Druida.pdf` y `... - Venim.pdf` | 2+2 | Druida, Daga, 3 hechizos; Aliento Ácido, Venim; resto del libro | Volcado (18 bloques; Druida/Daga/hechizos reimpresos ya en Mythic) |
| `nc` FM | `01.1.1 - Nuevos Comienzos - Cartas - Jefes Finales.pdf` | 2 | 6 monstruos/jefes + Guanteletes | Volcado (7 bloques) |

## Reglas de indexado acordadas

1. Renderizar cada plancha y leer las cartas visualmente; no fiarse solo de
   `pdftotext` ni de `docs/fuentes/`.
2. Cada carta se anota con: nombre, tipo (hechizo héroe/Terror, tesoro,
   artefacto, poción, pergamino, arma, armadura, equipo, monstruo/jefe,
   mercenario, aliado, alquimia, evento u objeto de misión), expansión, página
   y posición en la plancha, texto literal, restricciones de clase/objeto,
   usos/consumo, y si es oficial, fan-made (`FM`), reimpresión o variante.
3. No duplicar reimpresiones (por ejemplo, comprobar Alquimia) sin conservar
   la variante documentada.
4. Contrastar cada carta con el catálogo del motor: `exacta`, `aproximada` o
   `pendiente`, y enlazar los mapas que la usan.
5. Si el texto es ilegible o ambiguo, dejarlo pendiente/dudoso; no inventar el
   efecto.
