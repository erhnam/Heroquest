# Reglas de referencia — HeroQuest (base del proyecto)

Fuente: `pdf/Reglas.pdf` — *Libro de Reglas HeroQuest* (F2847, 24 páginas).
Este documento resume las reglas que el motor **debe** cumplir. Si el código y este
documento discrepan, manda este documento (y el PDF original).

> Convención: `[R]` = regla extraída del PDF. `[D]` = decisión de implementación
> cuando el PDF no entra en detalle (cartas de hechizo, tabla de monstruos, etc.).

---

## 1. Estructura de la partida

- `[R]` La partida la forman **4 héroes**: Bárbaro, Enano, Elfo y Mago.
- `[R]` Cada héroe tiene Puntos Corporales (body) y Puntos Mentales (mind).
- `[R]` Orden de juego: héroes en sentido horario; después de **todos** los héroes
  actúa Zargon (todos los monstruos). Se repite hasta completar la misión.
- `[MESA]` Cada héroe dispone de **dos acciones por turno** y puede hacerlas en
  el orden que quiera:
  - moverse y atacar, o atacar y moverse;
  - atacar y buscar (si no hay monstruos en la habitación), o buscar y atacar;
  - moverse y buscar (si no hay monstruos en la habitación), o buscar y moverse;
  - moverse/lanzar un hechizo o pergamino, etc., respetando una única acción
    principal y una única búsqueda por turno.
  - No puede moverse parcialmente, actuar y volver a moverse (salvo Marejada).
  - Puede no moverse, no actuar, o ninguna de las dos.
- `[MESA]` El movimiento cuenta como una de las dos acciones; atacar, lanzar un
  hechizo o **pergamino**, usar una habilidad u objeto cuenta como acción
  principal (máximo una por turno); buscar tesoro, puertas secretas o trampas
  cuenta como acción de búsqueda (máximo una por turno). Combinar las tres
  (p. ej. mover + atacar + buscar) no está permitido.
- `[MESA]` **Beber una poción no consume acción** y puede hacerse en cualquier
  momento del turno, incluso después de gastar las dos acciones (el turno se
  mantiene abierto mientras queden pociones para beber o hasta pulsar Fin).
- `[R]` Una acción puede incluir varios ataques si un objeto o carta lo permite
  (ver Anexo D).
- `[R]` Cada monstruo puede moverse y atacar, o atacar y moverse, pero no partir
  el movimiento alrededor de la acción. **Por defecto** ataca una vez por turno;
  habilidades, expansiones, cartas u objetos pueden aumentar el número de ataques
  (ver Anexo D).
- `[R]` La misión se gana al cumplir el objetivo **y volver a la Escalera**.
  Se pierde si mueren los cuatro héroes.

## 2. Movimiento

- `[R]` El movimiento del héroe se determina tirando **2 dados rojos** (2d6).
  Se puede mover menos de lo tirado.
- `[MESA]` El turno **siempre empieza con el movimiento sin tirar**: el jugador
  decide cuándo tirar los dados (tecla M / botón Mover en gfx, tecla 1 en
  TUI; `+`/`-` ajustan los dados entre 1 y 8) y antes puede **actuar, buscar
  o beber una poción** (gratis). Sin enemigos descubiertos y con tirada
  estándar (2 dados), andar equivale a **mover 8 sin tirar**; con enemigos a
  la vista hay que tirar. Coraza (1 dado) y Velocidad/Ráfaga (4 dados) tiran
  siempre al andar. Terminar el turno sin tirar pierde el movimiento.
- `[R]` **Mínimo gratis:** cada dado de movimiento garantiza 1 casilla, así que
  se puede andar sin tirar 2 casillas con dos dados, o 1 con Coraza o con
  cualquier efecto que limite a un dado. Al intentar pasar de ese mínimo se
  tira; la tirada marca el **total** del turno y se descuentan los pasos ya
  andados (si anduviste 2 y sacas 8, te quedan 6). La interfaz gráfica abre
  la tirada en cuanto se agota el mínimo, también si el jugador suelta el
  arrastre justo en ese límite.
- `[R]` Se mueve **casilla a casilla**, solo en ortogonal. **Nunca en diagonal**.
- `[R]` No se puede atravesar paredes, casillas bloqueadas ni puertas cerradas.
- `[R]` Se puede atravesar la casilla de otro héroe, pero **no compartir casilla**
  con otro héroe o monstruo, salvo en la **Escalera** o en una **Trampa de Foso**.
- `[R]` Solo héroes: pueden **pasar por encima de otros héroes**, pero no pueden
  terminar su movimiento compartiendo casilla (salvo Escalera o Foso). Los
  monstruos **bloquean** el paso (no se puede pasar sobre ellos).
- `[R]` Solo se entra a las habitaciones por las puertas.
- `[R]` El botín de un héroe muerto queda en su casilla si hay otro héroe vivo en
  la habitación; recogerlo es gratis (no es acción). Sin compañeros, se pierde.
- `[R]` Mirar por un pasillo/puerta abierta y **abrir una puerta no son acciones**
  y no consumen movimiento. Un héroe puede abrir una puerta estando adyacente y
  seguir moviéndose. Las puertas, una vez abiertas, no se cierran.
- `[R]` Los monstruos **no pueden abrir ni cerrar puertas**.
- `[R]` Los monstruos usan un **movimiento fijo máximo** por turno (Tabla de
  Monstruos), no dados, y no están obligados a usarlo entero.
- `[R]` Los monstruos no se mueven ni atacan en diagonal.

## 3. Línea de visión (LOS)

- `[R]` Un objetivo es visible si se puede trazar una línea recta desde el centro
  de la casilla del observador hasta el centro de la casilla objetivo **sin cruzar**
  una pared, una puerta cerrada, un héroe o un monstruo.
- `[R]` Tocar esquinas o bordes de una pared no bloquea la línea.
- `[R]` Los monstruos no bloquean la línea de visión al colocar una habitación.
- `[D]` Los muebles **no** bloquean la línea de visión (el PDF solo cita paredes,
  puertas cerradas y miniaturas); sí bloquean el movimiento.
- `[R]` Andar contra una puerta cerrada equivale a abrirla y atravesarla (la
  apertura es gratis, no consume casilla). La tecla `O` abre sin moverse.
- `[R]` Al abrir una puerta se coloca la habitación **entera**: se revelan todas
  sus casillas y se ponen en el tablero todos sus monstruos, cofres, muebles y
  objetos, aunque no se vean por línea de visión. Los corredores, en cambio, se
  descubren solo por línea de visión, tramo a tramo.
- `[D]` Al explorar se muestra el tramo visto con su contorno (muros y puertas
  adyacentes); el interior de las salas solo se ve al abrir su puerta.
- `[D]` Para **descubrir el mapa** las miniaturas no tapan la vista (solo paredes
  y puertas cerradas). Para **hechizos y ataques** sí bloquean, como dice el
  manual.
- `[D]` Una sala se coloca (y revela entera) con un héroe dentro o con una
  puerta abierta; mirarla por una esquina o rendija no la muestra.
- `[R]` Las trampas y puertas secretas **no** se revelan al mirar.

- `[R]` **Inconsciente por 0 Puntos Mentales** (Packs de Misión): un héroe con
  0 PM no muere: mueve con **1 dado rojo**, ataca con **1 dado de combate** y
  defiende con **2 dados de combate**. Armas, armadura y artefactos no suben
  esos dados; los hechizos y pergaminos temporales sí. Al recuperar Mente
  vuelve a la normalidad con todo su equipo.

## 4. Las seis acciones del héroe

1. **Atacar**
2. **Lanzar un hechizo**
3. **Buscar tesoros**
4. **Buscar puertas secretas**
5. **Buscar trampas**
6. **Desactivar trampas**

### 4.1 Atacar

- `[R]` Se ataca a un monstruo **adyacente** (ortogonal), salvo armas que permitan
  diagonal o ataque a distancia.
- `[R]` Solo se ataca con **un arma a la vez**.
- `[R]` Por defecto se ataca **una vez por acción/turno**. Habilidades de monstruos
  (p. ej. el Oso Polar de Guerra), cartas u objetos pueden permitir **dos o más
  ataques**; el motor los resuelve como una secuencia dentro de la misma acción.
- `[R]` Se tira el número de **dados de ataque** del arma. Cada **calavera** = 1 golpe.
- `[R]` El monstruo defiende con sus dados de defensa; cada **escudo negro** bloquea
  un golpe. Si no saca calaveras, el ataque falla y no se defiende.
- `[R]` Si el monstruo sobrevive al ataque, **no contraataca en el acto**: su
  ataque llega en el turno de Zargon (el siguiente).
- `[R]` Un monstruo muere al llegar a 0 Puntos Corporales y se retira del tablero.
- `[R]` **Armas contundentes (Martillo de Guerra):** impactan con **escudos**
  (blancos y negros) en vez de calaveras. Cada escudo blanco no bloqueado = 1
  Punto de Cuerpo; cualquier escudo negro no bloqueado deja al defensor
  **aturdido** en su próximo turno (no mueve ni ataca). El defensor bloquea
  primero los blancos y después los negros. Las criaturas con nombre propio y
  las grandes son inmunes al aturdimiento.

### 4.2 Lanzar un hechizo

- `[R]` Solo Elfo, Mago y Sacerdote Guerrero (y monstruos con Hechizos de Terror) lanzan hechizos.
- `[R]` El objetivo debe ser **visible** (LOS).
- `[R]` El hechizo se lanza en el turno del lanzador y consume su acción.
- `[MESA]` Lanzar un **pergamino de hechizo** cuenta como una acción (como
  lanzar un hechizo), no es gratis.
- `[R]` Cada hechizo puede lanzarse **una sola vez por misión**; después se descarta.
- `[R]` Al terminar la misión con éxito, los hechizos se recuperan.
- `[R]` Al empezar cada misión, el Elfo elige **un grupo elemental** (3 hechizos)
  o **3 hechizos élficos**. Si elige un elemento, el Mago recibe automáticamente
  los otros 3 grupos. Si no hay Elfo o elige élfico, el Mago **elige 3 de los
  4 grupos elementales**.
- `[R]` El Sacerdote Guerrero elige **3 de sus 7 Plegarias** al empezar cada
  misión.
- `[D]` El PDF no incluye las cartas de hechizo. El catálogo y efectos concretos
  están en el Anexo B y se consideran provisionales hasta disponer de las cartas.

### 4.3 Buscar tesoros

- `[R]` Solo en habitaciones, nunca en pasillos.
- `[R]` La habitación no puede estar ocupada por monstruos.
- `[R]` Cada héroe puede buscar **una vez por habitación**.
- `[R]` No se mueve la figura mientras se busca.
- `[D]` El nivel actual no define tesoros; el motor informa de que no encuentra nada
  y marca la habitación como registrada.

### 4.4 Buscar puertas secretas

- `[R]` Solo si **no hay monstruos visibles** para el héroe.
- `[R]` Se buscan en la habitación o pasillo donde está el héroe.
- `[R]` Revela las puertas secretas (ficha), pero **no** las abre.
- `[R]` La puerta se abre al moverse junto a ella y declararlo; una vez abierta,
  no se cierra.

### 4.5 Buscar trampas

- `[R]` Solo si **no hay monstruos visibles** para el héroe.
- `[R]` Se buscan en la habitación o pasillo donde está el héroe.
- `[R]` Revela qué casillas tienen trampa, pero **no las activa ni las desactiva**.
- `[R]` Los monstruos no activan trampas ocultas.

### 4.6 Desactivar trampas

- `[R]` Hay que **conocer la ubicación** de la trampa (descubierta).
- `[R]` El Enano puede desactivar sin herramientas. Los demás necesitan un
  **Conjunto de Herramientas**.
- `[R]` Antes de moverse se anuncia; el héroe **se mueve a la casilla de la trampa**
  y tira 1 dado de combate.
- `[R]` Enano: si saca **escudo negro**, cae en la trampa; con cualquier otra cara,
  la desactiva.
- `[R]` No Enano (con herramientas): si saca **calavera**, cae en la trampa;
  con escudo blanco o negro, la desactiva.
- `[R]` Una trampa desactivada desaparece y la casilla queda normal.

## 5. Trampas

### 5.1 Trampa de foso (Pit)

- `[R]` Al entrar: caes, **1 Punto Corporal** de daño y **termina el turno**.
- `[R]` El foso queda en el tablero **para siempre**; no se puede desactivar ni
  quitar una vez activado.
- `[R]` Se puede **saltar**.
- `[R]` En el foso: atacar/defender con **1 dado menos** (mínimo 1).
- `[R]` En el foso se pueden buscar tesoros o puertas secretas como si fuera una
  habitación independiente. `[D]` Cada foso cuenta como zona propia (una
  búsqueda por foso).
- `[R]` Se puede salir en el turno siguiente (movimiento normal).
- `[R]` Los monstruos siempre saltan los fosos con éxito. Si entran voluntariamente,
  no sufren daño (pero siguen la penalización de combate en el foso).

### 5.2 Trampa de lanza (Spear)

- `[R]` Al entrar: tira 1 dado de combate.
  - **Calavera**: 1 Punto Corporal de daño y termina el turno.
  - **Escudo blanco o negro**: esquiva y puede **continuar el movimiento**.
- `[R]` La trampa **desaparece para siempre** al dispararse (haya impacto o no).

### 5.3 Trampa de bloque movedizo (Falling Block)

- `[R]` Al entrar: el techo se derrumba. Tira **3 dados de combate**; cada calavera
  = 1 Punto Corporal de daño. **No se puede defender.**
- `[R]` La casilla queda **bloqueada para siempre**; no se puede desactivar ni saltar.
- `[R]` Después, el héroe queda sobre los escombros y debe salir a una casilla
  **adyacente vacía** (avanzar o retroceder) y **termina el turno**.
  `[D]` El motor lo impone: solo puede moverse, y al salir el turno termina.

### 5.4 Trampas nuevas de expansiones

`[D]` Mecánicas de The Frozen Horror (hacha oscilante) y Against the Ogre Horde
(Péndulo Cortante), según `docs/fuentes/expansiones-07-11.md` y
`docs/fuentes/expansiones-02-06.md`.

| Trampa | Mapa | Al entrar | Después |
|---|---|---|---|
| Hacha oscilante | `!` | Tira 2 dados; 1 daño por calavera | Si no hay daño, sigues moviéndote; desaparece siempre |
| Péndulo cortante (activador dorado) | `=` | Zargon tira 2 dados de Ataque; todos los Héroes en la zona (incluido el activador) tiran Defensa como de costumbre | Persiste hasta ser desarmado; se descubre al buscar Trampas en la zona del activador |
| Péndulo cortante (zona plateada) | `&` | No activa la trampa por sí sola | Recibe el ataque cuando se pisa una casilla dorada `=` conectada |
| Pozo de ácido | `~` | 2 de daño, fin de turno | Permanece (como un foso); se puede saltar |

### 5.5 Arenas movedizas, deslizamiento y trampas indetectables

- **Arenas movedizas** (`TrapType::Quicksand` / `[TRAPS] arenas`): al entrar
  se tira 1 Dado de Combate. Escudo Negro = salta con éxito; cualquier otro
  resultado = el Héroe se hunde, descarta dos objetos (artefactos, pociones,
  pergaminos, armadura o arma), queda en la casilla y termina el turno.
- **Deslizamiento forzado** (`TrapType::Slide` / `[TRAPS] x, y, desliz, tx, ty`):
  al pisar la casilla el Héroe se desliza hasta el destino o la última casilla
  libre anterior, con movimiento terminado pero acción todavía disponible. Si
  el camino choca con otra figura tira 2 dados de combate. No se puede desarmar.
- **Trampas indetectables**: el indicador `indetectable` impide que Buscar
  Trampas o la Visión las revelen; siguen activándose al pisarlas. La trampa
  de Monstruo Errante ya es indetectable.
- **Bloques que se derrumban**: ver la Trampa de bloque movedizo (§5.3); los
  alias `escombros`/`derrumbar` usan la misma regla.
- La **oscuridad** (`[DARKNESS]`) puede limitar la línea de visión a N casillas
  (`radio = N`) y aplicar penalización decreciente a los ataques a ciegas
  (`ataque = 2,1` o `magica = si`: -2 dados el primer ataque, -1 el segundo).

### 5.6 Trampa de cofre o mobiliario

- `[R]` Solo se activa al buscar tesoro sin buscar antes trampas.
- `[R]` Sufre el efecto indicado por la misión y termina el turno.
- `[D]` Formato de mapa: `Furniture,x,y,sala,nombre,símbolo,w,h[,bloquea_vision][,Trampa:daño]`.
  Ejemplo: `Furniture,7,3,2,Sarcofago,C,1,1,true,Aguja envenenada:1`.
- `[D]` Buscar Trampas revela qué mueble parece peligroso; Desactivar se hace
  desde una casilla adyacente (mismas reglas de dados); el héroe no entra en el mueble.

## 6. Saltar una trampa

- `[R]` Deben quedar **al menos 2 casillas de movimiento**.
- `[R]` Se salta a una casilla **adyacente desocupada al otro lado**.
- `[R]` Tira 1 dado de combate:
  - **Calavera**: activas la trampa (sufres su daño) y terminas el turno en ella.
  - **Cualquier otra cara**: saltas con éxito, gastas 2 movimientos y puedes seguir.
- `[R]` Un bloque movedizo ya activado **no se puede saltar**.
- `[R]` Los monstruos siempre saltan con éxito.

## 7. Combate (detalle)

- `[R]` Héroe atacante: dados del arma; cada calavera = golpe.
- `[R]` Monstruo atacante: dados de ataque de la Tabla de Monstruos; cada calavera = golpe.
- `[R]` Defensa de héroe: **2 dados** por defecto (menos en foso o por hechizos;
  más con armadura). Cada **escudo blanco** bloquea un golpe.
- `[R]` Defensa de monstruo: dados de defensa de la Tabla; cada **escudo negro**
  bloquea un golpe.
- `[R]` Si un héroe recibe más golpes que escudos, pierde 1 Punto Corporal por golpe.
- `[R]` Si los Puntos Corporales llegan a 0, el héroe muere y sale de la misión.
- `[R]` Poción/Hechizo curativo inmediato pueden salvarlo: beber es gratis y
  puede hacerse al llegar a 0. `[D]` El motor bebe la mejor poción
  automáticamente; el hechizo debe lanzarlo el propio héroe en su turno si aún
  no ha actuado.
- `[R]` Un monstruo que sobrevive a un ataque ataca normalmente en el turno de
  Zargon siguiente; no hay contraataque inmediato.

## 8. Turno de Zargon (monstruos)

- `[R]` Actúan **todos** los monstruos del tablero.
- `[R]` Cada monstruo: moverse y atacar, o atacar y moverse. Un ataque por turno.
- `[D]` La interfaz muestra y resuelve **todas las tiradas del héroe** (ataque,
  defensa y movimiento) antes de ejecutar la fase de Zargon. Los monstruos no
  se mueven ni atacan mientras haya dados o modales pendientes, así que no se
  recibe daño a mitad de la fase de ataque del héroe.
- `[R]` Movimiento máximo fijo según tabla; no es obligatorio usarlo entero.
- `[R]` Los monstruos **no pueden**:
  - buscar tesoros, puertas secretas ni trampas;
  - moverse o atacar en diagonal;
  - saltar héroes;
  - atravesar paredes;
  - abrir o cerrar puertas;
  - compartir casilla (salvo Escalera o Foso).
- `[R]` Los monstruos no activan trampas ocultas.
- `[R]` Los monstruos con Hechizos de Terror pueden lanzarlos contra un héroe visible,
  una vez por misión. `[D]` Pendiente de datos de cartas.

## 9. Muerte y final de misión

- `[R]` Un héroe muerto queda fuera el resto de la misión; puede volver como nuevo
  personaje en la siguiente.
- `[R]` Sus objetos pueden recogerse si hay otro héroe en la misma habitación;
  si no, se pierden.
- `[R]` Al llegar a 0 Puntos Corporales, el héroe puede salvarse de inmediato:
  primero bebe solo su mejor poción curativa; si no tiene (o no basta), se lanza
  su mejor curación sin usar; si tampoco, gasta un pergamino de curación. Solo
  si nada lo levanta, muere.
- `[R]` La misión se completa al lograr el objetivo y volver a la **Escalera**.
- `[R]` Entre misiones se restauran cuerpo/mente y se recuperan los hechizos.

---

## 10. Tesoro, equipo y campaña

- `[R]` El tesoro solo está en habitaciones sin monstruos; cada héroe registra
  cada habitación una sola vez. Casi la mitad de las cartas son peligros.
- `[R]` Las cartas de peligro y monstruo errante **vuelven al mazo**; oro y
  pociones se retiran hasta la siguiente misión.
- `[R]` El monstruo errante aparece junto al buscador y lo **ataca de inmediato**;
  después permanece en el tablero.
- `[R]` Beber pociones y recoger cosas **no son acciones** (teclas `p` y `t`).
- `[R]` Entre misiones se visita la Armería/Alquimista con el oro acumulado
  (tecla `n` para avanzar a la siguiente misión).
- `[D]` Mazo provisional de 24 cartas en `src/game/treasure.rs`. Formato
  personalizado en `maps/treasure.txt` (ver Anexo E); si existe, sustituye al
  provisional. Cuando el usuario aporte los mazos oficiales se vuelcan ahí.

## 11. Hechizos de Terror (Zargon)

- `[R]` Solo ciertos monstruos (Hechicero del Caos, Gárgola jefa) los lanzan,
  contra héroes visibles, un solo uso por misión (salvo `a voluntad`), en lugar
  de atacar.
- `[R]` Los 12 oficiales (`src/game/terror.rs`, textos en
  `docs/fuentes/sistema-base.md` §5): Tempestad, Invocar Muertos Vivientes,
  Invocar Orcos, Dormir, Oxidación, Rayo Mortífero, Bola en Llamas, Nube de
  Terror, Dominación, Huída Fugaz, Miedo y Tormenta de Fuego.
- `[R]` Expansiones modeladas en el motor: Horrores Congelados (Escalofrío,
  Tormenta de Hielo, Patinar, Calma, Congelación Mental, Muro de Hielo),
  Maga del Espejo (Contrahechizo, Espejo Mágico, Estallido Mental, Invocar
  Lobos, Maldición del Hombre Lobo, Reanimación, Restaurar Terror), Luna del
  Terror (Canalizar el Terror, Agarre Trepador, Invocar Espectros, Luces del
  Terror), Horda del Ogro (Explosión Mental, Parálisis Mental, Subyugación),
  Cripta de la Oscuridad Perpetua (Aliento Ácido) y jefes únicos:
  - **Magrian**: Terror, Consumir Magia, Reflexión y Alterar Realidad
    (además de Nube de Terror, Miedo, Tormenta de Fuego, Dominación, Dormir y
    Aliento Ácido).
  - **Gruzbella Mano de Martillo**: fases Valerosa (5/4/6/5/4) → Decidida
    (7/5/5/5/4) → Temeraria (8/6/1/5/4); Romper (termina un hechizo activo),
    Resistir (ignora todo el daño de un ataque) y Desviar (redirige un ataque
    a un Héroe en 10 casillas), cada una una vez por misión.
  - **Kessandria**: Nube del Caos (paraliza a los Héroes de la habitación y
    les quita 1 PM); **Tormuk / Gárgola**: Orden Imperiosa (domina a un Héroe
    hasta el final del turno del lanzador).
- `[R]` Un monstruo que sobrevive a un ataque puede lanzar Terror en su turno de
  Zargon como cualquier otro monstruo.
- `[R]` Los Espectros y Apariciones son etéreos: los Héroes les aciertan con
  escudos negros salvo artefactos o hechizos, y Canalizar el Terror se lanza a
  voluntad.

## 11.1 Reglas de expansión (agua, disfraces, tienda, aliados)

- **Agua (`[WATER]`)**: inmersión total o por salas; respiración mágica o
  mediante Orbe de Respiración Acuática; apnea (al agotarse, daño a Cuerpo);
  daño a Mente opcional; +1 Dado Rojo de movimiento; chimenea azul que
  restaura Mente una vez por Héroe.
- **Gremlin de Hielo**: al atacar a un Héroe o al buscar tesoros puede robar
  un objeto al azar; si es atacado huye con el botín. El Gremlin enjaulado se
  rinde y entrega la Ballesta.
- **Aliados animales**: se reclutan gratis antes de la misión (solo o con
  menos de 4 Héroes), máximo uno por Héroe; no usan equipo ni reciben tesoros,
  actúan justo después de su Héroe y se reasignan si el dueño cae. Como acción,
  un Héroe adyacente puede administrarles una poción si ni él ni el aliado
  están adyacentes a un Monstruo (`Action::AdministerPotion`).
- **Mercenarios (`Mercenary`)**: se contratan en la tienda entre misiones y
  solo si su carta está en el `CardPool`. El Horror Congelado y La Luna del
  Terror aportan 8 cartas: El Ballestero, La Alabardera, El Espadachín, La
  Exploradora, Taladora, Guja, Exploradora y Ballestera. Aparecen junto a su
  Héroe al iniciar la misión, actúan después del turno de su dueño (movimiento
  automático y ataque), pueden abrir puertas, los Monstruos sí pueden
  atacarlos (los aliados animales siguen sin ser objetivo) y si sobreviven a
  la misión quedan registrados como supervivientes. El Ballestero/Ballestera
  usan Ballesta (sin disparo adyacente salvo la Ballestera, que usa Espada
  Ancha); Alabardera/Guja atacan en diagonal; Exploradora/Exploradora tienen
  la habilidad de desactivar trampas del Enano.
- **Cuerno de Guerra de Mando (`cuerno_guerra`)**: una vez por misión, como
  acción, el Héroe puede hacerlo sonar si hay mercenarios en su misma
  habitación: esos mercenarios actúan inmediatamente después de su turno con
  +2 Dados Rojos de movimiento. Además, si un mercenario controlado por un
  Héroe con el Cuerno sobrevive a una misión, puede renovarse con ese Héroe
  por la mitad de su tarifa (redondeada hacia abajo).
- **Mercado Negro (`[BLACK_MARKET]`)**: entre misiones vende equipo especial y
  permite vender objetos a mitad de precio.
- **Disfraces y reputación (`[DISGUISE]`, `[REPUTATION]`)**: el grupo puede
  alternar las Fichas de Disfraz; sin disfraz se usa el errante
  `WanderingSinDisfraz` y los Ladrones pueden robar oro. Los efectos de misión
  pueden dar o gastar Fichas de Reputación y gastar oro (`gastar_oro:N`).
- **Oscuridad y trampas especiales**: ver §5.5 y `[DARKNESS]` en el formato.

## 12. Guardado

- Partida completa (tablero, oro, mazo, misión) en `savegame.json` (`F5`/`F9`).

## 13. Frontend gráfico (Macroquad)

- `cargo run --bin gfx`: mismo motor (`GameState::apply`), dibujado con
  Macroquad 0.4 (tablero, panel, modales, tienda, log y flashes por evento).
- Ratón: click en casilla adyacente o flechas = mover al héroe;
  `A` + click en enemigo = atacar; hechizos y objetos por modal con click.
- Teclado: `A C S T U R G V B` acciones, `D/J/O` + flecha, `1-9` elige en listas,
  Espacio/Enter = terminar, `N` en tienda, `F5`/`F9` guardar/cargar.
- **Bandeja de dados**: el jugador tira todas las tiradas (movimiento, ataque,
  defensa, trampas, desactivar) pulsando el botón inferior ¡TIRAR!, que cambia
  a OK cuando los dados han caído en las caras reales, con el resultado debajo.
  Nada se registra hasta verlos.
- Menú inicial: Campaña (3 misiones) / Campaña base (14 misiones oficiales en
  `maps/base/mision01-14.txt`) / Misión (`maps/*.txt` y `maps/base/*.txt`) /
  Cargar / Editor de Misiones / Salir. La Misión 1 es La Prueba
  (docs/fuentes/mision-01-la-prueba.md).
- Toda partida nueva pasa por **selección de 1 a 4 héroes** (sin duplicados;
  con menos de 4 la misión es más difícil, como en el reglamento).
- Editor de misiones (gfx): tamaño → pintar (teclas 1-0, `-`) → entidades
  (`H` héroe, `M` monstruo, `F` mueble, `Tab` cambia clase, `X`/click-dcho borra)
  → guardar (Ctrl+S o botón Guardar sin salir; Enter/F5 guardar y jugar; F6
  probar borrador). Las salas se calculan por inundación. El clic derecho en
  el modo selección deselecciona y la previsualización de puertas usa la misma
  orientación/anclaje que la señal amarilla.
  En TUI: Editor de Misiones genera plantilla editable con `$EDITOR`.
- Diseño y verificación en `docs/fuentes/macroquad.md`. El motor no se toca
  (`src/gfx/*` solo lee estado y emite `Action`).

---

## Anexo E — Formato de `maps/treasure.txt`

```text
# Líneas de comentario con #
[TREASURE]
Gold, 100, Cofre del jefe
Potion, Poción curativa
Hazard, Aguja, Una aguja en el pomo., 1
Wandering
```

- `Gold, cantidad, etiqueta` · `Potion, nombre` (Poción curativa / Gran poción
  curativa) · `Hazard, nombre, descripción, daño` · `Wandering` (errante).
- Cartas no reconocidas o vacías dan error al cargar (se usa el mazo interno).

---


### Muros y puertas de borde (mapas calcados del tablero)

- `[D]` En los mapas nuevos (los que llevan sección `[DOORS]`) los muros no
  ocupan casillas: se dibujan **en el borde** entre dos casillas. Una sala solo
  se comunica por sus puertas; pasillo contra pasillo siempre conecta.
- `[D]` En el editor, **Dividir loseta** pasa una zona de una loseta a una sala
  nueva; **Dividir a pasillo** la pasa a pasillo (sala 0) conservando la imagen
  y sin muro entre pasillos, para bordear exteriores transitables.
- `[D]` `Treasure, sala, etiqueta, oro[, poción]` puede dar oro y una poción en
  el mismo tesoro. Puede haber varios tesoros por sala (se reclaman por orden,
  uno por búsqueda).
- `[D]` Una línea `Enemy` admite overrides `clave=valor` al final para crear
  jefes con stats propios: `ataque=`, `defensa=`, `cuerpo=`, `mente=`, `mov=`,
  `nombre=`, `terror=` (hechizos de Terror separados por `;`), `inmune_fuego=1`,
  `huida=x:y` (destino de Huida Fugaz), `inerte=1` (gárgola-estatua),
  `botin=arma` (suelta esa arma al que la mate; `azote` = Azote de Orcos) y
  `solo_filo=1` (solo el Filo del Espíritu le daña).
  Ej.: `Enemy, 7, 15, 4, Orc, Warrior, -, -, 4, defensa=5, cuerpo=2, mente=3,
  mov=10, nombre=Ulag`.
- `[D]` Símbolos de trampas en `[TILES]`: `^` lanza, `@` bloque movedizo,
  `%` bloque movedizo especial de la misión 13 (tirada roja, no bloquea),
  `!` hacha oscilante, `=` péndulo cortante (activador dorado), `&` zona del
  péndulo (plateada), `~` pozo de ácido, `P` foso
  oculto, `0` foso ya descubierto (aún sin identificar) y `o` foso abierto
  visible (identificado). El foso es un tile que permanece en el tablero, no
  una trampa de un solo uso.
- `[D]` `[TELEPORT]` declara casillas numeradas de puerta mágica:
  `número, x, y`; el número puede ser `2/12` para compartir casilla. Al cruzar
  una puerta del mapa el héroe se detiene y tira 2 dados rojos (ver Anexo H).
- `[D]` `[MINE_GOLD]` declara el oro maldito de la mina: `sala, cantidad`. El
  primer héroe que entra en esa sala lo coge automáticamente (ver Anexo H).
- `[D]` `[NO_SHOP]` indica que, al completar esta misión, no se abre la tienda
  y se pasa directamente a la siguiente. Sirve para cualquier campaña o
  expansión futura; el motor lo lee del propio mapa.
- `[D]` `[OBJECTIVE]` define el objetivo concreto que se muestra siempre en
  el tablero (`[OBJETIVO]` también vale). Si falta, se usa el objetivo
  automático de la misión.
- `[D]` `[TRAPDOOR]` enlaza dos casillas de suelo: `x1, y1, x2, y2`. Al pisar
  una se tira 1 Dado de Combate; con Escudo Negro se esquiva y, si no, se cae
  a la otra, se pierde 1 PC y termina el movimiento. Para trepar y salir se
  tira otro dado (Escudo Negro).
- `[D]` `[TUNNEL]` enlaza dos casillas de hielo: `x1, y1, x2, y2`. Es un
  traslado instantáneo, sin daño y sin terminar el movimiento. Si el destino
  está ocupado, el ocupante se mueve a una casilla adyacente.
- `[D]` `[EXIT]` marca la casilla de salida: `x, y`. La misión se gana cuando
  todos los héroes vivos están en ella. Se dibuja como «SALIDA».
- `[D]` `[ROOM_NOTE]` muestra un modal al revelar una sala: `sala, texto`.
  El texto puede contener comas. También vale `[NOTA_SALA]`.
- `[D]` **Perfiles de grupo**: cada campaña guarda automáticamente un perfil
  (`profiles/*.json`) con la partida completa, de modo que se puede continuar
  a mitad de misión o entre misiones. Las misiones sueltas no crean perfil.
  El perfil conserva su propia lista de misiones: cualquier carpeta nueva
  `maps/<clave>/mision*.txt` aparece sola en los menús y se reanuda sin código
  específico (ver `docs/formato_mapas.md` §8).
- `[D]` **Oro unificado**: al comprar entre misiones se suma el oro de todos
  los héroes vivos; el artículo se asigna al héroe elegido. El intercambio de
  oro y objetos entre héroes es gratuito y se hace desde la ventana de grupo
  (`P`), también disponible en la tienda.
- `[D]` Cualquier `Furniture` admite un campo opcional `giro=0|90|180|270` al
  final de la línea para orientarlo a mano; si falta, se deduce del arte y de la
  pared (tronos) o de la huella (muebles horizontales en vertical).
- `[D]` `[STAIRS]` declara las escaleras: `x, y, sala` (la escalera pertenece a
  esa sala). `[DOORS]` declara puertas de borde: `x, y, E|S[, secreta]`.
- `[D]` `tools/rebuild_map.py` construye un mapa con esta geometría a partir del
  plano del libro y del SVG del tablero (`images/Heroquest.svg`).

## Anexo F — Formato de misión (`maps/*.txt`)

> Guía práctica con todos los símbolos de `[TILES]`, entidades, muebles,
> trampas, puertas y tesoros: [`docs/formato_mapas.md`](docs/formato_mapas.md).

- `Treasure, sala, etiqueta, oro`: tesoro especial que encuentra el primer
  héroe que registra la sala (en lugar de robar carta). Oro 0 = nada de valor
  (cofre B vacío, estante A roto).
- `Scroll, sala, etiqueta, hechizo`: pergamino escondido (p. ej.
  `Scroll, 3, Altar, Bola de Fuego`). Lo encuentra el primer héroe que
  registra la sala; cualquier héroe puede lanzarlo como acción, un solo uso
  (se convierte en polvo). No cuenta como hechizo del lanzador.
- `Artifact, sala, etiqueta, id`: artefacto. `retorno` = Anillo del Retorno
  (con `Y`, los héroes visibles vuelven al inicio; una vez) y `estrella` =
  Estrella de Occidente (objeto de misión).
- `Armor, sala, etiqueta, id`: armadura/artefacto escondido (ids: `helmet`,
  `shield`, `mail`, `bracers`, `plate`, `borin`). Ej.:
  `Armor, 4, Armero B, borin` (Armadura de Borin).
- `Weapon, sala, etiqueta, arma`: arma escondida (p. ej.
  `Weapon, 4, Armero, Espada larga`). Se equipa al registrar, con las mismas
  restricciones de equipo de la tienda (el Mago no puede llevarla, etc.); si
  el héroe no puede llevarla, no se reclama y otro podrá.
- `Wandering, Raza, ...`: tabla de monstruo errante de la misión.
- `Enemy, x, y, sala, raza, clase, arma[, hechizos[, ataque]]`: el 9.º campo
  opcional sobrescribe los dados de ataque (Momia guardiana: 4).
- Los héroes pueden empezar en la Escalera (`<` cuenta como sala de inicio).

---

## Anexo A — Estadísticas

### Héroes

El juego base trae 4 héroes. Las expansiones de Avalon Hill añaden 8 más
(Caballero en *Rise of the Dread Moon*, Pícara/Monje/Bardo/Druida/Bruja en
*Mythic Tier* y expansiones, Berserker y Amazona en *Jungles of Delthrak*).
El motor los soporta todos de forma extensible en `src/entity/hero/hero.rs`
(`HERO_ARCHETYPES`); añadir una clase nueva es añadir una entrada, no tocar lógica.

| Héroe | Cuerpo | Mente | Defensa | Arma inicial | Hechizos / Hazañas | Habilidades (oficial) |
|---|---:|---:|---:|---|---|---|
| Bárbaro | 8 | 2 | 2 | Espada Ancha (3) | 0 | El más fuerte cuerpo a cuerpo |
| Enano | 7 | 3 | 2 | Espada Corta (2) | 0 | Desactiva trampas sin herramientas (50% sin escudo negro) |
| Mago | 4 | 6 | 2 | Daga (1) | Elige 3 de los 4 grupos (9 hechizos) | Sin armadura ni armas grandes |
| Caballero | 7 | 2 | 3 | Espada Corta (2) + Escudo | 2 hazañas (1/misión) + Tenacidad pasiva | 1. Parada con Escudo (cancela daño a adyacente) · 2. Reto del Caballero (el errante va a por él) · 3. Tenacidad (sobrevive a 0 con 1 PC) |
| Pícara | 5 | 4 | 2 | Daga (1) | 0 + Bandolera de serie | Movilidad (atraviesa monstruos); 1/turno Oportunidad (+1 junto a héroe) y Ambidiestra (extra con Daga) |
| Sacerdote Guerrero | 6 | 4 | 2 | Martillo de Guerra (3, contundente) | 3 de 7 Plegarias | Elige 3 plegarias por misión; solo armas contundentes y sin cascos |
| Monje | 6 | 4 | 3 | Sin armas (+1 dado) | 8 Técnicas en 4 Estilos (se agotan por estilo; 1 técnica/turno) | Aire: Ojo de la Tormenta/Dragón Volador · Tierra: Hablar con la Piedra/Fuerza de Montaña · Agua: Torrente Giratorio/Marejada · Fuego: Espíritu Ardiente/Toque de Infierno Infinito (Fuego exige agotar Aire, Tierra y Agua) |
| Bardo | 5 | 4 | 2 | Estoque (2, diagonal) | 3 (Cuento, Cuna, Curativa) | Ligero: +1 defensa sin escudo ni metal; Cuento (aliado +1), Cuna (duerme), Curativa (2 a visibles) |
| Druida | 6 | 4 | 2 | Daga (1) | 3 (Cambio, Fuerza Vital, Hada) | Sin armaduras de metal; Cambio (+1 ataque/defensa adyacente), Fuerza Vital (cura 4), Hada (revela trampas/puertas) |
| Bruja | 4 | 5 | 2 | Varita (3 a distancia) | 3 (Forma, Miedo, Alas) | Cuenta como Mago para equipo; Forma (+1 ataque, ignora fosos), Miedo (enemigo a 1 dado), Alas (anula daño) |
| Elfo | 6 | 4 | 2 | Espada Corta (2) | Elige grupo elemental (3) o 3 élficos | Guerrero y hechicero |
| Berserker | 9 | 2 | 2 | Espada Ancha (3) | 0 | Furia: +1 ataque cuando está herido (provisional: carta física no transcrita) |
| Amazona | 7 | 3 | 2 | Lanza de Guerra (3, diagonal) | 0 | Danza de combate: puede mover, actuar y volver a moverse si le quedan movimientos · Reflejos de Jaguar (1/misión: al sufrir un ataque cuerpo a cuerpo lo esquiva por completo, salvo si está inmovilizada o aturdida) · Resuelve trampas como con herramientas sin llevarlas: al pisar una trampa activa tira 1 dado; si no sale calavera la esquiva sin desactivarla y la trampa queda descubierta para el resto. También desactiva trampas descubiertas sin herramientas |
| Elfa Exploradora (Ranger) | 6 | 5 | 2 | Arco Élfico (2, distancia; los aliados no obstruyen la línea de tiro) | 0 | Ataque Múltiple (1/misión: 3 ataques a un mismo adversario —solo se defiende del primero— o 1 ataque a cada uno de 3 objetivos visibles) · Tiro Preciso (1/misión: tras un ataque a distancia repite hasta 2 dados que no sean calavera) · Golpe Letal (1/misión: el próximo ataque cuerpo a cuerpo inflige 2 Puntos de Cuerpo sin que pueda ser parado) · Máscara Sagrada (artefacto: busca puertas secretas con enemigos presentes y 1/misión atraviesa enemigos este turno sin terminar en su casilla) |

- `[R]` Solo Enano y Mago tienen reglas propias en el reglamento base; el resto
  de habilidades son de expansiones y están marcadas como provisionales hasta
  disponer de sus cartas oficiales.
- `[R]` El Mago no puede llevar armadura normal ni armas grandes.

### Monstruos (Tabla oficial + Horda del Ogro Hasbro 2024)| Monstruo | Movimiento | Ataque | Defensa | Cuerpo | Mente |
|---|---:|---:|---:|---:|---:|
| Goblin | 10 | 2 | 1 | 1 | 1 |
| Goblin Arquero | 10 | 2* | 1 | 1 | 1 |
| Orco | 8 | 3 | 2 | 1 | 2 |
| Orco Arquero | 8 | 3* | 2 | 1 | 2 |
| Esqueleto | 6 | 2 | 2 | 1 | 0 |
| Esqueleto Arquero | 6 | 2* | 2 | 1 | 0 |
| Zombi | 5 | 2 | 3 | 1 | 0 |
| Momia | 4 | 3 | 4 | 2 | 0 |
| Abominación | 6 | 3 | 3 | 2 | 3 |
| Guerrero del Terror | 7 | 4 | 4 | 3 | 3 |
| Gárgola | 6 | 4 | 5 | 3 | 4 |
| Hechicero del Caos | 6 | 2 | 2 | 1 | 3 |
| Fimir | 6 | 3 | 3 | 2 | 3 |
| Guerrero Ogro | 6 | 5 | 4 | 5 | 1 |
| Campeón Ogro | 6 | 5 | 4 | 6 | 1 |
| Comandante Ogro | 4 | 6 | 5 | 6 | 2 |
| Señor Ogro | 4 | 6 | 6 | 10 | 5 |
| Ogro Mercenario | 8 | 4 | 4 | 4 | 1 |
| Oso Polar de Guerra | 6 | 4+4 | 3 | 6 | 2 |
| Yeti | 8 | 3 | 3 | 5 | 2 |

- `*` Arqueros: tantos dados como su ataque contra no adyacentes; 1 solo dado
  contra adyacentes (Horda del Ogro, cartas oficiales).
- Oso Polar: dos ataques por turno (garra + maza); el héroe solo tira defensa
  una vez por turno contra él.
- Yeti: cada ataque hace como mínimo 1 PC e inicia el abrazo (2 PC por turno
  de Zargon sin defensa y sin acciones hasta que muera el héroe o el Yeti).
- `[D]` Set expandido fan ("Against The Ogre Horde Expanded": versiones hard,
  Ogre Skills, Dread Dominate/Mind Burst/Mind Lock, Bumerán, Olla Explosiva):
  **excluido del motor por decisión del proyecto**. Transcripciones en
  `docs/fuentes/horda-ogro-expandida.md` por si se reconsidera.
- `[R]` Los monstruos atacan con habilidad natural, no con arma (el campo arma del
  mapa se ignora para enemigos salvo roles especiales como arquero).
- `[R]` **Etéreos (Espectros y Apariciones del Terror):** pueden moverse a
  través de héroes, paredes y otros objetos sólidos, pero deben terminar su
  movimiento en una casilla desocupada y no pueden entrar en áreas no
  descubiertas. Cuando los Héroes lanzan dados de Ataque contra ellos aciertan
  con **escudos negros** en lugar de calaveras, salvo con ataques procedentes
  de artefactos o hechizos. Los Espectros pueden lanzar `Canalizar el Terror`
  a voluntad cada turno.

---

## Anexo B — Catálogo de hechizos (provisional)

`[D]` El PDF no incluye las cartas. Este catálogo replica los efectos clásicos de
HeroQuest y se implementa de forma extensible. Cada hechizo es de **un solo uso
por misión** y requiere objetivo visible salvo los de curación propia.

### Fuego (Mago)
| Hechizo | Efecto |
|---|---|
| Ira de Fuego | 1 daño corporal a un monstruo visible |
| Bola de Fuego | 2 daños corporales a un monstruo visible |
| Inferno | 1 daño a todos los monstruos de la habitación objetivo |

### Agua (Mago)
| Hechizo | Efecto |
|---|---|
| Curación Corporal | Restaura 4 Puntos Corporales (sin pasar del máximo) |
| Agua Curativa | Restaura 2 Puntos Corporales |
| Sueño | El monstruo objetivo pierde su siguiente turno |

### Tierra (Elfo)
| Hechizo | Efecto |
|---|---|
| Valor | +1 dado de ataque al héroe objetivo durante la misión |
| Piel de Piedra | +1 dado de defensa al héroe objetivo durante la misión |
| Abrazo de la Tierra | Restaura 2 Puntos Corporales |

### Aire (Mago)
| Hechizo | Efecto |
|---|---|
| Viento Veloz | +4 casillas de movimiento este turno |
| Tempestad | El monstruo objetivo pierde su siguiente turno |
| Manto de Niebla | +1 dado de defensa al héroe objetivo hasta el final del turno |

> Cuando el usuario aporte las cartas reales, se sustituyen los efectos en
> `src/entity/shared/spell.rs` sin tocar el resto del motor.

---

## Anexo C — Mapa de cumplimiento en código

| Regla | Dónde |
|---|---|
| Dados (calavera/escudos) | `src/dice/` |
| Estadísticas, entidades y habilidades | `src/entity/` (+ `Abilities`, `Modifier`, `Potion`) |
| Héroes de expansiones | `src/entity/hero/hero.rs` (`HERO_ARCHETYPES`) |
| Hechizos de Terror | `src/game/terror.rs` (+ IA en `src/game/ai.rs`) |
| Mazo de tesoro (+ `maps/treasure.txt`) | `src/game/treasure.rs` |
| Tienda (Armería/Alquimista) | `src/game/shop.rs` (+ fase `Shop` en `src/game/state.rs`) |
| Guardado/carga JSON | `GameState::save_to` / `load_from` (`src/game/state.rs`) |
| Mapa, tiles, salas, muebles con trampa | `src/map/` |
| Movimiento, puertas, LOS, trampas, búsquedas, botín | `src/game/board.rs` |
| Combate (nº de ataques extensible) | `src/game/combat.rs` |
| Hechizos (un uso por misión) | `src/game/magic.rs` (+ catálogo en `src/entity/shared/spell.rs`) |
| IA de Zargon | `src/game/ai.rs` |
| Acciones, eventos y estado de partida | `src/game/event.rs`, `src/game/state.rs` |
| Turnos (movimiento 2d6, orden actuar/mover) | `src/turn/` |
| UI de terminal | `src/ui/` |
| Tests de reglas | `tests/rules.rs`, `tests/progress.rs` |
| Fuentes oficiales (digests de los PDF) | `docs/fuentes/` |

Cada test de `tests/rules.rs` referencia la regla que cubre.

---

## Anexo D — Extensiones, habilidades, cartas y objetos

Las reglas anteriores son el **núcleo**. Las expansiones pueden alterar
comportamientos sin reescribir el motor. El diseño separa:

- **Habilidades base** (`Abilities`): lo que una criatura puede hacer por su
  naturaleza. Ejemplos: `extra_attacks`, `can_open_doors`, `can_attack_diagonal`,
  `triggers_traps`, `can_cross_pits`, `ranged`, `range`, `magic_resistant`,
  `ethereal`.
- **Modificadores** (`Modifier`): efectos acumulables que aportan cartas, objetos,
  artefactos o hechizos. Tienen una duración:
  - `Turn`: hasta el final del turno actual.
  - `Round`: hasta el final de la ronda (héroes + Zargon).
  - `Mission`: hasta el final de la misión.
  - `Permanent`: mientras se lleve el objeto o para siempre.
- Cada modificador puede alterar: ataques extra (`extra_attacks`), dados de ataque,
  dados de defensa y movimiento.

### Ejemplos de extensión

| Fuente | Cómo se modela |
|---|---|
| Oso Polar de Guerra (ataca 2 veces) | `Abilities { extra_attacks: 1, .. }` en `abilities_for` |
| Objeto "ataca dos veces" | `Modifier::new("...", Duration::Permanent).extra_attacks(1)` |
| Poción/Hechizo de +1 defensa un turno | `Modifier::new("...", Duration::Turn).defense_bonus(1)` |
| Botas de +2 movimiento | `Modifier::new("...", Duration::Mission).movement_bonus(2)` |
| Criatura que abre puertas | `Abilities { can_open_doors: true, .. }` |
| Criatura inmune a trampas | `Abilities { triggers_traps: false, .. }` |

### Regla de implementación

> Ningún valor de comportamiento debe estar codificado de forma rígida en el
> motor. El combate, la IA y el movimiento consultan siempre
> `Entity::attacks_per_turn()`, `attack_dice()`, `defense_dice()`,
> `movement_points()`, `can_open_doors()`, `triggers_traps()`, etc.
> Las expansiones solo añaden datos (habilidades/modificadores).

## Anexo G. Mazo de Eventos de Mazmorra (opcional)

- `[O]` Regla opcional que se activa al elegir héroes (tecla `E`). Al final de
  cada ronda, en el turno de Zargon, si no hay ningún monstruo descubierto (los
  ocultos tras la niebla no cuentan), se tira 1d6: con 5-6 se roba una carta de
  evento y se resuelve. Turbulencia (4+) y Demasiada Calma (6, tres cartas)
  modifican el umbral.
- `[R]` Las cartas con decisiones esperan la elección del jugador; el resto se
  resuelve al momento. Las cartas persistentes se quedan a la vista y el mazo
  se remezcla cuando se agota.
- Listado completo de cartas y efectos: `docs/eventos.md`.

## Anexo H. Teletransporte de puertas mágicas (Misión 10)

- `[R]` En los mapas con `[TELEPORT]`, al cruzar una puerta de borde el héroe
  se detiene inmediatamente y tira 2 dados rojos. Se traslada a la casilla
  marcada con el total obtenido (2-12); 2 y 12 comparten la casilla de la
  escalera de la misión.
- `[R]` Si el total coincide con el número de la casilla en la que está, vuelve
  a tirar. Si la casilla de destino está ocupada, el ocupante pierde 1 PC y, si
  sobrevive, tira a su vez y se teletransporta (cadena). El primero permanece.
- `[R]` Solo se puede cruzar una puerta mágica por turno y el movimiento
  termina al hacerlo.
- `[R]` **Oro de la mina:** al entrar en la sala marcada, el héroe coge las
  5.000 monedas. Mientras las lleve no puede atacar ni defenderse (0 dados).
  Con `G` (Recoger) las suelta y desaparecen para siempre. Si muere o termina
  la misión llevándolas, se descuentan: al final resulta que eran falsas.
- `[R]` **Salida de la misión 10:** además de eliminar a todos los monstruos,
  se puede salir si todos los héroes vivos están en la escalera al final de la
  ronda y la tirada de 2 dados rojos es 2 o 12.
