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

[OBJECTIVE]
Objetivo visible en el tablero.

[NOTES]
Notas de la misión (se muestran en Diario → Notas).

[TILES]
...tablero...

[ENTITIES]
...héroes, monstruos, muebles, tesoros y errantes...

[STAIRS]
...escaleras...

[DOORS]
...puertas de borde...

[LOCK]
...puertas con llave...

[EFFECT]
...efectos declarativos de misión...

[TELEPORT]
...casillas numeradas de puertas mágicas (Misión 10)...

[PORTAL]
...portales A → B de un solo sentido...

[MINE_GOLD]
...oro maldito de la mina...

[ENTRY]
...casillas de entrada fuera del tablero...

[WATER]
...reglas de inmersión, respiración y orbes...

[DARKNESS]
...oscuridad mágica o visión limitada...

[BLACK_MARKET]
...habilita el Mercado Negro entre misiones...

[DISGUISE]
...fichas de disfraz y errantes alternativos...

[REPUTATION]
...fichas de reputación iniciales...
```

- `[TILES]` es obligatoria.
- Al entrar en **Editor de Misiones** se abre una pantalla de submenú con el
  mismo estilo que el menú principal: tarjetas grandes con **Crear campaña**,
  **Crear misión** y **Editar misión**, panel de detalle a la derecha y
  teclas 1/2/3, ↑↓ + Enter o clic.
  Crear campaña abre el editor de campaña (`maps/<nombre>/campana.txt` +
  misiones `misionNN.txt` dentro, con N para añadir misiones); crear misión
  prepara una misión suelta en `maps/<nombre>.txt`; editar misión
  abre un navegador de carpetas dentro de `maps/` (primero las carpetas y
  luego las misiones sueltas de la raíz). `Enter`/clic abre una carpeta o
  carga una misión; `←`/`Esc`/`Retroceso` o la fila `..` suben de carpeta.
  Dentro de cada carpeta mantener pulsado ↑/↓ desplaza rápido. `Supr` sobre una
  misión seleccionada pide confirmación: un segundo `Supr` borra ese archivo y
  `Esc` cancela. Las carpetas no se borran completas: hay que entrar en ellas
  y borrar sus misiones una a una. `F9` (o `L` fuera del campo de nombre)
  reabre el submenú. `Esc` desde el submenú o `F10` en cualquier pantalla del
  editor vuelven al menú principal del juego. `C`
  carga el tablero común y `F` la plantilla de First Light; `O` coloca
  superposiciones (lava, agua, niebla...) que no bloquean el paso; `E` marca
  una casilla de entrada exterior y `B` alterna guardar con `[BASE]` + máscara
  o con `[TILES]` completo.
- Debe haber al menos un `Hero` en `[ENTITIES]`.
- Las líneas que empiezan por `#` dentro de `[TILES]` son muros; no son
  comentarios dentro de `[ENTITIES]` (allí `#` inicia un comentario de línea).
- Todos los mapas de la campaña usan un tablero de **28×21** con un borde de
  roca de una casilla: el área jugable real es 26×19. Las coordenadas son
  `x` (columna) e `y` (fila), empezando en `(0,0)` arriba a la izquierda.
- Todas las filas de `[TILES]` deben tener el mismo ancho.

### 1.1 `[BASE]`: tablero común y máscara

Las misiones actuales comparten el tablero estándar. En vez de repetir todas
las paredes, pueden declarar la plantilla común y escribir solo la máscara:

```text
[BASE]
../templates/board.txt

[TILES]
############################
#..........#################
#..::::....#################
############################
```

- `#` desactiva la casilla: pared o zona no usada.
- `:` copia la casilla de la plantilla (suelo, sala o pasillo).
- Cualquier otro símbolo sobrescribe la plantilla: `^`, `P`, `<`, un número
  de sala, etc.

La plantilla común está en `maps/templates/board.txt`. First Light tendrá su
propia plantilla. Si una misión no lleva `[BASE]`, su `[TILES]` se interpreta
como tablero completo, igual que antes.

Las 133 misiones actuales usan ya los IDs de sala canónicos de la plantilla.
El diagnóstico `room_alignment_report` muestra las pocas casillas de borde que
cada plano mantiene como override respecto al tablero común.

### 1.2 `[WATER]`, `[DARKNESS]` y reglas de misión

```text
[WATER]
inmersion = total|salas
salas = 8;11
respiracion = magica|orbes
apnea = 7
dano_mente = si
movimiento = si
chimenea = 12

[DARKNESS]
radio = 3
ambito = salas
ataque = 2,1
magica = si

[BLACK_MARKET]
[DISGUISE]
[REPUTATION]
1
```

- `[WATER]` aplica las reglas de agua (respiración mágica o con Orbe de
  Respiración Acuática, apnea, daño que va a Mente, +1 Dado Rojo de
  movimiento y chimenea azul que restaura Mente una vez por Héroe).
- `[DARKNESS]` admite además `zonas = x,y; x,y` para aplicar la niebla solo a
  salas y pasillos concretos (cada punto es una casilla de la sala o del tramo
  de pasillo que se oscurece). En el editor, la tarjeta **Oscuridad** permite
  elegir «Elegir áreas en el mapa» y activar/desactivar cada sala o pasillo
  haciendo clic sobre él.
- `[DARKNESS]` con `radio = N` limita la línea de visión a N casillas
  (distancia Chebyshev); también corta ataques a distancia, hechizos y líneas
  de visión que superen ese radio. Con `ataque = 2,1` (o `magica = si`) el
  primer ataque de cada Héroe sufre -2 dados, el segundo -1 y después ataca
  normal. `ambito = salas|pasillos|ambos` indica dónde se aplica (por defecto
  `ambos`); también se admite `salas = 1;2` para limitarlo a salas concretas
  (0 = pasillos). En el editor aparece como la tarjeta **Oscuridad (DARKNESS)**
  al principio de la lista de **Efectos**; al seleccionarla se eligen con clic
  el radio (casillas desde el héroe) y el ámbito (salas y pasillos / solo salas
  / solo pasillos).
- `[BLACK_MARKET]` y `[DISGUISE]` son banderas sin líneas. En mapas con
  `[DISGUISE]`, `WanderingSinDisfraz, Raza` define el errante que aparece
  cuando el grupo no lleva disfraz.
- `[REPUTATION]` recibe un número (`1`, `inicial = 1` o `tokens = 1`) y los
  efectos pueden usar `reputacion:N`, `gastar_reputacion:N` y `gastar_oro:N`.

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

### 2.1.1 Bis `[TRAPS]`: trampas con sala explícita

Las trampas de casilla también se pueden declarar en la sección `[TRAPS]`
(alias `[TRAMPAS]`) con `x, y, tipo[, descubierta][, identificada][, inactiva]`:

```text
[TRAPS]
5, 10, foso
6, 10, lanza
```

Tipos: `foso`/`pit`, `lanza`/`spear`, `bloque`/`bloque_movil`/`escombros`,
`hacha`/`swinging_axe`, `pendulo`/`pendulum`/`cuchilla` (activador dorado del
Péndulo Cortante), `pendulo_zona`/`pendulum_area` (zona plateada), `acido`/`acid`,
`enredadera`/`vine`, `estalactita`/`stalactite`,
`arenas`/`arena_movediza`/`quicksand`, `desliz`/`deslizamiento`/`resbalon`
y `errante`/`wandering`/`wandering_monster`. La trampa de Monstruo Errante es
indetectable (no se revela al buscar trampas ni con Visión) y al pisarla
aparece un monstruo errante. La casilla del `[TILES]` se deja como `:` (copia de la
plantilla), de modo que la trampa conserva la sala del tablero común; es útil
para trampas en el umbral de una sala o junto a una puerta, donde la herencia
automática de sala de `^`/`P` no puede deducirla. Si la casilla es de pasillo
(`.`), la trampa queda en pasillo.

- Cualquier trampa acepta el indicador `indetectable`: no la revela Buscar
  Trampas ni la Visión.
- Las **arenas movedizas** (`arenas` o símbolo `q`) hacen tirar 1 Dado de
  Combate al entrar: Escudo Negro = salto con éxito; cualquier otra cara =
  el Héroe se hunde, descarta dos objetos y termina el turno.
- La **trampa de deslizamiento** lleva el destino tras el tipo:
  `x, y, desliz, destino_x, destino_y[, indetectable]` (o símbolo `l` sin
  destino). Arrastra al Héroe hasta el destino o la última casilla libre
  anterior; termina el movimiento pero permite realizar la acción. Si choca
  con otra figura, se tiran 2 dados de combate.
- `bloque`/`escombros` es el bloque que se derrumba: 3 dados de combate, la
  casilla queda bloqueada y el Héroe debe salir a una casilla libre adyacente.

### 2.1 Trampas y fosos

| Símbolo | Qué coloca | Comportamiento |
|---|---|---|
| `^` | Trampa de lanza oculta | 1 dado de combate al entrar; si sale calavera, 1 PC y fin del turno; la trampa desaparece |
| `@` | Bloque movedizo oculto | 3 dados de combate; 1 PC por calavera; la casilla queda bloqueada para siempre; el héroe debe salir |
| `!` | Hacha oscilante (El Horror Congelado) | 2 dados; 1 PC por calavera; desaparece siempre |
| `=` | Péndulo cortante: activador dorado | Al entrar un Héroe, Zargon tira 2 dados de Ataque; los Héroes en `=` y en las casillas `&` conectadas tiran Defensa como de costumbre. Se descubre buscando Trampas en la zona del activador |
| `&` | Péndulo cortante: zona plateada | No activa la trampa por sí sola; recibe las hojas cuando se activa el `=` conectado |
| `~` | Pozo de ácido | 2 PC y fin del turno; permanece como un foso; se puede saltar |
| `%` | **Bloque movedizo especial** (misión 13) | Tira 1 dado rojo; 4-6 = 1 PC (con Yelmo solo 6); no bloquea el paso |
| `P` | **Foso oculto** | Al entrar, el héroe cae: 1 PC y fin del turno; el foso permanece para siempre. Se puede saltar si se ha descubierto |
| `0` | Foso ya descubierto, **sin identificar** | Se dibuja como casilla sospechosa (`?`); sigue siendo un foso activo |
| `o` | Foso **abierto/identificado** | Se dibuja directamente con la imagen de foso; sigue siendo un foso activo |
| `q` | **Arenas movedizas** | Trampa de arenas movedizas (ver `[TRAPS]`) |
| `l` | **Deslizamiento** | Trampa de deslizamiento sin destino (ver `[TRAPS]`) |

- Las trampas y fosos empiezan **ocultos** (`^`, `@`, `!`, `=`, `&`, `~`, `P`).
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
- En el editor, la categoría **Salas** de la paleta de Pintar pinta un número
  de sala explícito (0 = pasillo, 1–35). Las salas contiguas con distinto
  número generan automáticamente la línea negra de separación, sin necesitar
  `[BASE]` ni una casilla de muro intermedia.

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

### 3.1.1 Aliados (`Ally`) y PNJ (`Npc`)

```text
Ally, x, y, sala, raza, clase[, arma[, hechizos]][, overrides...]
Npc,  x, y, sala, raza, clase[, arma[, hechizos]][, overrides...]
```

- `Ally`: personaje aliado combatiente o rescatable (Sir Ragnar en la misión 2
  base, Gothar, Vander, Alegraíz, el mercenario/Soldado Leal…). No cuenta como
  monstruo para `kill_all`, no es objetivo de los héroes y no actúa en el turno
  de Zargon. Conserva las estadísticas indicadas con los overrides (`ataque`,
  `defensa`, `cuerpo`, `mente`, `mov`, `nombre`); si no se indica `ataque`, es 0.
  Sir Ragnar usa la figura del Hechicero del Terror (`ChaosSorcerer`), con 2 PC,
  2 dados de defensa y ataque 0.
- `Npc`: PNJ no combatiente (informantes, mercaderes, proyecciones, cautivos
  sin ficha de combate). Se dibuja con anillo dorado, no ataca, no puede ser
  atacado por héroes ni monstruos, no actúa en el turno de Zargon y no cuenta
  como enemigo. Acepta los alias `NPC` y `PNJ`. Ejemplos:
  `Npc, 3, 6, 4, Human, Npc, -, -, nombre=Forastero encapuchado`.
- Un personaje que es enemigo de verdad (p. ej. Sir Ragnar traidor en *La Luna
  del Terror* o Gruzbella en su torneo) sigue siendo `Enemy`; no lo conviertas
  en `Ally`/`Npc` solo porque tenga nombre propio.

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
- `Specter` (Espectro) y `TerrorApparition` (Aparición del Terror) son
  **etéreos**: pueden moverse a través de héroes, paredes, muebles y figuras,
  pero cada paso debe estar en una zona descubierta y el movimiento debe
  terminar en una casilla libre y transitable (no muro, mueble sólido ni
  casilla ocupada). Además, los Héroes les aciertan con **escudos negros** en
  lugar de calaveras salvo con ataques de artefactos o hechizos, y los
  Espectros conocen `Canalizar el Terror` a voluntad (cada turno).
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
  - `artefacto=id;Capa...` (suelta esos artefactos en la pila de botín al
    morir; los ids válidos son los de `is_known_artifact`, p. ej.
    `artefacto=capa_mago`).
  - `solo_filo=1` (solo el Filo del Espíritu puede dañarlo; Señor de los Brujos)
  - `permite_fuego=1` / `permite_daga=1` (con `solo_filo=1`: permite además Fuego
    de la Ira / Bola de Fuego y la Daga Mágica Arrojadiza, como en trowl M10)
  - `fases=Nombre:mov/atk/def/cuerpo/mente;Nombre2:...` (fases de jefe como
    Gruzbella; al caer a 0 Cuerpo pasa a la siguiente con sus características)
  - `romper=1`, `resistir=1`, `desviar=1` (habilidades de Gruzbella, una vez
    cada una: terminar un hechizo activo, ignorar el daño de un ataque y
    redirigir un ataque a un Héroe en 10 casillas)
- Ejemplo completo:

```text
Enemy, 2, 3, 1, ChaosSorcerer, Mage, -, -, ataque=2, defensa=5, cuerpo=3, mente=7, mov=8, nombre=Balur, inmune_fuego=1, terror=Bola en Llamas;Tormenta de Fuego;Tempestad;Invocar Orcos;Miedo;Huída Fugaz, huida=12:9
```

### 3.3 Muebles y objetos de mapa

Hay dos formatos. El antiguo sigue funcionando:

```text
Furniture, x, y, sala, nombre, símbolo, ancho, alto[, bloquea_vision][, Trampa:daño][, giro=0|90|180|270]
```

El formato nuevo no necesita símbolo y separa muebles de superposiciones:

```text
[OBJECTS]
Furniture, x, y, sala, nombre, ancho, alto[, opciones]
Overlay,   x, y, sala, nombre, ancho, alto[, opciones]
```

Opciones: `bloquea=si|no`, `vision=si|no`, `giro=0|90|180|270`,
`tamano=ANCHOxALTO` y `trampa=Nombre:daño`. `tamano` fija las dimensiones
exactas del objeto y evita que se aplique el tamaño canónico por nombre (por
ejemplo, un `Estante de armas` de una sola casilla dibujado así en un plano).
Un `Furniture` bloquea el paso por defecto; un `Overlay`
(lava, agua, niebla, telaraña...) no lo bloquea. `vision=si` hace que el objeto
corte la línea de visión. Los objetos altos (`Librería`, `Estantería`,
`Armario`, `Columna`, `Estatua`, `Pino`, `Árbol`, `Chimenea`, `Forja`,
`Prisión arcana`, `Muro de...`) bloquean visión por defecto aunque no se
indique. Los árboles (`Pino`, `Pino grande`, `Pino nórdico`,
`Pino nórdico grande`), las estatuas y las columnas son muebles sólidos:
bloquean el paso y la visión.

```text
[OBJECTS]
Furniture, 4, 2, 1, Mesa, 3, 2, giro=0
Overlay, 10, 5, 2, Lava, 2, 1, bloquea=no
Overlay, 14, 7, 0, Niebla, 4, 3, bloquea=no, vision=si
```

- `nombre`: nombre visible y clave para el tamaño/arte (`Mesa`, `Cofre`,
  `Forja`, `Roca`, `Escalera corta`…). En la paleta del editor, **Abrojos** y
  **Cuchillas giratorias** aparecen dentro de **Trampas** aunque se sigan
  guardando como `Overlay` para conservar su mecánica de terreno.
- `símbolo`: una letra/carácter identificativo; no se dibuja en el tablero.
  En `[OBJECTS]` se deriva del nombre y no hace falta escribirlo.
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
| `Cofre` | 1×1 |
| `Sarcófago` / `Tumba` / `Ataúd` | 3×2 |
| `Trono` | 1×1 |
| `Trono grande` | 2×1 |
| `Chimenea` / `Fogata` | 3×1 |
| `Hoguera` | 2×2 |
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
  (cofre vacío). El quinto campo es opcional: una poción del catálogo
  (`Poción curativa`, etc.) o `Alquimia`/`Poción al azar` para robar una
  Poción al azar del mazo de Alquimia.
- `Reagent` entrega un Reactivo (`flor_misteriosa`, `planta_sagrada`,
  `ingrediente_desconocido`).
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
- `Equipment` guarda equipo especial de expansión (p. ej. `abrojos`). La
  cantidad opcional multiplica las unidades; se puede escribir `Equipo` como
  alias.
- `Wandering` define la tabla de monstruos errantes de la misión.
- `WanderingSinDisfraz, Raza` (en mapas con `[DISGUISE]`) define el errante
  alternativo cuando el grupo no lleva las Fichas de Disfraz puestas.
- Varios tesoros en la misma sala se reclaman en orden.

```text
Treasure, 3, Cofre D, 84
Treasure, 6, Cofre E, 120, Poción curativa
Scroll, 3, Altar, Bola de Fuego
Weapon, 4, Armero, Espada larga
Armor, 4, Armero B, borin
Artifact, 10, Anillo del Retorno, retorno
Artifact, 14, Relicario, relicario_sigmar
Equipment, 21, Abrojos del cofre, abrojos
Equipment, 14, Pila de la estatua, holy_water
Equipment, 12, Zurrón del monje, sales_estimulantes
Reagent, 8, Alijo del alquimista, flor_misteriosa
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

### `[TILE_ROT]`: giros de casillas

Sección opcional para guardar la orientación visual de escaleras, trampas,
fosos, bloqueos o puertas de casilla:

```text
x, y, grados
```

Los grados son `90`, `180` o `270`. El editor escribe automáticamente esta
sección al girar con `R` una pieza o la vista previa de una brocha; las
escaleras 2×2 guardan el giro en sus cuatro casillas. Las casillas sin giro no
se escriben.

```text
[TILE_ROT]
2, 17, 90
3, 17, 90
2, 18, 90
3, 18, 90
```

## 5. `[DOORS]`: puertas de borde

```text
x, y, E|S[, secreta][, abierta][, doble][, entrada|salida|piedra|grande|enrejada]
```

- El modelo moderno pone las puertas en el **borde** entre dos casillas, no en
  una casilla de puerta.
- `E`: borde Este de `(x,y)`, entre `(x,y)` y `(x+1,y)`.
- `S`: borde Sur de `(x,y)`, entre `(x,y)` y `(x,y+1)`.
- `secreta` (opcional): puerta secreta; hay que buscarla para descubrirla.
- `abierta` (opcional): empieza abierta (atraviesa y deja ver).
- `doble` (opcional): puerta ancha de expansión; ocupa dos bordes contiguos
  en la misma pared (`x,y` y `x,y+1` si es `E`; `x,y` y `x+1,y` si es `S`).
  Se escriben las dos líneas, cada una con `doble` (el editor las genera así).
- Estilo visual opcional: `entrada` (`Door_in.png`), `salida`
  (`Door_out.png`), `piedra` (puertas de piedra de *La Horda del Ogro*,
  `Door_Stone.png`), `grande` (`Door_large.png`) o `enrejada`
  (`Grilled_door.png`). Sin token se usa la puerta normal (`Door.png`).
- Si el mapa tiene sección `[DOORS]`, los bordes entre salas distintas son
  muros automáticamente; las puertas son los únicos pasos.
- Una puerta cerrada bloquea visión y paso. Al andar hacia ella se abre.

Ejemplos:

```text
[DOORS]
10, 10, E
10, 10, S
12, 7, S, secreta
14, 8, E, piedra
20, 5, S, doble, grande
21, 5, S, doble, grande
```

- Puerta entre `(10,10)` y `(11,10)`: `10, 10, E`.
- Puerta entre `(10,10)` y `(10,11)`: `10, 10, S`.
- Puerta entre `(11,10)` y `(10,10)` también se puede escribir como
  `10, 10, E` (la puerta pertenece al borde).
- Puerta de piedra entre `(14,8)` y `(15,8)`: `14, 8, E, piedra`.
- Puerta doble grande en la pared sur de `(20,5)` y `(21,5)`: las dos líneas
  `20, 5, S, doble, grande` y `21, 5, S, doble, grande`.

### `[LOCK]`: puertas con llave

```text
[LOCK]
x, y, E|S, Llave de Cobre
```

Marca la puerta de borde `(x,y)` como cerrada con llave. El héroe debe llevar
ese objeto en `keys` para abrirla o atravesarla. Las llaves se obtienen al
buscar un tesoro cuya etiqueta contenga «Llave»:

```text
Treasure, 5, Llave de Cobre, 0
```

## 6. `[EFFECT]`: efectos declarativos de misión

Los efectos cubren las mecánicas que no se expresan solo con tiles: abrir una
puerta al encontrar una llave, invocar refuerzos al entrar en una sala, marcar
el objetivo al rescatar a alguien, etc. No es un lenguaje de scripting: el
catálogo de disparadores, condiciones y acciones es cerrado y lo valida el
parser.

### Formato

Cada efecto empieza con una línea `id = nombre`. Las claves siguientes se
aplican a ese efecto hasta el próximo `id =`. Los comentarios `#` y las líneas
en blanco se ignoran.

```text
[EFFECT]
id = abrir_trono
trigger = buscar_tesoro
sala = 5
requiere = llave:Llave de Cobre
requiere = flag:trono_visible
accion = mensaje:El trono se abre con un chirrido.
accion = flag:trono_abierto
accion = llave:Llave de Cristal
accion = oro:50
accion = abrir:14,7,E
```

- `id`: obligatorio y único. También identifica el efecto ya disparado.
- `trigger`/`disparador`: cuándo se evalúa (ver tabla).
- `sala`/`room`: filtra por sala. No vale con `inicio` ni con `turno_zargon`;
  en los demás es opcional (sin sala, cualquier sala).
- `requiere`/`requires`: condición. Se pueden poner varias; deben cumplirse
  todas.
- `accion`/`action`: acción. Se pueden poner varias; se ejecutan en orden.
- `repetir`/`repeat`: `si` permite que el efecto vuelva a dispararse. Por
  defecto cada efecto se ejecuta una sola vez por misión.
- `casilla`/`cell`: casilla objetivo `x, y` para `pisar_casilla` y
  `cerca_casilla`. Debe ser transitable y, si el efecto declara `sala`, estar
  dentro de esa sala.
- `radio`/`radius`: radio en casillas (distancia Manhattan) para
  `cerca_casilla`; debe ser mayor que 0.

### Disparadores

| Valor | Cuándo |
|---|---|
| `inicio` | Al empezar la misión, antes del primer turno. |
| `entrar_sala` | La primera vez que se revela una sala. |
| `buscar_tesoro` | Al registrar una habitación con Buscar Tesoros. |
| `matar` | Al morir un monstruo. |
| `buscar_trampas` | Al registrar trampas con la acción Buscar Trampas. |
| `fin_turno` | Al terminar el turno de un Héroe. |
| `turno_zargon` | Al empezar cada turno de Zargon. |
| `pisar_casilla` | Al pisar un Héroe la casilla `casilla = x, y` (también al teletransportarse a ella). |
| `cerca_casilla` | Al entrar un Héroe en el radio `radio = N` de `casilla = x, y` desde fuera; mientras permanece dentro no se repite, y si `repetir = si` vuelve a dispararse al salir y entrar de nuevo. |
| `usar_casilla` | Al usar/interactuar un Héroe con la casilla adyacente `casilla = x, y` (tecla `K`/acción Usar). Gasta la acción del Héroe; sirve para altares, estatuas y mecanismos con requisitos. |

```text
[EFFECT]
id = aviso_pasillo
trigger = pisar_casilla
casilla = 12, 7
accion = mensaje:El suelo cruje bajo tus pies.
accion = flag:paso_12_7
id = emboscada_cercana
trigger = cerca_casilla
casilla = 18, 5
radio = 2
accion = mensaje:Unos pasos se acercan desde la oscuridad.
accion = spawn:Orc,19,5,2
id = purificar_altar
trigger = usar_casilla
casilla = 14, 7
requiere = agua_bendita:1
accion = mensaje:El miasma se disipa entre llamas blancas.
accion = gastar_agua_bendita:1
accion = despejar:14,7
accion = artefacto:relicario_sigmar
```

El efecto `usar_casilla` puede apuntar a una casilla bloqueada (altar, miasma,
estatua); al ejecutarse `despejar:x,y` convierte muros/bloqueos en suelo y
hereda la sala mayoritaria de las casillas contiguas. Para que un mismo
efecto único se dispare al acercarse a **cualquiera de varias casillas**
(tumbas marcadas, por ejemplo), crea un efecto `cerca_casilla` por casilla con
`requiere = no_flag:nombre_flag` y añade `accion = flag:nombre_flag` en el
primero; así solo salta el primero que se acerque.

### Condiciones

| Valor | Se cumple si... |
|---|---|
| `llave:Nombre` / `objeto:Nombre` | El héroe que dispara lleva ese objeto en `keys`. |
| `flag:Nombre` | La bandera de misión está activa. |
| `no_flag:Nombre` | La bandera no está activa. |
| `oro:N` | El héroe que dispara lleva al menos `N` monedas. |
| `sin_monstruos` | No quedan monstruos vivos en la sala del disparador (o en todo el tablero si no hay sala). |
| `sin_enemigo:Nombre` | No queda ningún monstruo vivo cuyo nombre o raza coincida con `Nombre`. |
| `objetivo` | El objetivo de misión ya está marcado. |
| `enemigo:Nombre` | El monstruo muerto coincide con ese nombre o raza (solo con `matar`). |
| `reputacion:N` | El grupo tiene al menos `N` Fichas de Reputación. |
| `agua_bendita:N` / `holy_water:N` | El héroe que dispara lleva al menos `N` frascos de Agua Bendita. |

### Acciones

| Valor | Efecto |
|---|---|
| `mensaje:Texto` | Añade el texto al registro y lo muestra como **modal** cuando se activa el efecto. |
| `flag:Nombre` | Activa una bandera de misión. |
| `quitar_flag:Nombre` | Desactiva una bandera. |
| `llave:Nombre` / `objeto:Nombre` | Entrega una llave u objeto de misión al héroe que dispara. |
| `oro:N` | Entrega `N` monedas al héroe que dispara. |
| `curar:N` | Cura `N` puntos de Cuerpo al héroe que dispara. |
| `abrir:x,y,E\|S` | Abre la puerta de borde indicada (debe existir en `[DOORS]`). |
| `spawn:Raza,x,y,sala` | Invoca un monstruo en una casilla libre de esa sala. |
| `objetivo` | Marca el objetivo de misión como cumplido. |
| `teleport:x,y` | Traslada al héroe que dispara. |
| `revelar:sala` | Revela una sala entera (también se acepta `aparecer:sala`); sus efectos de entrada se disparan en cadena. En el editor se elige la sala haciendo clic en cualquier casilla de ella. |
| `paso:x,y,E\|S` | Abre un paso sin puerta en la pared entre dos salas (o entre sala y pasillo): el borde `(x,y)` en dirección `E` (entre `x` y `x+1`) o `S` (entre `y` y `y+1`). Ideal para que una sala revelada sea accesible sin puerta. En el editor se elige haciendo clic sobre la línea de pared. |
| `agua_bendita:N` | Entrega `N` frascos de Agua Bendita al héroe que dispara. |
| `gastar_agua_bendita:N` | Gasta `N` frascos de Agua Bendita del héroe. |
| `despejar:x,y` | Convierte un muro o bloqueo de `(x,y)` en suelo transitable (miasma, escombros). |
| `equipo:id[,N]` | Entrega `N` unidades de equipo especial (`holy_water`, `sales_estimulantes`, `abrojos`, ...). |

Notas de comportamiento:

- Las condiciones se evalúan antes de ejecutar las acciones, en el orden en
  que aparecen los efectos en el mapa.
- En `entrar_sala`, el héroe del contexto es el héroe activo. En
  `buscar_tesoro`, el que busca. En `matar`, el héroe que abatió al monstruo
  (aunque sea a distancia); si no consta, el primer héroe vivo de la sala y,
  en su defecto, cualquier héroe vivo. En `inicio` no hay héroe: las acciones
  que lo necesiten se omiten o avisan.
- Los PNJ con `rescatar=bandera` se liberan al estar
  ortogonalmente adyacentes a un Héroe; el rescate activa la bandera y dispara
  los efectos `entrar_sala` de la sala del PNJ con el Héroe rescatador.
- `objetivo` permite ganar con `[EXIT] requiere=objetivo` (o con la salida por
  escalera) aunque queden monstruos vivos.
- `revelar` puede encadenar efectos de entrada, pero el motor corta la cadena
  a las 32 salas para evitar bucles de contenido.
- Los efectos no repetibles se guardan con la partida: al cargar no vuelven a
  dispararse.
- `[DARKNESS]` se aplica según la sala de la casilla de origen de la línea de
  visión o del ataque (el Héroe o el lanzador): si `salas` está vacío afecta a
  todo el mapa; si se indica `salas = 1;2`, solo cuando el origen está en esas
  salas (0 = pasillos). El objetivo puede estar más allá, pero la distancia
  máxima sigue siendo `radio`.
- El editor gráfico incluye un paso **Efectos** para añadir, borrar y editar
  efectos (id, disparador, sala, casilla/radio, mensaje, objetivo y repetir) y
  `F5` guarda y prueba la misión directamente. En los disparadores de casilla
  se editan `Casilla` (tecla `7` o clic en el campo: luego se elige con un
  clic en el mapa, Esc/clic derecho cancela) y `Radio` (tecla `8`). Las
  acciones con coordenadas (`abrir`, `teleport`, `despejar`) también se
  eligen con clic en el mapa (en `abrir`, sobre la puerta) y `spawn` coloca
  los monstruos con clics en el mapa. Al cargar cualquier misión guardada desde
  la lista de entrada (o con `F9`) se conservan también las secciones y
  opciones que el editor no
  edita (misión, objetivo, notas, etiquetas, cerraduras, refuerzos, túneles,
  estadísticas especiales de enemigos, tesoros...).

## 7. Extensiones: teletransporte y oro de la mina

### `[TELEPORT]`

```text
número, x, y
```

- Para misiones con puertas mágicas (Misión 10 del juego base).
- `número` es 2–12; `2/12` comparte casilla.
- Al cruzar una puerta, el héroe se detiene y tira 2 dados rojos; aparece en la
  casilla con ese número. Son casillas de destino, no portales A/B.

```text
[TELEPORT]
2/12, 5, 15
3, 10, 3
7, 16, 10
10, 24, 12
```

### `[PORTAL]`

```text
ax, ay, bx, by
```

- Enlace de **teletransporte A → B de un solo sentido**: al pisar la casilla A
  `(ax,ay)` el ser aparece inmediatamente en la casilla B `(bx,by)`.
- Pisar B no devuelve a A. Para un portal de ida y vuelta declara dos líneas,
  una con cada extremo como A.
- En el editor se coloca con **Teletransporte A** y después **Teletransporte B**
  (se guarda en `[PORTAL]`). Ambos extremos se dibujan con
  `Teletransporte_A.png` y `Teletransporte_B.png`.
- B debe ser una casilla transitable y libre; si está ocupada se intenta liberar
  una casilla adyacente y, si no se puede, el portal avisa y no traslada.

```text
[PORTAL]
3, 1, 16, 9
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

## 8. Ejemplo completo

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

## 9. Errores frecuentes

| Error | Causa / solución |
|---|---|
| `Línea N con ancho incorrecto` | Todas las filas de `[TILES]` deben medir lo mismo |
| `Sala inválida: 'A'` | En entidades/muebles/escaleras/tesoros la sala va en número: `A` = 10 |
| `Enemy ... declara sala X pero el tile pertenece a la sala Y` | La casilla no está marcada con el número/letra de esa sala |
| `entidad en (x,y) está sobre un muro` | No pongas héroes/monstruos/muebles sobre `#` o `X` |
| `Hechizo desconocido` | Usa el nombre exacto del catálogo (con acentos) |
| `Override desconocido` | Revisa `ataque=`, `defensa=`, `cuerpo=`, `mente=`, `mov=`, `nombre=`, `terror=`, `inmune_fuego=`, `huida=` |
| `No hay héroes definidos` | Añade al menos un `Hero` en `[ENTITIES]` |
| `Clave de efecto desconocida` | Revisa `id`, `trigger`, `sala`, `requiere`, `accion`, `repetir`. |
| `Acción/Condición de efecto desconocida` | Usa el catálogo de la sección 6. |
| `El efecto ... abre una puerta inexistente` | La puerta `abrir:x,y,E\|S` debe existir en `[DOORS]`. |
| `La puerta no conecta` | Revisa si es `E` (Este) o `S` (Sur) y las coordenadas de la casilla de la izquierda/arriba |

## 10. Comprobación rápida

- `cargo test --test official` valida que las misiones base parsean.
- `cargo build --all-targets` debe quedar sin warnings.
- Si añades una misión nueva, crea un test que haga `Map::load("maps/...")` y
  compruebe entidades, muebles y puertas.
- Herramientas útiles: `tools/rebuild_map.py`, `tools/compare_book.py`,
  `tools/grid_overlay.py` y `tools/map_to_png.py`.

## 11. Añadir una campaña o expansión nueva

Una **misión suelta** es un único archivo `maps/<nombre>.txt`. Una
**campaña** es una carpeta `maps/<clave>/` con sus misiones `misionNN.txt`
dentro y un archivo opcional `campana.txt` con sus datos de ambientación.
El menú descubre las campañas por carpetas; no hay que tocar el código de la
interfaz:

1. Crea `maps/<clave>/mision01.txt`, `mision02.txt`… (mismo formato que las
   misiones actuales).
2. Opcionalmente crea `maps/<clave>/campana.txt` con el título, descripción,
   historia, reglas nuevas, notas y cartas nuevas. Formato:

```text
# Campaña - La Sombra de Zargon

[CAMPAIGN]
titulo = La Sombra de Zargon

[DESCRIPTION]
Una campaña breve para dos héroes.

[STORY]
Hace mucho tiempo...

[RULES]
Reglas nuevas de la campaña...

[NOTES]
Notas para el narrador...

[NEW_CARDS]
Carta nueva: Bendición del bosque.
```

   El menú muestra `titulo` como nombre de la campaña y la primera línea de
   `[DESCRIPTION]` como resumen; `campana.txt` no se lista como misión.
3. La carpeta aparecerá sola en **Campañas** y en **Misiones**. El jugador
   elige la misión por la que empezar y el motor construye la lista completa
   de esa carpeta.
4. En el **Editor de Misiones**, **Crear campaña** abre la pestaña
   **Campaña**: ahí se editan Carpeta, Título, Descripción, Historia, Reglas
   nuevas, Notas y Cartas nuevas (teclas `1`-`7`, `↑↓` para moverse, `N` para
   crear una misión nueva dentro de la misma carpeta y `Enter` para pasar a
   Guardar). La carpeta se genera con el título abreviado o el nombre que
   escribas; al guardar una misión se guardan también `campana.txt` y las
   misiones `misionNN.txt` dentro de la carpeta. Las campañas oficiales sin
   `campana.txt` no lo crean al editar una de sus misiones.
5. Los **perfiles de grupo**, el **oro unificado**, la **ventana de grupo
   (`P`)**, los **autoguardados** y `[NO_SHOP]` funcionan sin cambios: el
   perfil guarda la lista de misiones y la recupera tal cual.
6. Si quieres un nombre bonito para una campaña sin `campana.txt`, añade su
   clave a `campaign_label` en `src/game/profile.rs` (las campañas conocidas
   ya están: `base`, `ltdk`, `trowl`, `ttp`, `tsqt`, `toh`; el resto se
   muestra como «Campaña «clave»»).
7. Los héroes nuevos se añaden en `HERO_ARCHETYPES`; el selector de héroes y
   la ventana de grupo los usan automáticamente, igual que sus habilidades.

## 12. Héroes con elección de magia

- `WarriorPriest` (Sacerdote Guerrero): al empezar cada misión elige 3 de las
  7 Plegarias. Su arma inicial es el Martillo de Guerra, contundente.
- `Elfo` (clase `Elfo`; los mapas antiguos con `Elf` se normalizan a `Elfo`):
  elige un grupo elemental (Fuego/Agua/Tierra/Aire) o el grupo élfico. Si elige
  un elemento, el `Mage` recibe automáticamente los otros 3 grupos; si no hay
  Elfo o elige élfico, el `Mage` elige 3 de los 4 grupos elementales.
- La elección se guarda en la partida/perfil: al reanudar no se repite. En la
  siguiente misión se vuelve a elegir.

## 13. Objetivo de misión y opciones

- `[OBJECTIVE]` (o `[OBJETIVO]`) define el texto del objetivo que aparece
  siempre en el tablero. Ejemplo:

```text
[OBJECTIVE]
Derrota al Señor de los Brujos con el Filo del Espíritu.
```

- En el editor, `N` activa/desactiva `[NO_SHOP]`. Al entrar se muestra el
  submenú **Crear campaña / Crear misión / Editar misión**; `F9`/`L` lo
  reabre, `Esc` desde el submenú o `F10` desde cualquier pantalla del editor
  vuelven al menú principal del juego y, desde la lista de edición, `Esc`
  vuelve al submenú (o a la carpeta superior si estás dentro de una). En la
  lista de edición, `Supr` sobre una misión seleccionada pide confirmación:
  un segundo `Supr` borra ese archivo de misión y `Esc` cancela; las carpetas
  no se borran completas. Al guardar una
  misión cargada se **sobrescribe exactamente su archivo original** (sin crear
  copia ni cambiar de carpeta, aunque se haya lanzado el juego desde otro
  directorio).
- En **Pintar**, la categoría **Salas** permite elegir un número de sala
  exacto (o **Pasillo (0)**) y pintar Suelo con ese ID sin depender de [BASE].
  Cada sala muestra un color distinto en la paleta y en el tablero.
  El Suelo normal (tecla 2) sigue creando/heredando salas automáticamente.
  Dos casillas contiguas con distinto número de sala se separan solas con la
  línea negra de muro de borde (el editor emite siempre `[DOORS]`).
- Todas las piezas de la paleta muestran una **vista previa translúcida** bajo
  el ratón antes de colocarlas (suelo, muros, puertas, trampas, escaleras,
  losetas de habitación, héroes, monstruos, muebles y capas). En la categoría
  **Salas**, `D` activa **Dividir loseta** (sala nueva) y la paleta ofrece
  también **Dividir a pasillo** (sala 0): arrastra un rectángulo dentro de una
  loseta grande para pasarlo a otra sala (ID) o a pasillo sin cambiar la
  imagen. Las zonas convertidas en pasillo quedan conectadas sin muro ni
  puerta entre sí (útil para bordear el exterior de una iglesia o edificio). `R` gira la
  vista previa; en escaleras, trampas, fosos, bloqueos y puertas de casilla el
  giro se guarda en `[TILE_ROT]` (las escaleras 2x2 en sus cuatro casillas).
  También hay brochas multipieza para **Bloqueo doble** (2x1), **Foso 2x1**
  (R lo gira a vertical) y **Foso 2x2**.
  La categoría **Losetas** (paso Pintar) muestra primero las carpetas como
  iconos con su nombre: **Base** (las 58 losetas originales), `Descent_2_Tiles`,
  `Dun`, `Loke_Maps` y `Module_Tiles`. Haz clic en una carpeta para ver sus
  losetas correspondientes (con la tarjeta **Volver a carpetas** para cambiar);
  la rueda o la barra de desplazamiento recorren las losetas de la carpeta.
- Al colocar una **loseta de habitación** sobre casillas sin suelo (muros o
  bloqueos), el editor las convierte automáticamente en `Suelo` y crea una
  sala nueva con ese id para la huella de la loseta (también con la tecla `G`
  tras elegirla). Si la huella ya tiene suelo, se **respeta el id de sala
  existente** de cada casilla; las casillas de muro que falten se rellenan con
  el id de la sala existente más cercana de la loseta.
- Las **losetas de habitación** y los **elementos del terreno** (escaleras,
  trampas, fosos, rocas, puertas de casilla) también se pueden **mover**: clic
  derecho para seleccionarlos y arrastrar con el botón izquierdo. Al mover una
  loseta que ocupa exactamente su sala, la sala y el suelo generado se trasladan
  con ella (el hueco antiguo vuelve a ser muro y el nuevo se rellena de suelo,
  respetando los ids de las casillas que ya tenían suelo). Las escaleras 2×2 se
  mueven completas conservando su giro.
- **4 Efectos**: la acción `mensaje` se edita haciendo clic en su fila (o
  añadiéndola con `+ Añadir acción`): se abre un editor de texto con el
  contenido completo ajustado en varias líneas, contador de caracteres y
  botones **Guardar (Enter)**, **Cancelar (Esc)** y **Eliminar acción**. Las
  flechas izquierda/derecha, Inicio/Fin (y arriba/abajo como inicio/fin) mueven
  el cursor; `Retroceso` y `Supr` borran, y mantener pulsados estos controles
  repite la acción de forma continua. Al activarse el efecto según su
  disparador, **primero se muestra el mensaje como modal** y las demás acciones
  del efecto (spawns, llaves, banderas, oro...) esperan a que el jugador pulse
  **OK/Enter**; después se aplican en orden (si hay más mensajes en el efecto o
  en efectos encadenados, se muestran uno a uno). El texto queda también en el
  registro.
  Al añadir o editar una acción `spawn` se abre un modo de colocación
  interactiva: elige el **monstruo** (`M` o clic) y la **cantidad** (1-20,
  botones `−`/`+` o selector), y haz clic en el mapa para colocar cada
  monstruo uno a uno (la sala se toma de la casilla; no se admiten muros ni
  bloqueos). Puedes cambiar de monstruo entre colocaciones, quitar el último
  con clic derecho/`Retroceso`, confirmar con `Enter` (genera una acción
  `accion = spawn:Raza,x,y,sala` por monstruo) o cancelar con `Esc`.
- **5 Tesoros**: añade (`A`) y edita tesoros especiales (`Treasure`, `Scroll`,
  `Weapon`, `Armor`, `Artifact`, `Equipment`, `Reagent`) con `1` sala,
  `2` etiqueta, `3` tipo, `4` valor y `5` opción extra; `Supr`/`X` borra.
  La pestaña muestra tarjetas visuales con icono por tesoro, barra de acciones
  clicable (`+ Añadir`, `+ Varios`, `Eliminar`), desplazamiento con rueda y una
  ficha inferior con filas clicables (Sala, Etiqueta, Tipo, Valor y Extra).
  Sala, tipo, valor principal y poción abren un **selector** con todo el
  catálogo disponible (hechizos, armas, armaduras, artefactos, equipo,
  reactivos y pociones) para elegirlo con Enter o clic; el oro, la etiqueta y
  la cantidad de equipo se escriben a mano. `M` abre un **selector múltiple**:
  marca con Espacio una o varias cosas y Enter añade cada una como tesoro
  nuevo en la sala/etiqueta del tesoro seleccionado.
- **6 Misión**: edita el **Título** (`# Misión - ...`), la **Descripción**
  (`[MISSION]`), el **Objetivo** (`[OBJECTIVE]`) y las **Notas** (`[NOTES]`).
  En Descripción/Notas, Mayús+Enter añade una línea nueva.
- **7 Lógica**: panel de objetivos, llaves, cerraduras y salida:
  - **Tipo de objetivo** (botones o teclas `1`-`5`): Jefe, Objeto, Escapar,
    Sobrevivir y Rescatar PNJ; ajusta el texto del objetivo y el requisito de
    salida. `T` edita el texto, `I` el objeto/llave exigido por la salida y
    `K` la llave/objeto actual.
  - **Requisito de salida** con botones o `R`: Libre, Matar a todos, Objetivo
    u Objeto/llave (`requiere=...` en `[EXIT]`).
  - **Cerradura en una puerta**: selecciona una puerta (clic derecho en Pintar
    o clic en Entidades) y pulsa `K` (o en Lógica `L`) para elegir sin
    cerradura, fortificada, Puerta Oriental o una llave/objeto. Se guarda en
    `[LOCK]` y se valida con la salida y las llaves.
  - **Asignar llave/objeto**: con un mueble seleccionado `M` crea el tesoro de
    su sala con la etiqueta de la llave; con un enemigo `N` crea un efecto
    `matar` que suelta la llave; `E` crea un efecto `buscar_tesoro` en la sala
    seleccionada que la entrega. La selección de mueble/enemigo/puerta se
    conserva al pasar de Pintar/Entidades a Lógica.
- **Vista del tablero** (editor): la rueda hace zoom (centrado en el cursor),
  el botón central mantiene pulsado para desplazar (`pan`) y `F2` restablece
  zoom/pan y cierra el inspector. En **partida** se usa el mismo gesto: rueda
  para zoom alrededor del cursor, botón central para desplazar el mapa y `0`
  para restablecer la vista (se muestra un indicador de zoom en pantalla). En
  la barra superior de partida, el botón **Atacar** equivale a pulsar `A` y,
  mientras el modo ataque está activo, el puntero del ratón se sustituye por
  una espada individual (con la punta en el punto de clic) y el puntero del
  sistema se oculta hasta salir del modo ataque. Arriba a la izquierda hay chips para activar/ocultar
  capas: Terreno, Muebles, Capas, Héroes, Monstruos, Trampas, Salas, Notas,
  Efectos, Diagnóstico y Huella. Debajo aparece un **minimapa** con el
  rectángulo visible. El **Diagnóstico** dibuja en el tablero casillas
  inalcanzables en rojo, sugerencias de puertas en cian, aperturas de muro en
  naranja e iconos de cerradura/llave. El clic derecho en una casilla vacía
  selecciona su **sala** y abre el **Inspector** (rol, contenido, puertas,
  cerraduras, ficha y nota de sala). En el informe de **Guardar**, hacer clic
  en un aviso que incluya coordenadas `(x, y)` centra el tablero en esa casilla
  y selecciona su sala. La **barra divisoria** entre el lienzo y el panel
  lateral se puede arrastrar con el ratón para estrechar/ensanchar el panel y
  ver el mapa más grande (`F2` restablece el ancho por defecto).
- Para recolocar elementos ya colocados: en **Entidades**, haz clic sobre un
  héroe, monstruo, mueble o capa para seleccionarlo; arrastra con el ratón para
  moverlo, `R` lo gira (muebles/capas/overlays) y `Supr`/`Backspace` lo borra.
  Con un mueble seleccionado (también en **Pintar** con clic derecho), la
  ficha inferior del panel muestra dos botones:
  - **Añadir tesoro**: abre el selector múltiple con todo el catálogo (oro,
    pociones, pergaminos, armas, armaduras, artefactos, equipo y reactivos).
    Lo marcado se guarda en la **sala del mueble** usando su **nombre como
    etiqueta**; si ya hay tesoros con esa sala/etiqueta, el botón indica
    cuántos existen.
  - **Trampa** (o la tecla `P`): abre el selector de trampa del objeto
    (`Sin trampa` o el catálogo de cofre/mobiliario) y después el daño
    (1-6 PC); se guarda como `trampa=Nombre:daño` conservando las demás
    opciones del mueble.
  En **Pintar**, el clic derecho selecciona (o deselecciona) cualquier
  elemento colocado (puerta, mueble/capa, héroe, monstruo, ficha de habitación
  o elemento del terreno como escalera, trampa, foso, roca o puerta de casilla)
  para arrastrarlo, girarlo con `R` o borrarlo con `Supr`. Si hay varios
  elementos apilados en la misma casilla, repetir clic derecho va pasando al
  siguiente (p. ej. de un héroe sobre la escalera a la escalera). Al borrar una
  escalera se elimina la ficha completa (las 4 casillas si es 2x2) y queda
  suelo de la misma sala. El clic derecho en Entidades sigue borrando todo lo
  que haya en la casilla.
- Las puertas de borde se colocan desde la categoría **Puertas**: `Puerta`
  (tecla `3`), `P. secreta` (tecla `4`), `Puerta doble`, `Puerta de entrada`,
  `Puerta de salida`, `Puerta de piedra` (la de *La Horda del Ogro*),
  `Puerta grande` y `Puerta enrejada`, además de `Túnel de hielo` y
  `Trampilla`. `R` gira 90º el borde de colocación (E → S → O → N).
- `E` marca la entrada exterior (`[ENTRY]`), `S` marca la salida / fin de
  misión (`[EXIT]`) y `-` pinta escaleras. En el lienzo se ven como `IN`,
  `FIN` y el icono de escalera. En **Items** están `Teletransp. A` y
  `Teletransp. B` (portal A → B de un solo sentido, `[PORTAL]`) y `Destino
  mágico` (casilla numerada 2–12 de `[TELEPORT]`).
- En el paso Tamaño, `T` o los botones superiores eligen entre **Misión
  suelta** (`maps/<nombre>.txt`) y **Campaña / expansión**
  (`maps/<nombre>/misionNN.txt`). En Guardar, las flechas ← → cambian el
  número de misión de la campaña.
- El tamaño de un mapa independiente (sin plantilla) se ajusta en **1 Tamaño**:
  haz clic en los botones `−`/`+`, en el número para escribirlo (o pulsa `A`
  para ancho / `H` para alto) o usa las flechas. Límites: **ancho 8–64**,
  **alto 8–64** casillas. Al cambiar el tamaño se conserva lo que cabe en la
  esquina superior izquierda, se rellena el resto con muro y se descartan las
  entidades que queden fuera; si había `[BASE]` o First Light cargado se quita
  la plantilla para guardar el mapa independiente con `[TILES]` completo.
- `F6` prueba el borrador actual sin guardarlo como misión final (guarda una
  copia temporal); durante la prueba `F10` o `Q` al terminar vuelven al
  editor conservando el estado. `F5`/Enter guardan y lanzan la misión.
- `F10` sale del editor y vuelve al menú principal del juego desde cualquier
  pestaña, diálogo o submenú (incluidos el submenú inicial y la lista de
  edición). `Esc` en el submenú inicial hace lo mismo; en la lista de edición
  `Esc` sube de carpeta o vuelve al submenú y, si hay un borrado pendiente de
  confirmar, lo cancela.
- La pestaña **Guardar** incluye un informe de **Revisión y diseño**: errores
  estructurales (`validate_map`), avisos de accesibilidad (`validate_reachability`),
  **validación de progresión** (`validate_progression`: cerraduras `[LOCK]` sin
  llave alcanzable, llaves que no abren nada, salida inalcanzable o con objeto
  imposible, efectos con llaves/banderas que no se pueden conseguir y enemigos
  encerrados), sugerencias automáticas de puertas/aberturas para conectar salas
  aisladas, avisos de ritmo (sin salida, sin enemigos, sin tesoros, exceso de
  densidad enemiga, enemigos junto al inicio) y métricas del tablero (salas,
  suelo, pasillos, héroes, enemigos y amenaza estimada, mobiliario, trampas,
  escaleras, tesoros, efectos, fichas y puertas).
- Las misiones sueltas guardadas aparecen en el navegador **Misiones** dentro
  del grupo **Misiones personalizadas**; las carpetas de campaña creadas
  aparecen automáticamente en la lista de campañas/expansiones.
- `F3` abre opciones de sesión: mazo de eventos, velocidad de Zargon y alto
  contraste. Se guardan en `settings.json`.
- `E` abre la ficha de personaje; `X` permite tirar objetos.

## 14. Trampillas, túneles de hielo y salida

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

### `[ENTRY]` / `[ENTRADA]`

Marca una casilla de entrada **fuera del tablero**, normalmente en el borde y
pegada a la puerta de entrada. El parser la convierte en suelo de pasillo
(sala 0) y permite que varios héroes empiecen apilados en ella.

```text
[ENTRY]
0, 1
```

- No cuenta como sala, tesoro ni salida.
- El primer movimiento del héroe cruza la puerta hacia la mazmorra.
- La plantilla común deja ese borde como `#`; cada misión declara su entrada.

### `[EXIT]`

```text
[EXIT]
14, 19

# O condicionada:
[EXIT]
14, 19, requiere=kill_all
```

Marca la casilla de salida. La misión se gana cuando **todos los héroes vivos**
están en ella. La salida no se señala en el tablero del jugador: es información
del mentor y solo se muestra con `F2`. Puede compartirse la casilla de salida
aunque no sea escalera ni foso.

El tercer campo es opcional:

- `libre` (por defecto): ganar al pisar la salida.
- `kill_all`: exige que no queden monstruos vivos.
- `objetivo`: exige que el objetivo de la misión esté cumplido (por ahora,
  limpiar los monstruos).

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

---

## 15. `[ROOM_TILES]`: fichas de habitación de expansión

Las expansiones usan fichas de cartón que sustituyen el suelo de una o varias
salas y, en algunos casos, tienen su propia regla. Se declaran en la sección
`[ROOM_TILES]` (también se acepta `[TILES_HABITACION]` / `[TILES_HABITACIÓN]`):

```text
[ROOM_TILES]
# Sala Giratoria (A): cuatro puertas de salida en orden 1-4.
9, Rotating_room, tipo=giratoria, puertas=9:1;10:3;7:5;5:3
# Salón del Trono.
10, Throne_room
# Un tile que ocupa un rectángulo explícito (p. ej. una ficha de 1x2).
4, Ice_room_1x2, x=2, y=5, w=1, h=2
```

Formato de cada línea:

`sala, imagen[, opción=valor ...]`

- **`sala`**: número de la sala principal de la ficha (no puede ser 0).
  La imagen se pinta sobre sus casillas de suelo visibles.

### Fichas grandes divididas en varias salas (IDs)

Una misma ficha visual puede cubrir **varias salas lógicas**: su rectángulo
(`x, y, w, h`) abarca casillas con distintos IDs en `[TILES]`, mientras la
imagen se sigue dibujando entera (`Map::room_tile_at_cell` devuelve la misma
ficha para todas ellas). Cada ID se revela y activa monstruos por separado, y
entre IDs distintos el motor dibuja/bloquea el muro de borde automático; si
quieres conectar dos sub-salas, pon una puerta de borde en la línea divisoria
(`[DOORS]`, por ejemplo `3, 2, S`). En la práctica:

```text
[TILES]
########
#111111#
#111111#
#222222#
#222222#
########
[ROOM_TILES]
1, Church_room, x=1, y=1, w=6, h=4
[DOORS]
3, 2, S
```

En el editor visual abre la categoría **Salas** y elige **Dividir loseta**
(tecla `D`) o **Dividir a pasillo**, o arrastra directamente: con la
herramienta activa dibuja un rectángulo dentro de la loseta y esas casillas
pasan a un ID de sala nuevo (o a pasillo 0) conservando la imagen; el resto
mantiene su ID. También puedes arrastrar una **línea completa de borde a borde**
(una fila o columna de la loseta) para cortarla en dos mitades: la más pequeña
recibe el ID nuevo (o pasa a pasillo). El `[ROOM_TILES]` guarda la sala
principal y su rectángulo explícito.

Además, si una misma sala tiene regiones desconectadas (por ejemplo, una
iglesia arriba y una franja de entrada abajo separadas por una tira de otro
ID), el motor revela y activa **solo la región conectada** a la que entra el
Héroe o que toca una puerta abierta; no se destapa la otra región aunque
comparta número de sala.
- **`imagen`**: nombre del catálogo (sin extensión; por ejemplo
  `Scepter_room`, `Jungle3`, `Water_room_4x4`, `Dun_DUN1`,
  `Loke_Dungeon_Vol1_page_03`, `Module_HQ_Cartoon_0`). El catálogo completo
  está en `src/map/room_tile.rs`; una imagen desconocida invalida el mapa. Se
  puede escribir también la ruta `images/Tiles/<nombre>.png` (o la ruta
  relativa dentro de una subcarpeta).
- **`tipo=normal|giratoria|sanctasanctorum|tobogan`** (o `kind=`): `normal`
  por defecto. `giratoria` activa la regla de la Sala Giratoria y exige
  exactamente cuatro puertas. `sanctasanctorum` (alias `sanctum`) marca la
  Habitación especial de La Maga del Espejo: solo puede entrar un Héroe que
  lleve la Esfera Celestial y los Monstruos no pueden entrar. `tobogan`
  (alias `tobogán`, `slide`, `ice_slide`) convierte el rectángulo de la ficha
  en un Tobogán de Hielo: la dirección es la de `giro` (`0` Este, `90` Sur,
  `180` Oeste, `270` Norte) y puede usar una imagen de hielo existente.
- **`x`, `y`, `w`, `h`** (o `ancho`/`alto`): rectángulo explícito en casillas.
  Si se omite, se usa el rectángulo que envuelve a la sala indicada. Sirve para
  fichas que ocupan varias salas o un fragmento de sala.
- **`giro=0|90|180|270`** (o `rot`, `rotacion`, `rotación`, `rotation`): gira
  el arte en sentido horario dentro del **mismo rectángulo** de colocación.
  Por defecto `0`. La rotación solo afecta al dibujo: no cambia las casillas
  que ocupa, las puertas ni las reglas. Si quieres que una ficha girada use un
  rectángulo con ancho y alto intercambiados, decláralo con `x/y/w/h`.
- **`puertas=x:y;x:y;x:y;x:y`** (solo `tipo=giratoria`): cuatro casillas de
  salida **fuera** del rectángulo de la ficha, en orden Puerta 1, 2, 3 y 4.
  Se usan dos puntos (`x:y`) para no chocar con la coma que separa campos.

Ejemplo con rotación y rectángulo explícito:

```text
[ROOM_TILES]
# La imagen se gira 90° horarios y ocupa 6x5 casillas.
10, Throne_room, x=22, y=6, w=6, h=5, giro=90
```

### Cómo se coloca una ficha

1. Elige el **número de sala** en la que se apoya la ficha (la sala debe
   existir en `[TILES]`). Es la referencia lógica para reglas y validación.
   En el editor, si colocas la ficha sobre una zona aún sin suelo, el editor
   genera la sala y el suelo automáticamente; si ya hay suelo, conserva su id.
2. Añade una línea en `[ROOM_TILES]` con `sala, imagen`.
3. Si no indicas rectángulo, la ficha ocupa el **bbox de esa sala**: todas sus
   casillas desde la mínima hasta la máxima. Las casillas pintadas son solo
   las de suelo (`Floor`) y visibles según la niebla; muros, puertas de borde
   y casillas ocultas no se sustituyen.
4. Si la ficha abarca varias salas o solo una parte, usa `x`, `y`, `w`, `h`
   con el rectángulo exacto en casillas (deben estar los cuatro). La sala
   indicada sigue siendo la referencia lógica.
5. Añade `tipo=...` si tiene regla (`giratoria`, `sanctasanctorum`), `giro=...` si el arte va
   rotado y `puertas=...` solo para la Sala Giratoria.
6. No se puede declarar dos veces la misma sala, ni dos fichas con el mismo
   rectángulo, ni una ficha fuera del tablero; una imagen desconocida o una
   regla incompleta hacen fallar la carga del mapa.

Cada sala solo puede tener una ficha (`id duplicado` es error) y no se admiten
dos fichas con el mismo rectángulo en el mismo mapa.

### Fichas grandes (templo, taberna, dragón)

Revisadas las fichas grandes (`Church_room`, `Tavern_room`, `Dragon_room`,
`Telor_room`, `Tomb_room`, `Throne_room`): no necesitan rectángulo explícito.
El rectángulo implícito de su sala es el área lógica que usan las reglas, y el
arte se muestrea por casilla sobre las casillas de suelo visibles; ampliarlo
con `x/y/w/h` haría que la ficha pisara salas o muros vecinos. Las fichas que ya
tienen un rectángulo explícito (p. ej. `Throne_room` de `congelado/m01`) lo
conservan porque su sala se comparte con otra zona del plano.

### Reglas automatizadas

- **Hielo Mágico / Puente de Hielo / Muro de Hielo**: el motor guarda fichas
  dinámicas (`Board.ice_cells`) que no viven en `[TILES]`. `Puente de Hielo`
  coloca puentes de Hielo Mágico sobre fosos, trampas, Hielo Sólido/terreno
  helado y el Abismo; `Muro de Hielo` coloca Hielo Sólido (bloquea el paso,
  no la Línea de Visión y desaparece al morir el lanzador). En modo Ataque,
  hacer clic en una ficha de hielo tira 3 Dados de Combate y acumula
  Calaveras; al llegar a 5 la ficha se destruye.
- **Sala Giratoria** (`Rotating_room`, `El Retorno del Señor de los Brujos`
  M2-A): cuando un Héroe intenta salir del rectángulo de la ficha, se tira 1
  Dado Rojo: `1-2` sale por la Puerta 1, `3` por la Puerta 2, `4-5` por la
  Puerta 3 y `6` por la Puerta 4. La casilla de salida debe estar libre; si
  está ocupada o bloqueada, el movimiento se bloquea sin gastar movimiento.
  Entrar en la ficha o moverse dentro de ella no tira el dado.
- **Sanctasanctórum** (`tipo=sanctasanctorum`, La Maga del Espejo): un Héroe
  sin la Esfera Celestial no puede entrar (el movimiento se bloquea) y los
  Monstruos no pueden entrar en la habitación.
- **Tobogán de Hielo** (`tipo=tobogan`, El Horror Congelado): al pisar el
  rectángulo el Héroe se desliza de inmediato hasta la última casilla del
  tile en la dirección de `giro` (la casilla de salida admite otro Héroe), no
  puede entrar en dirección opuesta, tira 1 Dado de Combate (Escudo Blanco =
  1 PC) y su turno termina. Los Monstruos no pueden entrar.
- **Salón del Trono** (`Throne_room`): ficha decorativa de la sala (M6/M10 de
  `trowl`); la regla de misión del trono y del jefe sigue en `[ENTITIES]`.
- Las demás fichas especiales (`Scepter_room`, `Living_fog_room`,
  `Bottomless_chasm_room`, `The_seat_of_power_room`, `Treasure_room`, salas de
  hielo/agua, `Artificie_room`, `Alchemy_room`, arena de la Horda, Cripta,
  Luna, Delthrak, etc.) se aplican como **arte de sala** y sus reglas de libro
  se documentan en `docs/fuentes/`; las que faltan por automatizar quedan
  anotadas en `TODO.md` para no inventar tiradas o consecuencias.

### Catálogo de fichas disponibles

Todas las imágenes de `images/Tiles/` salvo `Tablero.png` (el tablero base
26×19) están en el catálogo `ROOM_TILE_IMAGES` de `src/map/room_tile.rs`.
«Casillas» es el tamaño nominal de la imagen (el arte de `images/Tiles/` está
hecho a ~72 px por casilla; p. ej. 286 px ≈ 4×4). La columna «Uso actual»
emplea el atajo `campaña/mNN:sX` = `maps/<campaña>/misionNN.txt`, sala `X`.

| Imagen | Casillas | Carácter | Uso actual |
|---|---:|---|---|
| `Alchemy_room` | 6×5 | Laboratorio del Alquimista (decorativa) | `espejo/m05:s5` |
| `Arena_room` | 5×4 | Arena de Misildia (decorativa) | `ttp/m10:s5` |
| `Artificie_room` | 6×6 | Sala del Artífice (decorativa) | `espejo/m04:s12` |
| `Battle_room` | 4×4 | Arena del Torneo del Fin del Mundo (decorativa) | `toh/m01:s8` |
| `Bottomless_chasm_room` | 4×4 | Abismo Insondable: fosos que caen para siempre al Héroe; se saltan como foso (falta marcar la grieta en M10) | `congelado/m10:s6` |
| `Carpet_room` | 4×4 | Sala de la alfombra / torneo (decorativa) | `toh/m02:s8` |
| `Cell_room` | 4×4 | Celda de prisión (decorativa) | `luna/m04:s21` |
| `Church_room` | 12×9 | Templo / iglesia (decorativa) | `luna/m07:s12`, `ttp/m06:s12` |
| `Circle_room` | 4×4 | Círculo mágico (decorativa) | `ttp/m09:s4` |
| `Cloak_room` | 4×4 | Cámara de la capa mágica (decorativa) | `ttp/m12:s6` |
| `Crater_room` | 7×8 | Foso del Terror / cráter (decorativa) | `toh/m08:s12` |
| `Crypt_room` | 6×9 | Cripta (decorativa) | `cripta/m10:s12` |
| `Dragon_room` | 11×8 | Guarida del dragón Venim (decorativa) | `cripta/m10:s6` |
| `Eye_room` | 4×4 | Sala del Ojo (decorativa) | `toh/m04:s17` |
| `Flooded_corridor_1x2` | 1×2 | Corredor inundado de 1×2 (agua; decorativa) | `luna/m09:s18` |
| `Flooded_corridor_1x3` | 1×3 | Corredor inundado de 1×3 (agua; decorativa) | `luna/m07:s20` |
| `Flooded_corridor_1x4` | 1×4 | Corredor inundado de 1×4 (agua; decorativa) | `luna/m09:s13` |
| `Flooded_corridor_1x5` | 1×5 | Corredor inundado de 1×5 (agua; decorativa) | `congelado/m05:s8` |
| `Forest_room` | 7×8 | Pantano / bosque (decorativa) | `cripta/m03:s13` |
| `Frozen_crypt_room` | 5×3 | Cripta congelada (decorativa) | `congelado/m01:s9`, `congelado/m05:s9` |
| `Ice_cave_room` | 5×6 | Cueva de hielo (decorativa) | `congelado/m02:s26` |
| `Ice_ledge_room` | 3×5 | Cornisa de Hielo (M4-E: tirada al entrar y al empezar turno en la sala; automatizada) | `congelado/m04:s8`, `congelado/m06:s21`, `congelado/m08:s8` |
| `Ice_room_1x2` | 1×2 | Hielo Resbaladizo 1×2 (automatizado) | `congelado/m04:s4` |
| `Ice_room_2_2x3` | 2×3 | Hielo Resbaladizo 2×3, variante 2 (automatizado) | `congelado/m06:s15` |
| `Ice_room_2x3` | 2×3 | Hielo Resbaladizo 2×3 (automatizado) | `congelado/m02:s9` |
| `Ice_vault` | 3×4 | Bóveda de Hielo: tirada de frío al entrar y al empezar turno (automatizado) | `congelado/m07:s26`, `congelado/m09:s23` |
| `Jungle1` | 4×5 | Jungla de Delthrak, claro con estanque (terreno) | `delthrak/m02:s20` |
| `Jungle2` | 4×4 | Jungla de Delthrak, roca (terreno) | `delthrak/m03:s6` |
| `Jungle3` | 7×8 | Jungla de Delthrak, claro con flores (terreno) | `delthrak/m02:s13` |
| `Jungle4` | 2×7 | Jungla de Delthrak, tronco vertical 2×7 (terreno) | `delthrak/m15:s17` |
| `Jungle5` | 4×4 | Jungla de Delthrak, planta carnívora (terreno) | `delthrak/m02:s6` |
| `Jungle6` | 7×2 | Jungla de Delthrak, corredor de troncos 7×2 (terreno) | `delthrak/m02:s11` |
| `Jungle8` | 7×8 | Jungla de Delthrak, claro nocturno (terreno) | `delthrak/m14:s12` |
| `Lava_room` | 6×5 | Forja / lava (decorativa) | `cripta/m08:s12` |
| `Living_fog_room` | 4×4 | Habitación de Niebla Viviente: ilusión al atacar (M7-D, automatizada) | `congelado/m07:s8`, `congelado/m09:s26` |
| `Mage_room` | 5×6 | Cámara de mago / Sinestra (decorativa) | `espejo/m10:s16`, `ttp/m04:s12` |
| `Moria_room` | 8×8 | Mina / túneles de Moria (decorativa) | `cripta/m08:s8` |
| `Pit_room` | 4×5 | Foso (decorativa) | `toh/m08:s5` |
| `Rotating_room` | 4×4 | ESPECIAL: Sala Giratoria (dado rojo al salir; automatizada) | `trowl/m02:s9` |
| `Sand_room` | 5×6 | Arena de arena / torneo (decorativa) | `toh/m03:s12` |
| `Scepter_room` | 4×4 | Sala del Cetro (tirada al entrar, automatizada) | `congelado/m08:s11` |
| `Shelter_room` | 4×5 | Escondite / refugio (decorativa) | `luna/m02:s4` |
| `Square_room` | 6×5 | Plaza (decorativa) | `luna/m02:s12` |
| `Tavern_room` | 6×9 | Taberna «La Rata y la Vela» (decorativa) | `cripta/m01:s12` |
| `Telor_room` | 8×8 | Tumba de Telor (decorativa) | `ttp/m08:s12` |
| `The_seat_of_power_room` | 6×5 | Sede del Poder (decorativa) | `congelado/m09:s12`, `congelado/m10:s20` |
| `Throne_room` | 5×6 | Salón del Trono (decorativa; jefe/trono en entidades) | `trowl/m06:s10`, `trowl/m10:s17` |
| `Tomb_room` | 4×8 | Tumba (decorativa) | `ttp/m11:s13` |
| `Treasure_room` | 3×4 | Habitación del Tesoro del Gremlin de Hielo (decorativa; sin tirada propia) | `congelado/m10:s26` |
| `Water_room_2x3` | 2×3 | Sala inundada de 2×3 (agua; decorativa) | `luna/m04:s14` |
| `Water_room_3x4` | 3×4 | Sala inundada de 3×4 (agua; decorativa) | `luna/m01:s23` |
| `Water_room_3x5` | 3×5 | Sala inundada de 3×5 (agua; decorativa) | `luna/m01:s8` |
| `Water_room_4x4` | 4×4 | Sala inundada de 4×4 (agua; decorativa) | `luna/m01:s6` |
| `Water_room_4x5` | 4×5 | Sala inundada de 4×5 (agua; decorativa) | `luna/m01:s3` |
| `Waterfall_room` | 6×7 | Cascada (decorativa) | `luna/m01:s12` |
| `Wicked_well_room` | 4×8 | Pozo / galería (decorativa) | `cripta/m04:s13` |
| `f104466152` | 2×2 | Rincón de jungla de 2×2 (Delthrak; terreno) | `delthrak/m12:s1` |
| `f69246520` | 4×1 | Tronco / pasillo de jungla de 4×1 (Delthrak; terreno) | `delthrak/m03:s14` |

> `Tablero.png` no es una ficha de habitación: es la textura completa del
> tablero común de 26×19 casillas.

El catálogo incluye también las cuatro carpetas nuevas de `images/Tiles/`
(408 fichas en total, con nombres únicos y tamaño calculado como
`round(píxel / 72)`):

| Carpeta | Prefijo en el catálogo | Fichas |
|---|---|---:|
| `Descent_2_Tiles/` | `Descent2_<archivo>` | 69 |
| `Dun/` | `Dun_<archivo>` | 95 |
| `Loke_Maps/` | `Loke_<subcarpeta>_<archivo>` | 154 |
| `Module_Tiles/` | `Module_<archivo>` | 32 |

Las dos páginas `Loke_Maps/Dungeon/Vol2/TEST/page_11.png` y `page_12.png`,
idénticas a las de `Vol2`, no se duplican en la paleta. Las fichas de
`Loke_Maps/Dungeon/Vol2/TEST/` de 3600×3600 px ocupan **50×50** casillas, por
lo que el editor admite mapas de hasta 64×64.

La interfaz gráfica carga los PNG/JPG de `images/Tiles/` **bajo demanda** y
recorta la porción correspondiente a cada casilla visible (con niebla de
guerra). El editor permite colocarlas desde la categoría **Losetas** de la
paleta (con vista previa translúcida, rotación con `R` y guardado en
`[ROOM_TILES]`).

---

# Anexo A — Referencia rápida de `[TILES]`

Cada carácter de `[TILES]` es una casilla. Todas las filas deben tener el mismo
ancho y el tablero se numera desde `(0,0)` arriba-izquierda.

## Símbolos

| ASCII | Tile | Significado |
|---|---|---|
| `#` | `Wall` | Muro/roca. Bloquea paso y visión. |
| `X` | `Blocked` | Roca/escombros/bloqueo. Bloquea paso y visión. |
| `.` | `Floor` | Suelo de pasillo (sala 0). |
| `1`…`9` | `Floor` | Suelo de la sala 1…9. |
| `A`…`Z` | `Floor` | Suelo de salas 10…35. `A`=10, `B`=11, `C`=12, **`D`=13**, `E`=14… |
| `a`…`z` | `Floor` | Suelo de salas 36…61. **No usar minúsculas para puertas.** |
| `+` | `Door` cerrada | Puerta de casilla antigua, cerrada. |
| `-` | `Door` abierta | Puerta de casilla antigua, abierta. |
| `S` | `SecretDoor` | Puerta secreta de casilla, oculta hasta buscarla. |
| `<` | `Stairs` | Escalera pisable. Un bloque 2×2, 5×1 o 3×1 cambia de arte automáticamente. |
| `^` | `Trap(Spear)` | Trampa de lanza. |
| `@` | `Trap(FallingBlock)` | Bloque que cae. |
| `!` | `Trap(SwingingAxe)` | Hacha oscilante (El Horror Congelado). |
| `=` | `Trap(PendulumTrigger)` | Péndulo cortante: activador dorado. |
| `&` | `Trap(PendulumArea)` | Péndulo cortante: zona plateada de efecto. |
| `~` | `Trap(Acid)` | Pozo de ácido. |
| `%` | `Trap(MovingBlock)` | Bloque movedizo especial (misión 13): no bloquea. |
| `P` | `Pit` oculto | Foso oculto; se descubre al buscar trampas. |
| `0` | `Pit` descubierto | Foso ya descubierto, aún sin identificar. |
| `o` | `Pit` abierto | Foso visible e identificado. |

> `D` ya **no** es una puerta: es la sala 13. Las puertas de casilla se
> escriben con `+`/`-`. Para puertas nuevas usa `[DOORS]`.

## Salas

- Una sala empieza en el primer carácter de sala que aparezca y se numera
  según el símbolo (`1`…`9`, `A`…, `a`…).
- El pasillo es la sala `0`.
- Las salas solo se comunican por puertas de borde, escaleras o enlaces.
- Los héroes no pueden terminar en la misma casilla salvo escalera, foso,
  salida `[EXIT]` o sitios indicados por una regla.

---

# Anexo B — Secciones del archivo

| Sección | Formato | Uso |
|---|---|---|
| `[MISSION]` | texto libre | Introducción que se muestra al empezar. |
| `[OBJECTIVE]` / `[OBJETIVO]` | texto libre | Objetivo siempre visible. |
| `[NOTES]` / `[NOTAS]` | texto libre | Notas de misión (Diario → Notas). |
| `[TILES]` | filas ASCII | Geometría. Obligatoria. |
| `[ENTITIES]` | líneas `Hero`, `Enemy`, `Ally`, `Npc`, `Furniture`, tesoros, `Wandering` | Todo lo que se coloca encima del tablero. |
| `[DOORS]` | `x, y, E\|S[, secreta][, doble]` | Puertas en bordes entre casillas (normales, secretas o dobles). |
| `[LOCK]` | `x, y, E\|S, objeto` | Puertas cerradas con llave. |
| `[EFFECT]` | bloques `clave = valor` | Efectos declarativos de misión. |
| `[STAIRS]` | `x, y, sala` | Casillas de escalera para inicio/salida. |
| `[TILE_ROT]` | `x, y, grados` | Giro visual opcional de escaleras/trampas/casillas. |
| `[TELEPORT]` / `[TELETRANSPORTE]` | `número, x, y` | Puertas mágicas numeradas (2–12; `2/12` compartida). |
| `[PORTAL]` / `[PORTALES]` | `ax, ay, bx, by` | Portal A → B de un solo sentido. |
| `[MINE_GOLD]` / `[ORO_MINA]` | `sala, cantidad` | Oro maldito de la mina. |
| `[TRAPDOOR]` / `[TRAMPILLA]` | `x1, y1, x2, y2` | Dos trampillas enlazadas. |
| `[TUNNEL]` / `[TUNEL]` | `x1, y1, x2, y2` | Túnel de hielo: enlace instantáneo. |
| `[EXIT]` / `[SALIDA]` | `x, y` | Casilla de salida de misión. |
| `[ROOM_NOTE]` / `[NOTA_SALA]` | `sala, texto` | Modal al revelar esa sala. |
| `[LABEL]` / `[LETRA]` | `x, y, texto` | Letra de plano solo visible con F2 (mentor). |
| `[ROOM_TILES]` / `[TILES_HABITACION]` | `sala, imagen[, tipo=, giro=, x/y/w/h, puertas=]` | Fichas de habitación con arte de `images/Tiles/`, rotación y reglas (Sala Giratoria). |
| `[NO_SHOP]` | sin líneas | No abrir tienda al terminar la misión. |
| `[WATER]` / `[AGUA]` | bloques `clave = valor` | Inmersión, respiración mágica/orbes, apnea, daño a Mente, dado extra de movimiento y chimenea azul. |
| `[BLACK_MARKET]` / `[MERCADO_NEGRO]` | sin líneas | Habilita el Mercado Negro entre misiones (equipo especial y venta a mitad de precio). |
| `[DISGUISE]` / `[DISFRAZ]` | sin líneas | Permite usar Fichas de Disfraz; `WanderingSinDisfraz, Raza` cambia el errante sin disfraz. |
| `[REPUTATION]` | número (o `inicial = N`) | Fichas de Reputación iniciales del grupo. |
| `[DARKNESS]` / `[OSCURIDAD]` | `radio = N`, `ambito = salas\|pasillos\|ambos`, `salas = 1;2`, `zonas = x,y; x,y`, `ataque = 2,1` o `magica = true` | Visión limitada a N casillas desde el héroe (en salas, pasillos o ambos) y penalización decreciente de dados al atacar a ciegas. |
| `[TRAPS]` | `x, y, tipo[, flags]` | Trampas con sala explícita; `indetectable` y destino de `desliz`. |

---

# Anexo C — `[ENTITIES]`: héroes y monstruos

## Héroes

```text
Hero, x, y, sala, raza, clase, arma[, hechizos]
```

- `arma`: nombre de arma o `-` para usar la inicial de la clase.
- `hechizos`: nombres separados por `;` (opcional; para mapas especiales).
- Razas habituales: `Human`, `Elf`, `Dwarf`.
- Clases válidas en el motor: `Barbarian`, `Dwarf`, `Elfo`, `Mage`, `Knight`,
  `Rogue`, `Monk`, `Bard`, `Druid`, `Warlock`, `WarriorPriest`, `Berserker`,
  `Explorer`. `Elf` se normaliza a `Elfo`.

Ejemplo:

```text
Hero, 2, 15, 8, Human, Barbarian, broad_sword
Hero, 3, 15, 8, Human, WarriorPriest, war_hammer
```

## Monstruos

```text
Enemy, x, y, sala, raza, clase, arma[, hechizos[, ataque]][, overrides]
```

- `clase` es una etiqueta de rol (`Warrior`, `Minion`, `Mage`, `Archer`…).
- `arma`: `-` o un arma del catálogo.
- `hechizos`: lista separada por `;` (Terror).
- `ataque` posicional: número de dados.
- `overrides` se explican en el Anexo F.

Razas reconocidas (claves normalizadas):

`Goblin`, `GoblinArcher`, `Orc`, `OrcArcher`, `Skeleton`, `SkeletonArcher`,
`SkeletonWarrior`, `Zombie`, `Mummy`, `Abomination`, `ChaosWarrior`,
`ChaosSorcerer`, `TerrorWarrior`, `Gargoyle`, `Fimir`, `OgreWarrior`,
`OgreChampion`, `OgreCommander`, `OgreLord`, `OgreMercenary`, `PolarWarBear`,
`GiantWolf`, `GiantSpider`, `Spider`, `Serpent`, `Yeti`, `StoneTroll`,
`Minotaur`, `Golem`, `Specter`, `DreadCultist`, `Liche`, `Ghoul`, `Cyclops`,
`Medusa`, `Dragon`, `Beholder`, `Kraken`, `Balrog`, `Tiamat`, `Nazgul`,
`Wendigo`, `Skaven`, `Banshee`, `Assassin`, `Archimage`, `HighMage`,
`Nigromante`, `LizardmanWarrior`, `LizardmanSpear`, `ElvishArcher`,
`ElvishWarrior`, `OrcShaman`, `GiantApe`.

> Si una raza no existe, usa la más cercana y documenta la aproximación en un
> comentario. No inventes estadísticas.

## Errante

```text
Wandering, Orco
Wandering, Esqueleto, Momia
```

El motor usa la primera raza como errante principal.

---

# Anexo D — `[ENTITIES]`: muebles

```text
Furniture, x, y, sala, nombre, símbolo, ancho, alto[, bloquea_visión][, trampa][, giro=0|90|180|270]
```

- `nombre` decide el arte y, si existe, el tamaño canónico.
- `símbolo` es el glifo de reserva (1 carácter). Para la escalera larga usa
  `E` o `<`; el arte se elige por el nombre.
- `bloquea_visión`: `true`/`false` (opcional).
- `trampa`: `Nombre:daño` (opcional), por ejemplo `Aguja envenenada:1`.
- `giro`: rotación visual en grados (opcional).

Tamaños canónicos:

| Nombre | Tamaño |
|---|---|
| `Mesa` | 3×2 |
| `Mesa de hechicero` / `Mesa del brujo` | 3×2 |
| `Mesa arcana` / `Altar arcano` | 3×2 |
| `Cofre` | 1×1 |
| `Sarcófago` / `Tumba` / `Ataúd` | 3×2 |
| `Trono` | 1×1 |
| `Trono grande` | 2×1 |
| `Chimenea` / `Fogata` | 3×1 |
| `Hoguera` (antes `Brasero`) | 2×2 |
| `Armario` / `Aparador` | 3×1 |
| `Estante` / `Librería` / `Biblioteca` | 3×1 |
| `Potro` / `Potro de tortura` | 3×2 |
| `Armero` / `Armería` / `Estante de armas` | 3×1 |
| `Prisión arcana` | 3×2 |
| `Banco del alquimista` / `Mesa del alquimista` | 3×2 |
| `Forja` / `Forja enana` | 3×1 |
| `Roca` / `Piedra` / `Escombros` | 1×1 |
| `Borde` / `Acantilado` | 8×1 |
| `Escalera corta` | 3×1 |
| `Escalera larga` | 5×1 |
| `Pino` / `Pino nórdico` | 1×1 |
| `Pino grande` / `Pino nórdico grande` | 2×2 |

Los árboles, las estatuas (`Estatua`, `Estatua ofrenda` —decorativa, sin efecto— y `Estatua maldita (peligro)`) y las
columnas (`Columna`) se colocan desde la categoría **Muebles** del editor y se
exportan como `Furniture` sólidos (bloquean paso y visión). La paleta ya no
duplica Altar, Tumba real, Columna inestable, Estatua maldita ni la antigua
Hoguera: `Altar`, `Tumba real`, `Columna inestable`, `Estatua maldita` y
`Brasero` se siguen aceptando como alias legados al cargar mapas antiguos.

Otros nombres con arte (Barrica, Estatua, Pozo, Red, Crisálida, Portal,
Palanca, Yunque, Lava, Estanque, Cuenca, Niebla del caos, Bruma mortal,
Huesos de la jungla, Muro de fuego/hielo/piedra, Núcleo de cristal/fuego,
Pico, Abrojos…) usan el ancho/alto escritos en el mapa.

> Una escalera **jugable** son tiles `<` seguidos. Una `Escalera larga` como
> `Furniture` es decorativa y bloquea el paso.

---

# Anexo E — Tesoros y objetos

## Tesoro

```text
Treasure, sala, etiqueta, oro[, poción]
```

- `oro` debe ser numérico. `0` = cofre vacío/nada de valor.
- La `poción` opcional debe existir en el catálogo.

## Pergamino

```text
Scroll, sala, etiqueta, hechizo
```

El nombre del hechizo debe existir en el catálogo (`Bola de Fuego`, `Valentía`,
`Piel de Roca`, `Cura Corporal`, `Tempestad`…).

## Arma

```text
Weapon, sala, etiqueta, arma
```

`arma` debe coincidir con un nombre del catálogo (Anexo G).

## Armadura

```text
Armor, sala, etiqueta, id
```

Ids: `helmet`, `shield`, `mail`, `bracers`, `plate`, `borin`.

## Artefacto

```text
Artifact, sala, etiqueta, id
```

Ids: `retorno` (Anillo del Retorno), `estrella` (Estrella de Occidente),
`hechizos` (Anillo de Hechizos), `relicario_sigmar` (El Relicario de Sigmar).

## Equipo especial

```text
Equipment, sala, etiqueta, id[, cantidad]
```

Ids actuales: `abrojos`, `smoke_bomb`, `reagent_case`, `water_orb`, `tools`,
`bandolier`, `holy_water` (Frasco de Agua Bendita) y `sales_estimulantes`
(Frasco de Sales Estimulantes).

## Reactivo

```text
Reagent, sala, etiqueta, id
```

Ids: `flor_misteriosa`, `planta_sagrada`, `ingrediente_desconocido`.

---

# Anexo F — Overrides de monstruos

Se escriben como `clave=valor` después dos campos posicionales:

| Clave | Efecto |
|---|---|
| `ataque=` / `atk=` | Dados de ataque |
| `defensa=` / `def=` | Dados de defensa |
| `cuerpo=` / `pc=` | Puntos de Cuerpo |
| `mente=` / `pm=` | Puntos de Mente |
| `mov=` / `movimiento=` | Movimiento fijo |
| `nombre=` / `name=` | Nombre propio (inmune al aturdimiento) |
| `terror=` / `hechizos_terror=` | Hechizos de Terror separados por `;` |
| `inmune_fuego=1` | Inmune al fuego |
| `huida=x:y` | Destino de Huida Fugaz |
| `inerte=1` | Gárgola-estatua inerte |
| `botin=arma` | Suelta esa arma al morir |
| `artefacto=id;id2` | Suelta esos artefactos al morir (pila de botín) |
| `solo_filo=1` | Solo el Filo del Espíritu le daña |
| `permite_fuego=1` | Con `solo_filo=1`: también Fuego de la Ira y Bola de Fuego |
| `permite_daga=1` | Con `solo_filo=1`: también Daga Mágica Arrojadiza |

Ejemplo:

```text
Enemy, 24, 4, 5, ChaosSorcerer, Mage, -, -, nombre=El Señor de los Brujos, ataque=5, defensa=6, cuerpo=4, mente=6, mov=10, terror=Bola en Llamas;Miedo;Dominación, solo_filo=1
```

---

# Anexo G — Catálogo de armas

| Arma | Dados | Notas |
|---|---:|---|
| `Daga` | 1 | Arrojadiza; se pierde al lanzar. |
| `Hacha Enana` | 2 | Arrojadiza. |
| `Espada Corta` | 2 | — |
| `Espada Ancha` | 3 | — |
| `Espada Larga` | 3 | Diagonal. |
| `Hacha Pequeña` | 2 | — |
| `Hacha de Batalla` | 4 | No combina con Escudo. |
| `Estoque` | 2 | Diagonal. |
| `Varita` | 3 | A distancia; solo Bruja. |
| `Bastón` | 1 | Diagonal. |
| `Arco` | 2 | A distancia. |
| `Ballesta` | 3 | A distancia; no adyacente. |
| `Azote de Orcos` | 2 | 4 dados contra orcos. |
| `Báculo Mágico` | 1 | — |
| `Filo del Espíritu` | 3 | 4 dados contra muertos vivientes. |
| `Martillo de Guerra` | 3 | Contundente (escudos/aturdimiento). |

---

# Anexo H — Armaduras, pociones y artefactos

## Armaduras (`Armor`)

| Id | Nombre | Efecto |
|---|---|---|
| `helmet` | Yelmo | +1 defensa; no Mago |
| `shield` | Escudo | +1 defensa; no Mago; no con Bastón/Hacha de Batalla |
| `mail` | Cota de Malla | +1 defensa; no Mago |
| `bracers` | Brazaletes | +1 defensa |
| `plate` | Coraza | +2 defensa; 1 dado de movimiento |
| `borin` | Armadura de Borin | +2 defensa sin ralentizar; no Mago |

## Pociones (`Treasure` con campo poción)

`Poción curativa`, `Poción de curación`, `Poción de curación mayor`,
`Poción heroica`, `Poción de defensa`, `Poción de fuerza`,
`Poción de velocidad`, `Poción de magia`, `Poción de sabiduría ancestral`,
`Elixir de pasos de araña`, `Poción de sangre de serpiente`.

## Artefactos (`Artifact`)

`retorno`, `estrella`, `hechizos`.

---

# Anexo I — Enlaces especiales

- `[TRAPDOOR] x1,y1,x2,y2`: trampilla con caída, 1 PC y trepar.
- `[TUNNEL] x1,y1,x2,y2`: túnel de hielo, traslado sin daño.
- `[EXIT] x,y`: salida; todos los héroes vivos deben llegar.
- `[ROOM_NOTE] sala,texto`: modal al revelar la sala.
- `[LABEL] x,y,texto`: letra de mentor; solo visible con F2.
- `[EFFECT]`: efectos declarativos (llaves, banderas, invocaciones, objetivo).
- `[ROOM_TILES]`: fichas de habitación de expansión (`sala, imagen[, tipo=giratoria, giro=0|90|180|270, puertas=...]`).
- `[NO_SHOP]`: sin tienda al terminar.

---

# Anexo J — Plantilla mínima

```text
# Título de la misión

[MISSION]
Texto de introducción.

[OBJECTIVE]
Objetivo concreto.

[TILES]
##########
#1......2#
#........#
##########

[ENTITIES]
Hero, 1, 1, 1, Human, Barbarian, broad_sword
Enemy, 8, 2, 2, Goblin, Minion, -

[DOORS]
4, 0, S
5, 0, S

[EXIT]
8, 2

[ROOM_NOTE]
2, El primer héroe que entre aquí lee esta nota.

[LABEL]
1, 1, A
8, 2, B
```
