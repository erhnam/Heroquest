# Guía del formato de mapas

Este documento explica cómo se escribe una misión en `maps/*.txt`: secciones,
símbolos de `[TILES]`, entidades, muebles, trampas, puertas, escaleras y
tesoros. La referencia formal está en `REGLAS.md` (Anexo F), pero esta guía es
la chuleta práctica para crear o editar mapas.

## 1. Estructura del fichero

Un mapa es texto plano. Las secciones empiezan por una línea entre corchetes:

```text
# Comentario libre (solo al principio o dentro de secciones)
[MISSION]
Texto de introducción que ve el jugador.

[TILES]
...tablero...

[ENTITIES]
...héroes, monstruos, muebles, tesoros y errantes...

[STAIRS]
...escaleras...

[DOORS]
...puertas de borde...

[TELEPORT]
...casillas de teletransporte (solo misiones con puertas mágicas)...

[MINE_GOLD]
...oro maldito de la mina...
```

- `[TILES]` es obligatoria.
- Debe haber al menos un `Hero` en `[ENTITIES]`.
- Las líneas que empiezan por `#` dentro de `[TILES]` son muros; no son
  comentarios dentro de `[ENTITIES]` (allí `#` inicia un comentario de línea).
- Todos los mapas de la campaña usan un tablero de **28×21** con un borde de
  roca de una casilla: el área jugable real es 26×19. Las coordenadas son
  `x` (columna) e `y` (fila), empezando en `(0,0)` arriba a la izquierda.
- Todas las filas de `[TILES]` deben tener el mismo ancho.

## 2. `[TILES]`: símbolos del tablero

Cada carácter es una casilla. Estos son los símbolos que entiende el motor:

| Símbolo | Significado |
|---|---|
| `#` | Muro / roca |
| `.` o espacio | Suelo de pasillo (sala 0) |
| `X` | Casilla bloqueada / escombros / roca que no se puede pisar |
| `<` | Escalera (sala 0; hereda la sala si todas sus vecinas son de esa sala) |
| `+` | Puerta cerrada como **casilla** (mapas antiguos) |
| `-` | Puerta abierta como **casilla** (mapas antiguos) |
| `S` | Puerta secreta oculta como **casilla** (mapas antiguos) |
| `s` | Puerta secreta descubierta y abierta como **casilla** (mapas antiguos) |
| `1`…`9` | Suelo de la sala 1…9 |
| `A`…`Z` | Suelo de la sala 10…35 (`A`=10, `B`=11, `C`=12, `E`=14…) |

Ojo: `S`, `P` y `X` son símbolos especiales, no letras de sala. `D` **sí**
es la sala 13. La `O` mayúscula es la sala 24; la `o` minúscula es un foso
abierto (ver abajo).

### 2.1 Trampas y fosos

| Símbolo | Qué coloca | Comportamiento |
|---|---|---|
| `^` | Trampa de lanza oculta | 1 dado de combate al entrar; si sale calavera, 1 PC y fin del turno; la trampa desaparece |
| `@` | Bloque movedizo oculto | 3 dados de combate; 1 PC por calavera; la casilla queda bloqueada para siempre; el héroe debe salir |
| `!` | Hacha oscilante | 2 dados; 1 PC por calavera; desaparece siempre |
| `=` | Cuchilla oscilante | Como el hacha y además alcanza a los héroes ortogonalmente adyacentes |
| `~` | Pozo de ácido | 2 PC y fin del turno; permanece como un foso; se puede saltar |
| `%` | **Bloque movedizo especial** (misión 13) | Tira 1 dado rojo; 4-6 = 1 PC (con Yelmo solo 6); no bloquea el paso |
| `P` | **Foso oculto** | Al entrar, el héroe cae: 1 PC y fin del turno; el foso permanece para siempre. Se puede saltar si se ha descubierto |
| `0` | Foso ya descubierto, **sin identificar** | Se dibuja como casilla sospechosa (`?`); sigue siendo un foso activo |
| `o` | Foso **abierto/identificado** | Se dibuja directamente con la imagen de foso; sigue siendo un foso activo |

- Las trampas y fosos empiezan **ocultos** (`^`, `@`, `!`, `=`, `~`, `P`).
  Buscar Trampas los marca como sospechosos; al activarse se identifican.
- `P` es la forma normal de poner una **trampa de foso** en el mapa.
  Ejemplo de pasillo con un foso oculto:

```text
[TILES]
##########
#....P...#
##########
```

- `0` sirve si el plano ya muestra el foso como descubierto pero no quieres
  revelar de qué tipo es. `o` sirve si el plano lo muestra abierto y quieres
  que se vea la imagen de foso desde el principio.
- Un foso no se desactiva; los monstruos lo saltan siempre.

### 2.1.1 Trampas y fosos dentro de una sala

Si la trampa está **dentro de una habitación**, sustituye en esa casilla el
número/letra de la sala por el símbolo de la trampa. El resto de la sala sigue
marcada con su número/letra:

```text
#######
#11111#
#11^11#
#11111#
#######
```

El `^` de `(3,2)` es una trampa de lanza que pertenece a la **sala 1**: el
parser le asigna la sala porque todas sus casillas transitables vecinas son de
la sala 1. Lo mismo vale para `P`, `0`, `o`, `@`, `!`, `=` y `~`.

Matiz importante: si la trampa queda justo en el **borde** de la sala, junto a
un pasillo u otra sala, puede quedarse como pasillo (sala 0) para no cortar la
comunicación ni la línea de visión. En ese caso, colócala una casilla más
adentro o usa una trampa de mobiliario (`Furniture ..., Trampa:daño`).

Las trampas de cofre/mueble no van en `[TILES]`: se ponen en la línea
`Furniture` con `Trampa:daño`, por ejemplo
`Furniture, 3, 14, 1, Cofre, C, 1, 1, false, Aguja envenenada:1`.

### 2.2 Salas

Las salas se construyen con dígitos o letras en el suelo:

```text
#########
#1111####
#1111####
#1111####
#.......#
#########
```

- La sala 1 ocupa las celdas marcadas con `1`.
- La sala 10 se marca con `A`, la 11 con `B`, etc.
- El pasillo es la sala 0 y se marca con `.` (no necesita carácter de sala).
- En `[ENTITIES]`, `[STAIRS]`, `Furniture` y los tesoros la sala se escribe
  **con número**: si en `[TILES]` usas `B`, en la entidad pones `11`.

Para **22 salas + pasillo** no necesitas 23 símbolos: con los dígitos `1`–`9`
y las letras `A`–`M` tienes las 22 salas, y el pasillo es `.`:

| Sala | Carácter | Sala | Carácter | Sala | Carácter |
|---:|---|---:|---|---:|---|
| 1 | `1` | 9 | `9` | 17 | `H` |
| 2 | `2` | 10 | `A` | 18 | `I` |
| 3 | `3` | 11 | `B` | 19 | `J` |
| 4 | `4` | 12 | `C` | 20 | `K` |
| 5 | `5` | 13 | `D` | 21 | `L` |
| 6 | `6` | 14 | `E` | 22 | `M` |
| 7 | `7` | 15 | `F` | pasillo | `.` |
| 8 | `8` | 16 | `G` | | |

`D` **es la sala 13**; las puertas de casilla de los mapas antiguos son `+`
(cerrada) y `-` (abierta). Los símbolos `S` (puerta secreta), `P` (foso) y `X`
(bloqueo) siguen reservados, pero no te hacen falta para las salas 1–22.

El pasillo **sí es la sala 0**, pero en `[TILES]` se dibuja con `.` (o espacio):
el carácter `0` está reservado para un **foso descubierto** (sin identificar).
En `[ENTITIES]`, `Furniture`, `[STAIRS]` y tesoros, la sala del pasillo se
escribe como `0`.

## 3. `[ENTITIES]`: héroes, monstruos, muebles y tesoros

Cada línea es un registro separado por comas. Los espacios después de las
comas son opcionales. `-` significa “sin arma”, “sin hechizos” o “sin valor”.

### 3.1 Héroes

```text
Hero, x, y, sala, raza, clase, arma[, hechizos]
```

Ejemplos:

```text
Hero, 2, 15, 8, Human, Barbarian, broad_sword
Hero, 3, 15, 8, Elf, Elf, short_sword
Hero, 4, 15, 8, Human, Mage, dagger
```

- Razas habituales: `Human`, `Dwarf`, `Elf`.
- Clases: `Barbarian`, `Dwarf`, `Elf`, `Mage`, `Knight`, `Rogue`, `Monk`,
  `Bard`, `Druid`, `Warlock`, `Berserker`, `Explorer`…
- El arma puede ser `-` o un nombre como `broad_sword`, `short_sword`,
  `long_sword`, `battle_axe`, `bow`, `crossbow`, `staff`, `wand`, `dagger`.
- Los hechizos opcionales se separan con `;` o `|` y usan nombres del catálogo
  (`Bola de Fuego`, `Dormir`, etc.). Normalmente no hace falta ponerlos: la
  clase del héroe ya trae los suyos.
- Los héroes deben empezar sobre una casilla de suelo o escalera, nunca sobre
  un muro o `X`.

### 3.2 Monstruos

```text
Enemy, x, y, sala, raza, clase, arma[, hechizos[, ataque]][, overrides...]
```

Ejemplos:

```text
Enemy, 10, 4, 6, Goblin, Minion, -
Enemy, 12, 9, 7, Orc, Warrior, -
Enemy, 15, 8, 4, Mummy, Warrior, -
Enemy, 11, 17, 4, Orc, Warrior, -, -, nombre=Grak
```

- Razas soportadas (lista viva en `src/entity/enemy/enemy.rs`): `Goblin`,
  `Orc`, `Abomination`, `Skeleton`, `Zombie`, `Mummy`, `TerrorWarrior`,
  `ChaosWarrior`, `ChaosSorcerer`, `Gargoyle`, `Fimir`, `OgreWarrior`,
  `OgreChampion`, `OgreCommander`, `OgreLord`, `GoblinArcher`, `OrcArcher`…
  Usa el nombre en inglés del catálogo.
- Clases habituales: `Minion`, `Warrior`, `Mage`, `Archer`.
- El arma puede ser `-` (los monstruos suelen atacar con su habilidad natural).
- El ataque posicional (tercer campo opcional tras el arma) sobrescribe los
  dados de ataque. Es más claro usar `ataque=`.
- Overrides de jefe, al final de la línea:
  - `ataque=N`, `defensa=N`, `cuerpo=N`, `mente=N`, `mov=N`
  - `nombre=Nombre`
  - `terror=Hechizo1;Hechizo2` (Hechizos de Terror, con acentos oficiales;
    por ejemplo `terror=Miedo;Dormir;Tempestad` o `Huída Fugaz`)
  - `inmune_fuego=1` (inmune a hechizos de fuego)
  - `huida=x:y` (destino de Huida Fugaz; se usa `:` porque la coma separa
    campos)
  - `inerte=1` (gárgola-estatua: no actúa y es invulnerable hasta despertar)
  - `botin=azote` (suelta el Azote de Orcos al morir; también acepta
    `botin=espada_corta` etc.)
  - `solo_filo=1` (solo el Filo del Espíritu puede dañarlo; Señor de los Brujos)
- Ejemplo completo:

```text
Enemy, 2, 3, 1, ChaosSorcerer, Mage, -, -, ataque=2, defensa=5, cuerpo=3, mente=7, mov=8, nombre=Balur, inmune_fuego=1, terror=Bola en Llamas;Tormenta de Fuego;Tempestad;Invocar Orcos;Miedo;Huída Fugaz, huida=12:9
```

### 3.3 Muebles

```text
Furniture, x, y, sala, nombre, símbolo, ancho, alto[, bloquea_vision][, Trampa:daño][, giro=0|90|180|270]
```

- `nombre`: nombre visible y clave para el tamaño/arte (`Mesa`, `Cofre`,
  `Forja`, `Roca`, `Escalera corta`…).
- `símbolo`: una letra/carácter identificativo; no se dibuja en el tablero.
- `bloquea_vision`: `true`/`false` (opcional). Si se omite y el siguiente campo
  es una trampa, se interpreta como `false`.
- `Trampa:daño`: trampa de mobiliario, por ejemplo `Aguja envenenada:1`,
  `Gas tóxico:2` o `Cerradura explosiva:3`.
- `giro`: orientación manual en grados (0, 90, 180, 270).
- Ejemplos:

```text
Furniture, 7, 6, 5, Mesa, T, 3, 2, giro=0
Furniture, 11, 6, 3, Cofre, C, 1, 1, giro=180
Furniture, 3, 14, 1, Cofre, C, 1, 1, false, Aguja envenenada:1, giro=180
Furniture, 5, 10, 4, Forja, F, 3, 1, giro=0
Furniture, 8, 12, 0, Roca, R, 1, 1
```

Tamaños canónicos (`src/map/map.rs`, `furniture_size`):

| Nombre | Tamaño |
|---|---|
| `Mesa` | 3×2 |
| `Altar` | 2×3 |
| `Cofre` | 1×1 |
| `Sarcófago` / `Tumba` / `Ataúd` | 3×2 |
| `Trono` | 1×1 |
| `Trono grande` | 2×1 |
| `Chimenea` / `Hoguera` | 3×1 |
| `Armario` / `Estante` / `Librería` | 3×1 |
| `Potro` | 3×2 |
| `Armero` | 3×1 |
| `Prisión arcana` | 3×2 |
| `Banco del alquimista` | 3×2 |
| `Forja` | 3×1 |
| `Roca` / `Piedra` / `Escombros` | 1×1 |
| `Borde` / `Acantilado` | 8×1 |
| `Escalera corta` | 3×1 |
| `Escalera larga` | 5×1 |
| `Tumba real` | 1×3 |

El parser acepta el tamaño rotado (por ejemplo, una mesa `2×3`) y conserva el
que hayas escrito. Si el nombre no está en la tabla, se usa el ancho/alto de la
línea; si no hay arte, se dibuja un bloque neutro.

### 3.4 Tesoros especiales, pergaminos y armas

```text
Treasure, sala, etiqueta, oro[, poción]
Scroll,   sala, etiqueta, hechizo
Weapon,   sala, etiqueta, arma
Armor,    sala, etiqueta, id
Artifact, sala, etiqueta, id
Wandering, Raza[, Raza...]
```

- `Treasure` se reclama al **buscar tesoros** en esa sala. `oro` puede ser 0
  (cofre vacío). La poción es opcional y debe existir en el catálogo
  (`Poción curativa`, etc.).
- `Scroll` guarda un pergamino de un solo uso; el hechizo debe existir.
- `Weapon` guarda un arma; se equipa con las restricciones de clase.
- `Armor` guarda una pieza de armadura/artefacto; el héroe la recibe en
  `armor_items`. Ids disponibles: `helmet`, `shield`, `mail`, `bracers`,
  `plate`, `borin` (Armadura de Borin). Respeta las restricciones de clase
  (el Mago no puede llevar Borin; el Druida no lleva armaduras de metal).
- `Artifact` guarda un artefacto. Ids: `retorno` (Anillo del Retorno: con `Y`,
  los héroes visibles vuelven al inicio y se consume), `estrella` (Estrella
  de Occidente: objeto de misión) y `hechizos` (Anillo de Hechizos). Requiere
  que la sala esté limpia de monstruos para encontrarlo.
- `Wandering` define la tabla de monstruos errantes de la misión.
- Varios tesoros en la misma sala se reclaman en orden.

```text
Treasure, 3, Cofre D, 84
Treasure, 6, Cofre E, 120, Poción curativa
Scroll, 3, Altar, Bola de Fuego
Weapon, 4, Armero, Espada larga
Armor, 4, Armero B, borin
Artifact, 10, Anillo del Retorno, retorno
Wandering, Orco, Momia
```

La Armadura de Borin se pone así en la sala del Armero:

```text
Furniture, 25, 15, 4, Armero, A, 1, 3, giro=180
Armor, 4, Armero B, borin
```

El primer héroe que busque tesoros en esa sala la recibe (si su clase puede
usarla); sale en el aviso “¡Armadura encontrada: Armadura de Borin!”.

## 4. `[STAIRS]`: escaleras

```text
x, y, sala
```

- Marca la casilla como escalera. Puede haber varias.
- Las casillas de escalera contiguas se agrupan para dibujar una sola imagen:
  - 2×2 → escalera normal
  - 3×1 → escalera corta
  - 5×1 → escalera larga
  - 2×1 → escalera ancha
- La escalera es la salida de la misión y el punto de inicio habitual.
- Si quieres una escalera **decorativa** que no cuente como salida, usa un
  `Furniture` `Escalera corta` o `Escalera larga` en vez de `[STAIRS]`.

Ejemplo:

```text
[STAIRS]
2, 17, 2
3, 17, 2
2, 18, 2
3, 18, 2
```

## 5. `[DOORS]`: puertas de borde

```text
x, y, E|S[, secreta]
```

- El modelo moderno pone las puertas en el **borde** entre dos casillas, no en
  una casilla de puerta.
- `E`: borde Este de `(x,y)`, entre `(x,y)` y `(x+1,y)`.
- `S`: borde Sur de `(x,y)`, entre `(x,y)` y `(x,y+1)`.
- `secreta` (opcional): puerta secreta; hay que buscarla para descubrirla.
- Si el mapa tiene sección `[DOORS]`, los bordes entre salas distintas son
  muros automáticamente; las puertas son los únicos pasos.
- Una puerta cerrada bloquea visión y paso. Al andar hacia ella se abre.

Ejemplos:

```text
[DOORS]
10, 10, E
10, 10, S
12, 7, S, secreta
```

- Puerta entre `(10,10)` y `(11,10)`: `10, 10, E`.
- Puerta entre `(10,10)` y `(10,11)`: `10, 10, S`.
- Puerta entre `(11,10)` y `(10,10)` también se puede escribir como
  `10, 10, E` (la puerta pertenece al borde).

## 6. Extensiones: teletransporte y oro de la mina

### `[TELEPORT]`

```text
número, x, y
```

- Para misiones con puertas mágicas (Misión 10 del juego base).
- `número` es 2–12; `2/12` comparte casilla.
- Al cruzar una puerta, el héroe se detiene y tira 2 dados rojos; aparece en la
  casilla con ese número.

```text
[TELEPORT]
2/12, 5, 15
3, 10, 3
7, 16, 10
10, 24, 12
```

### `[MINE_GOLD]`

```text
sala, cantidad
```

- Oro maldito que se coge al entrar en esa sala (Misión 10).
- Mientras se lleva, el héroe no ataca ni defiende; con `G` lo suelta y
  desaparece.

```text
[MINE_GOLD]
8, 5000
```

### `[NO_SHOP]`

```text
[NO_SHOP]
```

- Marca la misión como «sin tienda»: al completarla se pasa directamente a la
  siguiente, sin abrir la Armería.
- Es una sección sin líneas; el motor la lee del propio mapa, así que cualquier
  campaña o expansión futura puede usarla.
- No impide la ventana de grupo (`P`), que solo intercambia objetos y oro.

## 7. Ejemplo completo

```text
# Misión de ejemplo
[MISSION]
Una sala con un cofre, un orco, una trampa de lanza y un foso.

[TILES]
#########
#1111####
#1111####
#1111####
#.^...P.#
#########

[ENTITIES]
Hero, 1, 1, 1, Human, Barbarian, broad_sword
Enemy, 2, 2, 1, Orc, Warrior, -
Furniture, 3, 1, 1, Cofre, C, 1, 1, giro=0
Treasure, 1, Cofre, 50
Wandering, Orco

[STAIRS]
1, 3, 1

[DOORS]
4, 3, S
```

En este ejemplo:
- La sala 1 está en las columnas 1–4 y filas 1–3.
- La puerta `4, 3, S` conecta la sala 1 con el pasillo de la fila 4.
- `^` es una trampa de lanza oculta en el pasillo.
- `P` es un foso oculto en el pasillo.
- El héroe empieza en `(1,1)` y la escalera está en `(1,3)`.

## 8. Errores frecuentes

| Error | Causa / solución |
|---|---|
| `Línea N con ancho incorrecto` | Todas las filas de `[TILES]` deben medir lo mismo |
| `Sala inválida: 'A'` | En entidades/muebles/escaleras/tesoros la sala va en número: `A` = 10 |
| `Enemy ... declara sala X pero el tile pertenece a la sala Y` | La casilla no está marcada con el número/letra de esa sala |
| `entidad en (x,y) está sobre un muro` | No pongas héroes/monstruos/muebles sobre `#` o `X` |
| `Hechizo desconocido` | Usa el nombre exacto del catálogo (con acentos) |
| `Override desconocido` | Revisa `ataque=`, `defensa=`, `cuerpo=`, `mente=`, `mov=`, `nombre=`, `terror=`, `inmune_fuego=`, `huida=` |
| `No hay héroes definidos` | Añade al menos un `Hero` en `[ENTITIES]` |
| La puerta no conecta | Revisa si es `E` (Este) o `S` (Sur) y las coordenadas de la casilla de la izquierda/arriba |

## 9. Comprobación rápida

- `cargo test --test official` valida que las misiones base parsean.
- `cargo build --all-targets` debe quedar sin warnings.
- Si añades una misión nueva, crea un test que haga `Map::load("maps/...")` y
  compruebe entidades, muebles y puertas.
- Herramientas útiles: `tools/rebuild_map.py`, `tools/compare_book.py`,
  `tools/grid_overlay.py` y `tools/map_to_png.py`.

## 8. Añadir una campaña o expansión nueva

El menú descubre las campañas por carpetas; no hay que tocar el código de la
interfaz:

1. Crea `maps/<clave>/mision01.txt`, `mision02.txt`… (mismo formato que las
   misiones actuales).
2. La carpeta aparecerá sola en **Campañas** y en **Misiones**. El jugador
   elige la misión por la que empezar y el motor construye la lista completa
   de esa carpeta.
3. Los **perfiles de grupo**, el **oro unificado**, la **ventana de grupo
   (`P`)**, los **autoguardados** y `[NO_SHOP]` funcionan sin cambios: el
   perfil guarda la lista de misiones y la recupera tal cual.
4. Si quieres un nombre bonito para la campaña en los menús, añade su clave a
   `campaign_label` en `src/game/profile.rs` (las campañas conocidas ya están:
   `base`, `ltdk`, `trowl`, `ttp`, `tsqt`, `toh`; el resto se muestra como
   «Campaña «clave»»).
5. Los héroes nuevos se añaden en `HERO_ARCHETYPES`; el selector de héroes y
   la ventana de grupo los usan automáticamente, igual que sus habilidades.

## 9. Héroes con elección de magia

- `WarriorPriest` (Sacerdote Guerrero): al empezar cada misión elige 3 de las
  7 Plegarias. Su arma inicial es el Martillo de Guerra, contundente.
- `Elfo` (clase `Elfo`; los mapas antiguos con `Elf` se normalizan a `Elfo`):
  elige un grupo elemental (Fuego/Agua/Tierra/Aire) o el grupo élfico. Si elige
  un elemento, el `Mage` recibe automáticamente los otros 3 grupos; si no hay
  Elfo o elige élfico, el `Mage` elige 3 de los 4 grupos elementales.
- La elección se guarda en la partida/perfil: al reanudar no se repite. En la
  siguiente misión se vuelve a elegir.

## 10. Objetivo de misión y opciones

- `[OBJECTIVE]` (o `[OBJETIVO]`) define el texto del objetivo que aparece
  siempre en el tablero. Ejemplo:

```text
[OBJECTIVE]
Derrota al Señor de los Brujos con el Filo del Espíritu.
```

- En el editor, `N` activa/desactiva `[NO_SHOP]`.
- Las puertas de borde normales y secretas se pintan con `[`, `]`, `;` y `'`.
- `F3` abre opciones de sesión: mazo de eventos, velocidad de Zargon y alto
  contraste. Se guardan en `settings.json`.
- `E` abre la ficha de personaje; `X` permite tirar objetos.

## 11. Trampillas, túneles de hielo y salida

### `[TRAPDOOR]`

```text
[TRAPDOOR]
2, 1, 4, 1
```

Dos casillas de suelo enlazadas. Al pisar una se tira 1 Dado de Combate:
con Escudo Negro se esquiva; si no, se cae a la otra, se pierde 1 PC y termina
el movimiento. Para trepar y salir se tira otro dado: Escudo Negro = sale.

### `[TUNNEL]`

```text
[TUNNEL]
10, 14, 22, 14
```

Túnel de hielo: traslado instantáneo, sin daño y sin terminar el movimiento.
Si la casilla de destino está ocupada, el ocupante se mueve a una adyacente.

### `[EXIT]`

```text
[EXIT]
14, 19
```

Marca la casilla de salida. La misión se gana cuando **todos los héroes vivos**
están en ella. La salida se dibuja con un anillo dorado y el texto «SALIDA».
Puede compartirse la casilla de salida aunque no sea escalera ni foso.

### `[LABEL]`

```text
[LABEL]
1, 1, A
26, 5, B
24, 7, C
3, 14, D
```

Dibuja una letra de plano sobre la casilla indicada. Se usa para las letras
A/B/C/D del libro de misiones (trampas, salidas falsas, escaleras, etc.).
Son **solo para el mentor**: no se muestran a los jugadores salvo con `F2`.
También se acepta `[LETRA]`.

### `[ROOM_NOTE]`

```text
[ROOM_NOTE]
3, Los Guerreros del Terror son en realidad Armaduras Encantadas.
```

Muestra un **modal** la primera vez que se revela la sala indicada. El texto
puede llevar comas: solo se separa la sala del resto de la línea. También se
acepta `[NOTA_SALA]`. Se usa para las notas públicas del libro que el jugador
debe leer en voz alta, no para las letras privadas de Zargon.

### Ejemplo completo

```text
[TRAPDOOR]
2, 1, 4, 1

[TUNNEL]
10, 14, 22, 14

[EXIT]
14, 19

[ROOM_NOTE]
3, Los Guerreros del Terror son en realidad Armaduras Encantadas.
```
