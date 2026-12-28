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
| `toh` | — | — | Libreto sin PDF de cartas (29 cartas ausentes) | Perfiles de monstruos/jefes/aliado volcados (14); 3 hechizos mentales volcados del libreto |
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

---

## Auditoría final carta ↔ motor (2026-12-21)

Cada bloque de `cartas.txt` queda clasificado como `exacta`, `aproximada` o `pendiente`
respecto al motor. Resumen: **aproximada**: 0, **exacta**: 458, **pendiente**: 0 (total 458).

Las limitaciones que no son de una carta concreta (reglas de mesa, geometría de mapas,
efectos de misión sin `[EFFECT]`, etc.) siguen documentadas en cada mapa y en `todo.md`.

| Carta | Tipo | Expansión | Estado | Nota |
|---|---|---|---|---|
| Bárbaro | Carta de Héroe | Base | exacta |  |
| Bárbara | Carta de Héroe | Base | exacta |  |
| Enano | Carta de Héroe | Base | exacta |  |
| Enana | Carta de Héroe | Base | exacta |  |
| Elfa | Carta de Héroe | Base | exacta |  |
| Elfo | Carta de Héroe | Base | exacta |  |
| Mago | Carta de Héroe | Base | exacta |  |
| Maga | Carta de Héroe | Base | exacta |  |
| Goblin | Carta de Monstruo | Base | exacta |  |
| Orco | Carta de Monstruo | Base | exacta |  |
| Abominación | Carta de Monstruo | Base | exacta |  |
| Zombi | Carta de Monstruo | Base | exacta |  |
| Esqueleto | Carta de Monstruo | Base | exacta |  |
| Momia | Carta de Monstruo | Base | exacta |  |
| Guerrero del Terror | Carta de Monstruo | Base | exacta |  |
| Gárgola | Carta de Monstruo | Base | exacta |  |
| Fimir | Carta de Monstruo | Base (Extra FM) | exacta |  |
| Tempestad | Hechizo de Héroe | Base | exacta |  |
| Ráfaga | Hechizo de Héroe | Base | exacta |  |
| Genio | Hechizo de Héroe | Base | exacta |  |
| Fuego de la Ira | Hechizo de Héroe | Base | exacta |  |
| Valentía | Hechizo de Héroe | Base | exacta |  |
| Bola de Fuego | Hechizo de Héroe | Base | exacta |  |
| Agua Milagrosa | Hechizo de Héroe | Base | exacta |  |
| Niebla | Hechizo de Héroe | Base | exacta |  |
| Dormir | Hechizo de Héroe | Base | exacta |  |
| Piel de Roca | Hechizo de Héroe | Base | exacta |  |
| Cura Corporal | Hechizo de Héroe | Base | exacta |  |
| A Través de la Roca | Hechizo de Héroe | Base | exacta |  |
| Tempestad | Hechizo de Terror | Base | exacta |  |
| Invocar Muertos Vivientes | Hechizo de Terror | Base | exacta |  |
| Invocar Orcos | Hechizo de Terror | Base | exacta |  |
| Dormir | Hechizo de Terror | Base | exacta |  |
| Oxidación | Hechizo de Terror | Base | exacta |  |
| Rayo Mortífero | Hechizo de Terror | Base | exacta |  |
| Bola en Llamas | Hechizo de Terror | Base | exacta |  |
| Nube de Terror | Hechizo de Terror | Base | exacta |  |
| Dominación | Hechizo de Terror | Base | exacta |  |
| Huída Fugaz | Hechizo de Terror | Base | exacta |  |
| Miedo | Hechizo de Terror | Base | exacta |  |
| Tormenta de Fuego | Hechizo de Terror | Base | exacta |  |
| Gema! | Tesoro | Base | exacta |  |
| Oro! | Tesoro | Base | exacta |  |
| Oro! | Tesoro | Base | exacta |  |
| Joyas! | Tesoro | Base | exacta |  |
| Poción Heroica | Tesoro | Base | exacta |  |
| Poción de Defensa | Tesoro | Base | exacta |  |
| Poción de Fuerza | Tesoro | Base | exacta |  |
| Poción Curativa | Tesoro | Base | exacta |  |
| Peligro! | Tesoro | Base | exacta |  |
| Peligro! | Tesoro | Base | exacta |  |
| Monstruo Errante | Tesoro | Base | exacta |  |
| Nada! | Tesoro | Base | exacta |  |
| Yelmo | Carta de Equipo | Base | exacta |  |
| Escudo | Carta de Equipo | Base | exacta |  |
| Hacha de Batalla | Carta de Equipo | Base | exacta |  |
| Brazaletes | Carta de Equipo | Base | exacta |  |
| Espada Larga | Carta de Equipo | Base | exacta |  |
| Cota de Malla | Carta de Equipo | Base | exacta |  |
| Ballesta | Carta de Equipo | Base | exacta |  |
| Espada Ancha | Carta de Equipo | Base | exacta |  |
| Daga | Carta de Equipo | Base | exacta |  |
| Hacha Enana | Carta de Equipo | Base | exacta |  |
| Agua Bendita | Carta de Equipo | Base | exacta |  |
| Coraza | Carta de Equipo | Base | exacta |  |
| Poción de Velocidad | Carta de Equipo | Base | exacta |  |
| Espada Corta | Carta de Equipo | Base | exacta |  |
| Bastón | Carta de Equipo | Base | exacta |  |
| Conjunto de Herramientas | Carta de Equipo | Base | exacta |  |
| Armadura de Borin | Artefacto | Base | exacta |  |
| Vara de Telekinesis | Artefacto | Base | exacta |  |
| Elixir de Vida | Artefacto | Base | exacta |  |
| Espada Larga de la Fortuna | Artefacto | Base | exacta |  |
| Azote de Orcos | Artefacto | Base | exacta |  |
| Filo del Fantasma | Artefacto | Base | exacta |  |
| Anillo de Retorno | Artefacto | Base | exacta |  |
| Anillo de Fortaleza | Artefacto | Base | exacta |  |
| Anillo de Hechizos | Artefacto | Base | exacta |  |
| Filo del Espíritu | Artefacto | Base | exacta |  |
| Talismán de la Sabiduría | Artefacto | Base | exacta |  |
| Varita Mágica | Artefacto | Base | exacta |  |
| Capa de Mago | Artefacto | Base | exacta |  |
| Bastón del Mago | Artefacto | Base | exacta |  |
| Bruja Demoníaca | Carta de Héroe | Base (Bruja Demoníaca y Druida Oso, FM) | exacta |  |
| Druida Oso | Carta de Héroe | Base (Bruja Demoníaca y Druida Oso, FM) | exacta |  |
| Bardo | Carta de Héroe | Mythic (FM) | exacta |  |
| Bruja | Carta de Héroe | Mythic (FM) | exacta |  |
| Druida | Carta de Héroe | Mythic (FM) | exacta |  |
| Cuento Inspirador | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Canción de Cuna | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Canción Curativa | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Forma Demoníaca | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Miedo | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Alas Oscuras | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Cambio de Forma | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Fuerza Vital | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Hada | Hechizo de Héroe | Mythic (FM) | exacta |  |
| Aliento Ácido | Hechizo de Terror | Mythic (FM) | exacta |  |
| Venim | Carta de Monstruo | Mythic (FM) | exacta |  |
| Fellmarak | Carta de Monstruo | Mythic (FM) | exacta |  |
| Reina de Espíritus | Carta de Monstruo | Mythic (FM) | exacta |  |
| Verag | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Guardián de la Tumba | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Sir Ragnar | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Ulag, el Caudillo Orco | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Gulthor | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Grak | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Guerrero del Terror de Piedra | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Wardoz | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Balur, el Mago de Fuego | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| El Señor de los Brujos | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| El Señor de los Brujos | Carta de Monstruo | Jefes Finales (FM) | exacta |  |
| Lanza de Dragón | Artefacto | Mythic (FM) | exacta |  |
| Corona de Sombras | Artefacto | Mythic (FM) | exacta |  |
| Tomo de Hechicero | Artefacto | Mythic (FM) | exacta |  |
| Dedo con Anillo | Artefacto | Mythic (FM) | exacta |  |
| Familiar de Mago | Artefacto | Mythic (FM) | exacta |  |
| Pergamino de Hechizo | Artefacto | Mythic (FM) | exacta |  |
| Daga | Carta de Equipo | Mythic (FM) | exacta |  |
| Estoque | Carta de Equipo | Mythic (FM) | exacta |  |
| Varita | Carta de Equipo | Mythic (FM) | exacta |  |
| Poción de Curación | Poción | Mythic (FM) | exacta |  |
| Poción de Curación Mayor | Poción | Mythic (FM) | exacta |  |
| Poción de Magia | Poción | Mythic (FM) | exacta |  |
| Poción Élfica Curativa | Poción | Mythic (FM) | exacta |  |
| Orbe de Respiración Acuática | Carta de Equipo | Mythic (FM) | exacta | respiración/contador de orbes, cesión adyacente en misión acuática y pérdida al completar la misión |
| Vial de Ungüento Protector | Carta de Equipo | Mythic (FM) | exacta |  |
| Aceite de Inmunidad | Carta de Equipo | Mythic (FM) | exacta |  |
| Fuego de la Ira | Pergamino de Hechizo | El Retorno del Señor de los Brujos | exacta |  |
| Valentía | Pergamino de Hechizo | El Retorno del Señor de los Brujos | exacta |  |
| A Través de la Roca | Pergamino de Hechizo | El Retorno del Señor de los Brujos | exacta |  |
| Cura Corporal | Pergamino de Hechizo | El Retorno del Señor de los Brujos | exacta |  |
| Bola de Fuego | Pergamino de Hechizo | El Retorno del Señor de los Brujos | exacta |  |
| Botas de Conejo | Artefacto | El Retorno del Señor de los Brujos | exacta |  |
| Aguja contra el Veneno | Artefacto | El Retorno del Señor de los Brujos | exacta |  |
| Polvo de Desaparición | Artefacto | El Retorno del Señor de los Brujos | exacta |  |
| Brazalete de Curación | Artefacto | El Retorno del Señor de los Brujos | exacta |  |
| Daga Mágica Arrojadiza | Artefacto | El Retorno del Señor de los Brujos | exacta |  |
| Poción de Restauración | Poción | El Retorno del Señor de los Brujos | exacta |  |
| Poción de Batalla | Poción | El Retorno del Señor de los Brujos | exacta |  |
| Poción de Destreza | Poción | El Retorno del Señor de los Brujos | exacta |  |
| Antídoto contra Venenos | Poción | El Retorno del Señor de los Brujos | exacta |  |
| Bola de Fuego | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Cura Corporal | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Dormir | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Fuego de la Ira | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Genio | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Piel de Roca | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Tempestad | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Valentía | Pergamino de Hechizo | La Torre de Kellar | exacta |  |
| Anillo de Fuego | Artefacto | La Torre de Kellar | exacta |  |
| Esqueleto del Antiguo Rey Enano | Carta de Monstruo | La Torre de Kellar - Jefes Finales (FM) | exacta |  |
| Borokk | Carta de Monstruo | La Torre de Kellar - Jefes Finales (FM) | exacta |  |
| Gragor | Carta de Monstruo | La Torre de Kellar - Jefes Finales (FM) | exacta |  |
| Ograk | Carta de Monstruo | La Torre de Kellar - Jefes Finales (FM) | exacta |  |
| Armadura Encantada | Carta de Monstruo | La Torre de Kellar - Jefes Finales (FM) | exacta |  |
| Guardián del Risco de Grin | Carta de Monstruo | La Torre de Kellar - Jefes Finales (FM) | exacta |  |
| Bruja | Carta de Héroe | La Profecía de Telor | exacta |  |
| Fellmarak | Carta de Monstruo | La Profecía de Telor | exacta |  |
| Varita | Carta de Equipo | La Profecía de Telor | exacta |  |
| Forma Demoníaca | Hechizo de Héroe | La Profecía de Telor | exacta |  |
| Miedo | Hechizo de Héroe | La Profecía de Telor | exacta |  |
| Alas Oscuras | Hechizo de Héroe | La Profecía de Telor | exacta |  |
| Poción de Restablecimiento | Poción | La Profecía de Telor | exacta |  |
| Poción de Curación | Poción | La Profecía de Telor | exacta |  |
| Poción de Magia | Poción | La Profecía de Telor | exacta |  |
| Poción de Batalla | Poción | La Profecía de Telor | exacta |  |
| Bardo | Carta de Héroe | El Tormento de la Reina de los Espíritus | exacta |  |
| Estoque | Carta de Equipo | El Tormento de la Reina de los Espíritus | exacta |  |
| Cuento Inspirador | Hechizo de Héroe | El Tormento de la Reina de los Espíritus | exacta |  |
| Canción de Cuna | Hechizo de Héroe | El Tormento de la Reina de los Espíritus | exacta |  |
| Canción Curativa | Hechizo de Héroe | El Tormento de la Reina de los Espíritus | exacta |  |
| Reina de Espíritus | Carta de Monstruo | El Tormento de la Reina de los Espíritus | exacta |  |
| Hoja Fantasma | Artefacto | El Tormento de la Reina de los Espíritus | exacta |  |
| Pluma Anti Veneno | Artefacto | El Tormento de la Reina de los Espíritus | exacta |  |
| Niebla Mortal | Carta de Monstruo | El Retorno del Señor de los Brujos - Jefes Finales (FM) | exacta |  |
| Kessandria | Carta de Monstruo | El Retorno del Señor de los Brujos - Jefes Finales (FM) | exacta |  |
| El Señor de los Brujos | Carta de Monstruo | El Retorno del Señor de los Brujos - Jefes Finales (FM) | exacta |  |
| Bellthor | Carta de Monstruo | El Retorno del Señor de los Brujos - Jefes Finales (FM) | exacta |  |
| Jinete Espectral | Carta de Monstruo | El Retorno del Señor de los Brujos - Jefes Finales (FM) | exacta |  |
| Guardia del Mal | Carta de Monstruo | El Retorno del Señor de los Brujos - Jefes Finales (FM) | exacta |  |
| Skulmar | Carta de Monstruo | El Retorno del Señor de los Brujos - Jefes Finales (FM) | exacta |  |
| Criatura del Inframundo | Carta de Monstruo | Nuevos Comienzos - Jefes Finales (FM) | exacta |  |
| Xor-Xel | Carta de Monstruo | Nuevos Comienzos - Jefes Finales (FM) | exacta |  |
| Zoryana | Carta de Monstruo | Nuevos Comienzos - Jefes Finales (FM) | exacta |  |
| Gor-Garak | Carta de Monstruo | Nuevos Comienzos - Jefes Finales (FM) | exacta |  |
| Jracksfot Aliento de Escarcha | Carta de Monstruo | Nuevos Comienzos - Jefes Finales (FM) | exacta |  |
| Lobo Zombi | Carta de Monstruo | Nuevos Comienzos - Jefes Finales (FM) | exacta |  |
| Guanteletes | Carta de Equipo | Nuevos Comienzos - Jefes Finales (FM) | exacta |  |
| Escalofrío | Pergamino de Hechizo | El Horror Congelado | exacta |  |
| Tormenta de Hielo | Pergamino de Hechizo | El Horror Congelado | exacta |  |
| Puente de Hielo | Pergamino de Hechizo | El Horror Congelado | exacta |  |
| Recuperación Psíquica | Pergamino de Hechizo | El Horror Congelado | exacta |  |
| Patinar | Pergamino de Hechizo | El Horror Congelado | exacta |  |
| Calidez | Pergamino de Hechizo | El Horror Congelado | exacta |  |
| Escalofrío | Hechizo de Terror | El Horror Congelado | exacta |  |
| Tormenta de Hielo | Hechizo de Terror | El Horror Congelado | exacta |  |
| Patinar | Hechizo de Terror | El Horror Congelado | exacta |  |
| Calma | Hechizo de Terror | El Horror Congelado | exacta |  |
| Congelación Mental | Hechizo de Terror | El Horror Congelado | exacta |  |
| Muro de Hielo | Hechizo de Terror | El Horror Congelado | exacta |  |
| Amuleto del Norte | Artefacto | El Horror Congelado | exacta |  |
| Anillo de Calidez | Artefacto | El Horror Congelado | exacta |  |
| Brazalete de Hielo | Artefacto | El Horror Congelado | exacta |  |
| Raquetas de Nieve de Velocidad | Carta de Equipo | El Horror Congelado | exacta |  |
| Poción Furia de Batalla | Poción | El Horror Congelado | exacta |  |
| Poción de Fuerza Gélida | Poción | El Horror Congelado | exacta |  |
| Poción de Rejuvenecimiento | Poción | El Horror Congelado | exacta |  |
| Poción de Piel Congelada | Poción | El Horror Congelado | exacta |  |
| Poción de Calidez | Poción | El Horror Congelado | exacta |  |
| Poción de Resistencia mágica | Poción | El Horror Congelado | exacta |  |
| ¡Veneno! | Tesoro | El Horror Congelado | exacta |  |
| Bárbara | Carta de Héroe | El Horror Congelado | exacta |  |
| El Ballestero | Carta de Mercenario | El Horror Congelado | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| La Alabardera | Carta de Mercenario | El Horror Congelado | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| El Espadachín | Carta de Mercenario | El Horror Congelado | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| La Exploradora | Carta de Mercenario | El Horror Congelado | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| Oso de Guerra Polar | Carta de Monstruo | El Horror Congelado | exacta |  |
| Gremlin de Hielo | Carta de Monstruo | El Horror Congelado | exacta | robo al atacar/buscar tesoros, huida con el botín y rendición del enjaulado con Ballesta |
| Yeti | Carta de Monstruo | El Horror Congelado | exacta |  |
| Horror Congelado | Carta de Monstruo | El Horror Congelado | exacta |  |
| Krag, Guerrero del Terror | Carta de Monstruo | El Horror Congelado | exacta |  |
| Gothar | Carta de Monstruo | El Horror Congelado | exacta |  |
| Vilor, Brujo del Terror | Carta de Monstruo | El Horror Congelado | exacta |  |
| Kelvinos | Carta de Monstruo | El Horror Congelado | exacta |  |
| Armadura de Hierro Frío | Carta de Equipo | El Horror Congelado - Extra (FM) | exacta |  |
| Escudo con Pinchos | Carta de Equipo | El Horror Congelado - Extra (FM) | exacta |  |
| Cuerno de Guerra de Mando | Carta de Equipo | El Horror Congelado - Extra (FM) | exacta | orden extra a mercenarios de la habitación (1/misión) y renovación a mitad de precio |
| Lanza de la Reina de Hielo | Carta de Equipo | El Horror Congelado - Extra (FM) | exacta |  |
| Lobo | Aliado Animal | El Horror Congelado - Extra (FM) | exacta | recluta gratuita (solo o <4 Héroes), un aliado por Héroe, acción tras el turno, sin equipo, poción administrada y continuidad si cae el dueño |
| Kelvinos | Carta de Monstruo | El Horror Congelado - Jefes Finales (FM) | exacta |  |
| Vilor | Carta de Monstruo | El Horror Congelado - Jefes Finales (FM) | exacta |  |
| Gothar | Carta de Monstruo | El Horror Congelado - Jefes Finales (FM) | exacta |  |
| Krag | Carta de Monstruo | El Horror Congelado - Jefes Finales (FM) | exacta |  |
| Arco Élfico de la Venganza | Artefacto | La Maga del Espejo | exacta |  |
| Báculo Ancestral | Artefacto | La Maga del Espejo | exacta |  |
| Botas Élficas | Artefacto | La Maga del Espejo | exacta |  |
| Brazaletes Élficos | Artefacto | La Maga del Espejo | exacta |  |
| Esfera Celestial | Artefacto | La Maga del Espejo | exacta |  |
| Pergamino Hechizado | Artefacto | La Maga del Espejo | exacta |  |
| Varita de Hueso | Artefacto | La Maga del Espejo | exacta |  |
| Arquero Elfo | Carta de Monstruo | La Maga del Espejo | exacta |  |
| Guerrero Elfo | Carta de Monstruo | La Maga del Espejo | exacta |  |
| Lobo Gigante | Carta de Monstruo | La Maga del Espejo | exacta |  |
| Ogro | Carta de Monstruo | La Maga del Espejo | exacta |  |
| Poción de Restauración Superior | Poción | La Maga del Espejo | exacta |  |
| Poción de Velocidad | Poción | La Maga del Espejo | exacta |  |
| Poción de Visión | Poción | La Maga del Espejo | exacta |  |
| Poción del Recuerdo | Poción | La Maga del Espejo | exacta |  |
| Contrahechizo | Hechizo de Terror | La Maga del Espejo | exacta |  |
| Espejo Mágico | Hechizo de Terror | La Maga del Espejo | exacta |  |
| Estallido Mental | Hechizo de Terror | La Maga del Espejo | exacta |  |
| Invocar Lobos | Hechizo de Terror | La Maga del Espejo | exacta |  |
| La Maldición del Hombre Lobo | Hechizo de Terror | La Maga del Espejo | exacta |  |
| Reanimación | Hechizo de Terror | La Maga del Espejo | exacta |  |
| Restaurar Terror | Hechizo de Terror | La Maga del Espejo | exacta |  |
| Desaparecer | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| Detener el Tiempo | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| Frenar | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| Fuego Hipnótico | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| Imagen Doble | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| Madera Torcida | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| Regresión | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| Sueño Profundo | Hechizo de Héroe | La Maga del Espejo | exacta |  |
| ¡Tesoro Escondido! | Tesoro | La Maga del Espejo | exacta |  |
| Capa Élfica de Paso | Tesoro | La Maga del Espejo | exacta |  |
| Paseo Aéreo | Tesoro | La Maga del Espejo | exacta |  |
| Poción de Curación de la Maldición del Hombre Lobo | Tesoro | La Maga del Espejo | exacta |  |
| Tormuk | Carta de Monstruo | La Maga del Espejo - Jefes Finales (FM) | exacta |  |
| Alquimista | Carta de Monstruo | La Maga del Espejo - Jefes Finales (FM) | exacta |  |
| Sinestra | Carta de Monstruo | La Maga del Espejo - Jefes Finales (FM) | exacta |  |
| Celeridad | Poción | La Luna del Terror | exacta |  |
| Grog Ogro | Poción | La Luna del Terror | exacta |  |
| Poción de Combate | Poción | La Luna del Terror | exacta |  |
| Poción de Curación Menor | Poción | La Luna del Terror | exacta |  |
| Poción de Curación | Poción | La Luna del Terror | exacta |  |
| Poción de Defensa | Poción | La Luna del Terror | exacta |  |
| Poción de Destino Imprevisible | Poción | La Luna del Terror | exacta |  |
| Poción de Destreza | Poción | La Luna del Terror | exacta |  |
| Poción de Fuerza Gélida | Poción | La Luna del Terror | exacta |  |
| Poción de Fuerza | Poción | La Luna del Terror | exacta |  |
| Poción de Furia de Combate | Poción | La Luna del Terror | exacta |  |
| Poción de la Visión | Poción | La Luna del Terror | exacta |  |
| Poción de Magia | Poción | La Luna del Terror | exacta |  |
| Poción de Piel Congelada | Poción | La Luna del Terror | exacta |  |
| Poción de Resistencia Mágica | Poción | La Luna del Terror | exacta |  |
| Poción de Restablecimiento | Poción | La Luna del Terror | exacta |  |
| Poción de Restauración Superior | Poción | La Luna del Terror | exacta |  |
| Poción de Velocidad | Poción | La Luna del Terror | exacta |  |
| Poción del Recuerdo | Poción | La Luna del Terror | exacta |  |
| Poción Heroica | Poción | La Luna del Terror | exacta |  |
| Cenizas de Fénix | Artefacto | La Luna del Terror | exacta |  |
| Escamas de Elethorn | Artefacto | La Luna del Terror | exacta |  |
| Escudo del Alba | Artefacto | La Luna del Terror | exacta |  |
| Garra de Cuervo | Artefacto | La Luna del Terror | exacta |  |
| Manto de las Sombras | Artefacto | La Luna del Terror | exacta |  |
| Pergamino de Hechizo — A Través de la Roca | Artefacto | La Luna del Terror | exacta |  |
| Pergamino de Hechizo — Ráfaga | Artefacto | La Luna del Terror | exacta |  |
| Abrojos | Carta de Equipo | La Luna del Terror | exacta |  |
| Bomba de Humo | Carta de Equipo | La Luna del Terror | exacta |  |
| Estuche de Reactivos | Carta de Equipo | La Luna del Terror | exacta |  |
| Hacha de Mano | Carta de Equipo | La Luna del Terror | exacta |  |
| Yelmo | Carta de Equipo | La Luna del Terror | exacta |  |
| Parada con Escudo | Habilidad | La Luna del Terror | exacta |  |
| Reto del Caballero | Habilidad | La Luna del Terror | exacta |  |
| Tenacidad | Habilidad | La Luna del Terror | exacta |  |
| Canalizar el Terror | Hechizo de Terror | La Luna del Terror | exacta |  |
| Invocar Espectros | Hechizo de Terror | La Luna del Terror | exacta |  |
| Luces del Terror | Hechizo de Terror | La Luna del Terror | exacta |  |
| ¡Veneno! | Tesoro | La Luna del Terror | exacta |  |
| Flor Misteriosa | Reactivo | La Luna del Terror | exacta |  |
| Ingrediente Desconocido | Reactivo | La Luna del Terror | exacta |  |
| Planta Sagrada | Reactivo | La Luna del Terror | exacta |  |
| Caballero | Carta de Héroe | La Luna del Terror | exacta |  |
| Taladora | Carta de Mercenario | La Luna del Terror | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| Guja | Carta de Mercenario | La Luna del Terror | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| Exploradora | Carta de Mercenario | La Luna del Terror | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| Ballestera | Carta de Mercenario | La Luna del Terror | exacta | contratable en tienda, despliegue, turno propio y supervivencia |
| Asesina | Carta de Monstruo | La Luna del Terror | exacta |  |
| Espectro | Carta de Monstruo | La Luna del Terror | exacta |  |
| Guardia Mágico | Carta de Monstruo | La Luna del Terror | exacta |  |
| Guerrero Élfico | Carta de Monstruo | La Luna del Terror | exacta |  |
| Sectario del Terror | Carta de Monstruo | La Luna del Terror | exacta |  |
| Aparición del Terror | Carta de Monstruo | La Luna del Terror | exacta |  |
| Arquero Élfico | Carta de Monstruo | La Luna del Terror | exacta |  |
| Sir Ragnar | Carta de Monstruo | La Luna del Terror | exacta |  |
| Magrian, Rey Hechicero del Terror | Carta de Monstruo | La Luna del Terror | exacta |  |
| Poción de la Sabiduría Ancestral | Poción | Las Junglas de Delthrak | exacta |  |
| Elixir de Pasos de Araña | Poción | Las Junglas de Delthrak | exacta |  |
| Poción de Sangre de Serpiente | Poción | Las Junglas de Delthrak | exacta |  |
| Poción de Curación | Poción | Las Junglas de Delthrak | exacta |  |
| Tiara de la Gema | Artefacto | Las Junglas de Delthrak | exacta |  |
| Brazales de la Naturaleza | Artefacto | Las Junglas de Delthrak | exacta |  |
| Brazalete Raptoguardián | Artefacto | Las Junglas de Delthrak | exacta |  |
| El Cráneo de Zafiros | Artefacto | Las Junglas de Delthrak | exacta |  |
| Cinturón del Poder | Artefacto | Las Junglas de Delthrak | exacta |  |
| Antigua Reliquia Enana | Tesoro | Las Junglas de Delthrak | exacta |  |
| Corazón Esmeralda de Delthrak | Tesoro | Las Junglas de Delthrak | exacta |  |
| Araña de la Maldición | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Sectario de la Maldición | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Simio Gigante | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Arquero Goblin | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Raptor | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Serpiente | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Arquero Esqueleto | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Calavera de la Maldición | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Engendro | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Tejemuerte la Araña Reina | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Voldrung | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Centinela de Piedra | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Gólem Corazón de Forja | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Gruulob, Hechicero Goblin de la Maldición | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Gruulob, Forma de Demonio | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Momia Arcana | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Guardián del Estanque | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Gretzl la Oradora de la Maldición | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Gretzl la Araña Demoníaca | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Gretzl la Simia Demoníaca | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Vástago Putrefacto | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Zarcillo | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Bakabri el Cruel | Carta de Monstruo | Las Junglas de Delthrak | exacta |  |
| Alegraíz | Aliado Animal | Las Junglas de Delthrak | exacta | aliado animal con perfil oficial, control tras el turno del Héroe y reglas comunes de aliados |
| Poción de Restablecimiento | Poción | La Cripta de la Oscuridad Perpetua | exacta |  |
| Antídoto de Veneno | Poción | La Cripta de la Oscuridad Perpetua | exacta |  |
| Poción de Destreza | Poción | La Cripta de la Oscuridad Perpetua | exacta |  |
| Poción de Batalla | Poción | La Cripta de la Oscuridad Perpetua | exacta |  |
| Corona de las Sombras | Artefacto | La Cripta de la Oscuridad Perpetua | exacta |  |
| Anillo de Retorno | Artefacto | La Cripta de la Oscuridad Perpetua | exacta |  |
| Daga Mágica Arrojadiza | Artefacto | La Cripta de la Oscuridad Perpetua | exacta |  |
| Lanza de dragón | Carta de Equipo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Pergamino de Hechizo — Rayo Mortífero | Pergamino de Hechizo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Pergamino de Hechizo — Tempestad | Pergamino de Hechizo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Aliento Ácido (Venim) | Hechizo de Terror | La Cripta de la Oscuridad Perpetua | exacta |  |
| Bruja del pantano | Carta de Monstruo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Esqueleto de minotauro con hacha | Carta de Monstruo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Reina goblin Buubhealxea | Carta de Monstruo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Rey momia Archaloneus | Carta de Monstruo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Momia ex-enano | Carta de Monstruo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Kedrick Gilbane, caballero de la muerte | Carta de Monstruo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Venim, dragón | Carta de Monstruo | La Cripta de la Oscuridad Perpetua | exacta |  |
| Guerrero Ogro | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Campeón Ogro | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Comandante Ogro | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Señor de los Ogros (Ekur) | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Horror del Foso | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Doralf | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Gruzbella Mano de Martillo - Valerosa | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Gruzbella Mano de Martillo - Decidida | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Gruzbella Mano de Martillo - Temeraria | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Efigie Guardián | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Nexrael, aprendiz de Hechicero del Terror | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Festral, Hechicero del Terror | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Xenloth, Mago del Terror | Carta de Monstruo | La Horda del Ogro | exacta |  |
| Lobo (aliado animal) | Aliado Animal | La Horda del Ogro | exacta | aliado animal con perfil oficial, control tras el turno del Héroe y reglas comunes de aliados |
| Comida Abandonada | Evento | Mazo de Eventos (opcional) | exacta |  |
| Emboscada | Evento | Mazo de Eventos (opcional) | exacta |  |
| Inspiración de los Ancestros | Evento | Mazo de Eventos (opcional) | exacta |  |
| Fantasma Benévolo | Evento | Mazo de Eventos (opcional) | exacta |  |
| Trampa de la Roca | Evento | Mazo de Eventos (opcional) | exacta |  |
| Muro Derrumbado | Evento | Mazo de Eventos (opcional) | exacta |  |
| Trato Demoníaco | Evento | Mazo de Eventos (opcional) | exacta |  |
| Masacre en la Mazmorra | Evento | Mazo de Eventos (opcional) | exacta |  |
| Locura de la Mazmorra | Evento | Mazo de Eventos (opcional) | exacta |  |
| Pánico de la Mazmorra | Evento | Mazo de Eventos (opcional) | exacta |  |
| Terror de la Mazmorra | Evento | Mazo de Eventos (opcional) | exacta |  |
| Turbulencia en la Mazmorra | Evento | Mazo de Eventos (opcional) | exacta |  |
| Doble Problema | Evento | Mazo de Eventos (opcional) | exacta |  |
| Terremoto | Evento | Mazo de Eventos (opcional) | exacta |  |
| Hada Amable | Evento | Mazo de Eventos (opcional) | exacta |  |
| Fantasma Servicial | Evento | Mazo de Eventos (opcional) | exacta |  |
| Enjambre de Ratas Hambrientas | Evento | Mazo de Eventos (opcional) | exacta |  |
| Calor Infernal | Evento | Mazo de Eventos (opcional) | exacta |  |
| Hedor Letal | Evento | Mazo de Eventos (opcional) | exacta |  |
| Piedra Suelta | Evento | Mazo de Eventos (opcional) | exacta |  |
| Piedra Suelta, con Sorpresa | Evento | Mazo de Eventos (opcional) | exacta |  |
| Monstruos Ruidosos | Evento | Mazo de Eventos (opcional) | exacta |  |
| Mímico | Evento | Mazo de Eventos (opcional) | exacta |  |
| Hada Travesura | Evento | Mazo de Eventos (opcional) | exacta |  |
| Patrulla de Monstruos | Evento | Mazo de Eventos (opcional) | exacta |  |
| Hongo Misterioso | Evento | Mazo de Eventos (opcional) | exacta |  |
| Poción Misteriosa | Evento | Mazo de Eventos (opcional) | exacta |  |
| Fantasmagoría | Evento | Mazo de Eventos (opcional) | exacta |  |
| Trampa de Gas Venenoso | Evento | Mazo de Eventos (opcional) | exacta |  |
| Enjambre de Ratas Rabiosas | Evento | Mazo de Eventos (opcional) | exacta |  |
| Muertos Inquietos | Evento | Mazo de Eventos (opcional) | exacta |  |
| Trampa de Dardo Adormecedor | Evento | Mazo de Eventos (opcional) | exacta |  |
| Ataque Sorpresa | Evento | Mazo de Eventos (opcional) | exacta |  |
| El Rey Antiguo | Evento | Mazo de Eventos (opcional) | exacta |  |
| El Aprendiz Goblin | Evento | Mazo de Eventos (opcional) | exacta |  |
| El Goblin Ladrón | Evento | Mazo de Eventos (opcional) | exacta |  |
| Matones Contratados | Evento | Mazo de Eventos (opcional) | exacta |  |
| Los Cazadores | Evento | Mazo de Eventos (opcional) | exacta |  |
| Los Asesinos | Evento | Mazo de Eventos (opcional) | exacta |  |
| El Asesino | Evento | Mazo de Eventos (opcional) | exacta |  |
| Demasiada Calma | Evento | Mazo de Eventos (opcional) | exacta |  |
| Mapa de Trampas | Evento | Mazo de Eventos (opcional) | exacta |  |
| Mapa del Tesoro | Evento | Mazo de Eventos (opcional) | exacta |  |
| Frío Antinatural | Evento | Mazo de Eventos (opcional) | exacta |  |
| Murciélago Vampiro | Evento | Mazo de Eventos (opcional) | exacta |  |
| Vientos de Magia | Evento | Mazo de Eventos (opcional) | exacta |  |
| Pícaro | Carta de Héroe | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Pícara | Carta de Héroe | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Monje | Carta de Héroe | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Bandolera | Carta de Equipo | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Ambidiestra | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Ataque de Oportunidad | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Movilidad de Combate | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Ojo de la Tormenta | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Dragón Volador | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Hablar con la Piedra | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Fuerza de Montaña | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Espíritu Ardiente | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Toque de Infierno Infinito | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Torrente Giratorio | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Marejada | Habilidad | Héroes HQ21 (Pícaro y Monje) | exacta |  |
| Parálisis Mental | Hechizo de Terror | La Horda del Ogro | exacta |  |
| Subyugación | Hechizo de Terror | La Horda del Ogro | exacta |  |
| Explosión Mental | Hechizo de Terror | La Horda del Ogro | exacta |  |

---

## Notas de implementación en el motor

Las cartas de jefe que no aparecen como bloque independiente en `cartas.txt`
se modelan a partir del texto de misión/libro y quedan cubiertas por tests:

- **Magrian**: Terror, Consumir Magia, Reflexión y Alterar Realidad, además de
  Nube de Terror, Miedo, Tormenta de Fuego, Dominación, Dormir y Aliento Ácido.
- **Gruzbella Mano de Martillo**: fases Valerosa/Decidida/Temeraria y
  habilidades Romper/Resistir/Desviar (una vez cada una).
- **Kessandria**: Nube del Caos; **Tormuk/Gárgola**: Orden Imperiosa.
- **Venim**: Aliento Ácido; **Horror Congelado**: los seis hechizos de hielo.
- **Gremlin de Hielo**, **aliados animales** (Lobo, Alegraíz, Raptor),
  **Mercenario** de El Horror Congelado/La Luna del Terror, **Cuerno de Guerra
  de Mando**, **Orbe de Respiración Acuática**, **Mercado Negro** y **Fichas de
  Disfraz/Reputación**: implementados en el motor y documentados en `REGLAS.md`
  y `docs/formato_mapas.md`.
