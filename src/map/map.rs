use serde::{Deserialize, Serialize};

use crate::entity::shared::spell;
use crate::entity::shared::weapon::by_name as weapon_by_name;
use crate::entity::{Entity, EntityType};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrapType {
    Spear,
    FallingBlock,
    /// Hacha oscilante (The Frozen Horror): 2 dados, 1 daño por calavera.
    SwingingAxe,
    /// Trampa de Péndulo Cortante (Against the Ogre Horde): casilla dorada
    /// que activa el péndulo cuando un Héroe entra en ella.
    PendulumTrigger,
    /// Zona de efecto del Péndulo Cortante: casillas plateadas alcanzadas
    /// por las hojas; no activan la trampa por sí solas.
    PendulumArea,
    /// Pozo de ácido (expansiones): como un foso pero con 2 de daño.
    Acid,
    /// Solo para etiquetar eventos de foso (el foso es su propio tile).
    Pit,
    /// Bloque movedizo especial de la misión 13: no bloquea; tirada roja.
    MovingBlock,
    /// Delthrak: Trampa de Enredadera; con calavera atrapa al héroe.
    Vine,
    /// El Horror Congelado: estalactita; al pisarla, 1 dado de Combate;
    /// calavera = 1 punto de daño.
    Stalactite,
    /// El Horror Congelado: trampa indetectable de Monstruo Errante.
    WanderingMonster,
    /// Arenas Movedizas (La Magia del Espejo M8): intento de salto con Escudo
    /// Negro o el Héroe empieza a hundirse y pierde dos objetos.
    Quicksand,
    /// Trampa de deslizamiento (La Cripta de la Oscuridad Perpetua M10):
    /// arrastra al Héroe hasta otra casilla y termina su movimiento.
    Slide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    Floor,
    Wall,
    /// Puerta cerrada; al abrirse pasa a `open: true`.
    Door {
        open: bool,
    },
    /// Puerta secreta: no se ve hasta buscarla; no se abre hasta declararlo.
    SecretDoor {
        discovered: bool,
        open: bool,
    },
    /// Trampa oculta/descubierta. `active` indica si sigue armada.
    /// `identified` se pone al activarse: al buscarla solo se marca como
    /// sospechosa (icono undiscovered) sin revelar de cuál se trata.
    Trap {
        kind: TrapType,
        discovered: bool,
        active: bool,
        identified: bool,
    },
    /// Foso: permanece para siempre una vez activado. Como las trampas,
    /// al buscarlo solo se marca como sospechoso (`identified` al caer).
    Pit {
        discovered: bool,
        active: bool,
        identified: bool,
    },
    /// Casilla bloqueada permanentemente (bloque movedizo activado).
    Blocked,
    /// Escalera de inicio/fin de misión.
    Stairs,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Furniture {
    pub name: String,
    /// Glifo de reserva para TUI. En el formato nuevo `[OBJECTS]` se deriva
    /// del nombre y no se escribe en el mapa.
    pub symbol: char,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// Bloquea el paso. Las superposiciones (lava, agua, niebla...) lo ponen
    /// a `false`; los muebles normales a `true`.
    #[serde(default = "default_true")]
    pub blocks_movement: bool,
    pub blocks_vision: bool,
    pub room_id: u32,
    /// Trampa de cofre/mobiliario (aguja, gas, dardo...). Ver REGLAS.md §5.4.
    pub trap: Option<FurnitureTrap>,
    /// Giro manual en cuartos de vuelta (0-3). Si falta, se deduce del arte.
    #[serde(default)]
    pub rotation: Option<u8>,
    /// Delthrak: fichas de Engendro que entrega una crisálida al destruirla.
    #[serde(default)]
    pub spawnlings_on_destroy: u8,
    /// Oro que entrega una crisálida al destruirla.
    #[serde(default)]
    pub gold_on_destroy: u32,
    /// Poción que entrega una crisálida al destruirla.
    #[serde(default)]
    pub potion_on_destroy: Option<String>,
    /// Monstruo que aparece junto al Héroe al destruir una crisálida (y ataca).
    #[serde(default)]
    pub monster_on_destroy: Option<String>,
    /// Termina el turno del Héroe al destruir la crisálida.
    #[serde(default)]
    pub end_turn_on_destroy: bool,
}

fn default_true() -> bool {
    true
}

/// Trampa oculta en un cofre o mueble. Se revela con Buscar Trampas, se
/// dispara al buscar tesoro sin desactivarla antes y se desactiva desde
/// una casilla adyacente (mismas reglas de dados que el resto).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FurnitureTrap {
    pub name: String,
    pub damage: u8,
    pub discovered: bool,
    pub active: bool,
}

impl Furniture {
    pub fn covers(&self, x: i32, y: i32) -> bool {
        x >= self.x
            && x < self.x + self.width as i32
            && y >= self.y
            && y < self.y + self.height as i32
    }
}

/// Tamaños canónicos de cada mueble (ancho x alto en casillas, sin rotar),
/// según el arte oficial. Es la única fuente de verdad: el parser los impone
/// sobre los valores escritos en el mapa, aceptando también su rotado
/// (p. ej. una Mesa de lado es 2x3). Los muebles sin arte (banco, silla,
/// sofá, tapiz, alacena...) conservan el tamaño del mapa.
pub fn furniture_size(name: &str) -> Option<(u32, u32)> {
    Some(match name.trim().to_lowercase().as_str() {
        "mesa" => (3, 2),
        "altar" => (2, 3),
        "mesa de hechicero" | "mesa del hechicero" | "mesa del brujo" => (3, 2),
        "mesa arcana" | "altar arcano" => (3, 2),
        "cofre" => (1, 1),
        "sarcofago" | "tumba" | "ataud" => (3, 2),
        "tumba real" | "sarcofago real" | "sarcófago real" => (1, 3),
        "trono" => (1, 1),
        "trono grande" => (2, 1),
        "chimenea" | "fogata" => (3, 1),
        "hoguera" => (2, 2),
        "armario" | "aparador" => (3, 1),
        "estante" | "estanteria" | "estantería" | "libreria" | "librería" | "biblioteca" => {
            (3, 1)
        }
        "potro" | "potro de tortura" => (3, 2),
        "armero" | "armeria" | "estante de armas" => (3, 1),
        "prision arcana" | "prisión arcana" => (3, 2),
        "banco del alquimista" | "mesa del alquimista" => (3, 2),
        "forja" | "forja enana" => (3, 1),
        "roca" | "piedra" | "escombros" => (1, 1),
        "borde" | "borde de acantilado" | "acantilado" => (8, 1),
        "escalera corta" => (3, 1),
        "escalera larga" => (5, 1),
        "pino" | "pino 1x1" | "pino 70x70" | "pino_70x70" | "pino_1x1" | "arbol" | "árbol"
        | "arbol 1x1" => (1, 1),
        "pino grande" | "pino 2x2" | "pino 140x140" | "pino_140x140" | "pino_2x2"
        | "arbol grande" | "árbol grande" | "arbol 2x2" => (2, 2),
        "pino nordico" | "pino nórdico" | "pino nordico 1x1" | "pino nordico 70x70"
        | "pino_nordico_70x70" | "pino_nordico_1x1" | "abeto nordico" | "abeto nórdico" => (1, 1),
        "pino nordico grande"
        | "pino nórdico grande"
        | "pino nordico 2x2"
        | "pino nordico 140x140"
        | "pino_nordico_140x140"
        | "pino_nordico_2x2"
        | "abeto nordico grande"
        | "abeto nórdico grande" => (2, 2),
        _ => return None,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityPlacement {
    pub entity: Entity,
    pub declared_room: u32,
}

/// Tesoro especial de misión: el primer héroe que registra la sala lo
/// encuentra en lugar de robar carta (oro 0 = cofre vacío / nada de valor).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialTreasure {
    pub room: u32,
    pub label: String,
    pub gold: u32,
    /// Pergamino (nombre de hechizo) escondido aquí, si lo hay.
    pub scroll: Option<String>,
    /// Poción que se entrega además del oro, si la hay.
    #[serde(default)]
    pub potion: Option<String>,
    /// Arma escondida aquí (nombre de arma), si la hay.
    pub weapon: Option<String>,
    /// Pieza de armadura/artefacto que se encuentra aquí (id de `shop`).
    #[serde(default)]
    pub armor: Option<String>,
    /// Artefacto de un solo uso (p. ej. `retorno` = Anillo del Retorno).
    #[serde(default)]
    pub artifact: Option<String>,
    /// Equipo especial (p. ej. `abrojos`, `smoke_bomb`, `reagent_case`).
    #[serde(default)]
    pub equipment: Option<String>,
    /// Unidades del equipo especial encontrado.
    #[serde(default)]
    pub equipment_count: u32,
    /// Poción al azar: se roba del mazo de Alquimia al encontrarla.
    #[serde(default)]
    pub random_potion: bool,
    /// Reactivo encontrado (id canónico de `alchemy::ReagentKind`).
    #[serde(default)]
    pub reagent: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExitRequirement {
    /// La salida gana en cuanto todos los héroes vivos están en ella.
    #[default]
    Free,
    /// La salida solo cuenta si no quedan monstruos vivos.
    KillAll,
    /// La salida solo cuenta si el objetivo de la misión está cumplido.
    Objective,
    /// La salida exige que algún Héroe vivo lleve el objeto/llave indicado.
    Item(String),
}

/// Delthrak: fisura planar (M12/M16). Las casillas `Tile::Blocked` del mapa
/// forman la fisura; `spawn` crea monstruos al final del turno de Zargon y
/// `clear_on_clear` retira las casillas bloqueadas al derrotar a los enemigos.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RiftSpec {
    #[serde(default)]
    pub cells: Vec<(i32, i32)>,
    #[serde(default)]
    pub spawn: bool,
    #[serde(default)]
    pub clear_on_clear: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapLock {
    pub x: i32,
    pub y: i32,
    /// 0 = borde Este, 1 = borde Sur.
    pub dir: u8,
    pub item: String,
}

/// Momento en el que se evalúa un efecto de misión.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectTrigger {
    /// Al empezar la misión (antes del primer turno).
    Start,
    /// Al revelarse una sala por primera vez.
    EnterRoom,
    /// Al registrar una habitación con Buscar Tesoros.
    SearchTreasure,
    /// Al morir un monstruo.
    Kill,
    /// Al registrar trampas con una acción (Buscar trampas).
    SearchTraps,
    /// Al terminar el turno de un Héroe.
    EndTurn,
    /// Al empezar cada turno de Zargon (una vez por ronda).
    ZargonTurn,
    /// Al pisar un Héroe una casilla concreta (`trigger_cell`).
    StepCell,
    /// Al acercarse un Héroe a `trigger_radius` casillas o menos de
    /// `trigger_cell` (distancia Manhattan, entrando desde fuera del radio).
    NearCell,
    /// Al usar/interactuar un Héroe con una casilla adyacente concreta
    /// (`trigger_cell`), gastando su acción de turno.
    UseCell,
}

/// Condición que debe cumplirse para que un efecto se dispare. Se evalúan
/// todas las condiciones del efecto; si falla una, no se ejecuta.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectCondition {
    /// El héroe que dispara lleva una llave u objeto de misión.
    HasKey(String),
    /// La bandera de misión está activa.
    HasFlag(String),
    /// La bandera de misión NO está activa.
    NotFlag(String),
    /// El héroe que dispara lleva al menos esa cantidad de oro.
    Gold(u32),
    /// No quedan monstruos vivos (en la sala del disparador, si la hay).
    NoEnemies,
    /// No queda ningún monstruo vivo cuyo nombre o raza coincida.
    NoEnemy(String),
    /// El objetivo de la misión ya está marcado.
    ObjectiveMet,
    /// El monstruo muerto coincide con el nombre o la raza indicados.
    EnemyName(String),
    /// El grupo tiene al menos N Fichas de Reputación.
    HasReputation(u32),
    /// El héroe que dispara lleva al menos N frascos de Agua Bendita.
    HasHolyWater(u32),
}

/// Acción que ejecuta un efecto. El catálogo es cerrado para que el motor
/// siga siendo determinista y fácil de validar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectAction {
    /// Mensaje para el registro y la interfaz.
    Message(String),
    /// Activa una bandera de misión.
    SetFlag(String),
    /// Desactiva una bandera de misión.
    ClearFlag(String),
    /// Entrega una llave u objeto de misión al héroe que dispara.
    GiveKey(String),
    /// Entrega oro al héroe que dispara.
    GiveGold(u32),
    /// Abre la puerta de borde `(x, y)` en la dirección `dir` (0 = E, 1 = S).
    OpenDoor { x: i32, y: i32, dir: u8 },
    /// Invoca un monstruo en una casilla libre.
    Spawn {
        race: String,
        x: i32,
        y: i32,
        room: u32,
    },
    /// Cura al héroe que dispara.
    Heal(u8),
    /// Marca el objetivo de la misión como cumplido.
    MarkObjective,
    /// Traslada al héroe que dispara a una casilla.
    Teleport { x: i32, y: i32 },
    /// Revela una sala entera (y dispara sus efectos de entrada).
    RevealRoom(u32),
    /// Abre un paso sin puerta en el borde `(x, y)` en la dirección `dir`
    /// (0 = E, 1 = S), rompiendo el muro entre dos salas o sala y pasillo.
    OpenPassage { x: i32, y: i32, dir: u8 },
    /// Despierta a un monstruo inerte/dormido cuyo nombre coincida.
    WakeEnemy(String),
    /// Entrega un artefacto (por id) al Héroe que dispara.
    GiveArtifact(String),
    /// Entrega N Fichas de Reputación al grupo.
    GiveReputation(u32),
    /// Gasta N Fichas de Reputación del grupo.
    SpendReputation(u32),
    /// Gasta N monedas de oro del Héroe que dispara.
    SpendGold(u32),
    /// Entrega N frascos de Agua Bendita al héroe que dispara.
    GiveHolyWater(u32),
    /// Gasta N frascos de Agua Bendita del héroe que dispara.
    SpendHolyWater(u32),
    /// Convierte un muro/bloqueo en suelo transitable (despeja el paso).
    ClearBlocked { x: i32, y: i32 },
    /// Entrega N unidades de un equipo especial (p. ej. sales_estimulantes).
    GiveEquipment { id: String, count: u32 },
}

/// Efecto declarativo de una misión (sección `[EFFECT]`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MissionEffect {
    /// Identificador único; también sirve para recordar si ya se disparó.
    pub id: String,
    pub trigger: EffectTrigger,
    /// Sala que filtra el disparador. Si falta, vale cualquier sala.
    #[serde(default)]
    pub room: Option<u32>,
    #[serde(default)]
    pub requires: Vec<EffectCondition>,
    pub actions: Vec<EffectAction>,
    /// Si es `true`, el efecto puede dispararse más de una vez.
    #[serde(default)]
    pub repeat: bool,
    /// Casilla objetivo para los disparadores `StepCell` / `NearCell`.
    #[serde(default)]
    pub trigger_cell: Option<(i32, i32)>,
    /// Radio en casillas para `NearCell` (distancia Manhattan).
    #[serde(default)]
    pub trigger_radius: u32,
}

/// Refuerzos que aparecen al principio de cada turno de Zargon.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReinforcementSpec {
    /// Casillas donde pueden aparecer (se usa la primera libre).
    pub cells: Vec<(i32, i32)>,
    /// Razas candidatas (se eligen al azar con el dado).
    pub races: Vec<String>,
    /// Cuántos aparecen por turno (si `roll_red`, se ignora y tira 1 dado rojo).
    pub per_turn: u8,
    /// Tira 1 dado rojo para determinar cuántos aparecen.
    pub roll_red: bool,
}

/// Comportamiento especial de un tile de habitación.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomTileKind {
    #[default]
    Normal,
    /// Sala Giratoria (El Retorno del Señor de los Brujos): al salir se tira
    /// 1 Dado Rojo para decidir por cuál de las cuatro puertas se sale.
    Rotating,
    /// Sanctasanctórum (La Maga del Espejo): solo puede entrar un Héroe que
    /// lleve la Esfera Celestial; los Monstruos no pueden entrar.
    Sanctum,
    /// Tobogán de Hielo (El Horror Congelado): al entrar se desliza hasta la
    /// última casilla del tile en la dirección de `rotation` (0 E, 90 S,
    /// 180 O, 270 N), tira 1 dado (escudo blanco = 1 PC) y termina el turno.
    IceSlide,
}

/// Tile de habitación de expansión (ficha de cartón superpuesta al tablero).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomTile {
    /// Sala lógica a la que pertenece.
    pub room: u32,
    /// Nombre del PNG en `images/Tiles/` (sin extensión).
    pub image: String,
    #[serde(default)]
    pub kind: RoomTileKind,
    /// Rectángulo que ocupa el tile (calculado al cargar el mapa).
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub w: u32,
    #[serde(default)]
    pub h: u32,
    /// Rotación horaria del arte en grados: 0 (por defecto), 90, 180 o 270.
    #[serde(default)]
    pub rotation: u16,
    /// Casillas de salida de las cuatro puertas (solo Sala Giratoria).
    #[serde(default)]
    pub doors: Vec<(i32, i32)>,
}

impl RoomTile {
    /// ¿La casilla cae dentro del rectángulo del tile?
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w as i32 && y < self.y + self.h as i32
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Map {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Tile>,
    pub visible: Vec<Vec<bool>>,
    pub room_ids: Vec<Vec<u32>>,
    pub hero_spawns: Vec<(i32, i32)>,
    pub entity_placements: Vec<EntityPlacement>,
    pub furniture: Vec<Furniture>,
    pub active_rooms: Vec<bool>,
    /// Monstruos errantes de la misión (por orden de preferencia).
    pub wandering: Vec<String>,
    /// Tesoros especiales por sala (primer registro de la sala).
    pub special_treasures: Vec<SpecialTreasure>,
    /// Giros de casillas/escaleras (grados 0/90/180/270; sección [TILE_ROT]).
    #[serde(default)]
    pub tile_rotations: Vec<(i32, i32, u16)>,
    /// Puertas dibujadas en el borde entre dos casillas (como en el tablero).
    #[serde(default)]
    pub doors: Vec<DoorEdge>,
    /// Pasos abiertos por efectos en bordes `(x, y, dir)` (0 = E, 1 = S).
    #[serde(default)]
    pub open_passages: Vec<(i32, i32, u8)>,
    /// Muros automáticos en los bordes entre salas (mapas nuevos con [DOORS]).
    #[serde(default)]
    pub edge_walls: bool,
    /// Texto de introducción de la misión (sección [MISSION]).
    #[serde(default)]
    pub intro: Option<String>,
    /// Objetivo concreto de la misión (sección [OBJECTIVE]).
    #[serde(default)]
    pub objective: Option<String>,
    /// Notas de la misión / notas para Zargon (sección [NOTES] o [NOTAS]).
    #[serde(default)]
    pub notes: Option<String>,
    /// La misión termina en cuanto se marca el objetivo (sección
    /// [OBJETIVO_FINAL] / [OBJECTIVE_ENDS]), sin volver a la escalera.
    #[serde(default)]
    pub objective_ends: bool,
    /// Casillas numeradas de teletransporte (sección [TELEPORT]).
    #[serde(default)]
    pub teleport_cells: Vec<TeleportCell>,
    /// Oro maldito de la mina (sección [MINE_GOLD]).
    #[serde(default)]
    pub mine_gold: Option<MineGold>,
    /// Trampillas enlazadas por un túnel (sección [TRAPDOOR]).
    #[serde(default)]
    pub trapdoors: Vec<TrapdoorLink>,
    /// Túneles de hielo: enlaces instantáneos sin daño (sección [TUNNEL]).
    #[serde(default)]
    pub tunnels: Vec<TunnelLink>,
    /// Portales A → B de un solo sentido (sección [PORTAL]).
    #[serde(default)]
    pub portals: Vec<PortalLink>,
    /// Tiles de habitación de expansiones (sección [ROOM_TILES]).
    #[serde(default)]
    pub room_tiles: Vec<RoomTile>,
    /// Casilla de salida de la misión (sección [EXIT]).
    #[serde(default)]
    pub exit: Option<(i32, i32)>,
    /// Casillas de entrada fuera del tablero (sección [ENTRY]).
    #[serde(default)]
    pub entries: Vec<(i32, i32)>,
    /// Condición extra para que la salida dé la victoria.
    #[serde(default)]
    pub exit_requires: ExitRequirement,
    /// Puertas con llave (sección [LOCK]).
    #[serde(default)]
    pub locks: Vec<MapLock>,
    /// Mensajes que se muestran al descubrir una sala (sección [ROOM_NOTE]).
    #[serde(default)]
    pub room_notes: Vec<(u32, String)>,
    /// Letras de plano visibles sobre casillas (sección [LABEL]).
    #[serde(default)]
    pub labels: Vec<MapLabel>,
    /// La misión marca [NO_SHOP]: no se abre la tienda al terminarla.
    #[serde(default)]
    pub no_shop: bool,
    /// La misión marca [BLACK_MARKET]: habilita el Mercado Negro entre misiones.
    #[serde(default)]
    pub black_market: bool,
    /// La misión permite/activa el uso de Fichas de Disfraz (La Luna del Terror).
    #[serde(default)]
    pub disguise: bool,
    /// Fichas de Reputación iniciales del grupo (sección [REPUTATION]).
    #[serde(default)]
    pub reputation: u32,
    /// Monstruo errante alternativo si NO se lleva disfraz (línea
    /// `WanderingSinDisfraz, raza...`).
    #[serde(default)]
    pub wandering_undisguised: Option<Vec<String>>,
    /// Refuerzos al inicio de cada turno de Zargon (sección [REFUERZOS]).
    #[serde(default)]
    pub reinforcements: Vec<ReinforcementSpec>,
    /// Sala con Forja peligrosa (sección [FORJA]): al terminar el turno, los
    /// Héroes no Enanos tiran 1 dado de combate y pierden 1 PC con calavera.
    #[serde(default)]
    pub forge_hazard_room: Option<u32>,
    /// Efectos declarativos de misión (sección [EFFECT]).
    #[serde(default)]
    pub effects: Vec<MissionEffect>,
    /// Delthrak: fisura planar (sección [RIFT]).
    #[serde(default)]
    pub rift: Option<RiftSpec>,
    /// Delthrak: en esta campaña "Poción de curación" es la de 1 Dado Rojo.
    #[serde(default)]
    pub delthrak_potions: bool,
    /// Delthrak: corazón del Vástago Putrefacto (sección [HEART]).
    #[serde(default)]
    pub heart: Option<(i32, i32)>,
    /// Entorno acuático / respiración (sección [WATER]).
    #[serde(default)]
    pub water: Option<WaterRules>,
    /// Oscuridad mágica / visión limitada (sección [DARKNESS] o [OSCURIDAD]).
    #[serde(default)]
    pub darkness: Option<DarknessRules>,
    /// Casillas de trampa de deslizamiento con su destino (sección [TRAPS]).
    #[serde(default)]
    pub slide_tiles: Vec<SlideTile>,
    /// Casillas de trampas indetectables (no las descubre Buscar Trampas).
    #[serde(default)]
    pub undetectable_traps: Vec<(i32, i32)>,
}

/// Ámbito donde se aplica la niebla/oscuridad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DarknessScope {
    /// Salas y pasillos (todo el mapa).
    #[default]
    All,
    /// Solo casillas de habitación (sala > 0).
    Rooms,
    /// Solo pasillos (sala 0).
    Corridors,
}

/// Reglas de oscuridad/visión limitada (sección `[DARKNESS]`/`[OSCURIDAD]`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DarknessRules {
    /// Radio máximo de visión en casillas (Chebyshev). `None` = sin límite.
    #[serde(default)]
    pub vision_radius: Option<u32>,
    /// Penalización de dados de ataque para los Héroes que atacan a ciegas
    /// en orden: p. ej. `[2, 1]` = primer ataque -2 dados, segundo -1.
    #[serde(default)]
    pub attack_penalty: Vec<u8>,
    /// Salas concretas donde aplica la oscuridad/niebla (vacío = según
    /// `scope`). El valor 0 representa pasillos.
    #[serde(default)]
    pub rooms: Vec<u32>,
    /// Ámbito general cuando no hay salas concretas.
    #[serde(default)]
    pub scope: DarknessScope,
    /// Áreas concretas elegidas en el mapa (una casilla representativa por
    /// sala o pasillo). Si no está vacío, sustituye a `rooms`/`scope`.
    #[serde(default)]
    pub areas: Vec<(i32, i32)>,
    /// Celdas expandidas de `areas` (calculado al parsear; se guarda para que
    /// la partida cargada lo conserve).
    #[serde(default)]
    pub area_cells: Vec<(i32, i32)>,
}

impl DarknessRules {
    /// ¿Aplica la limitación en la sala indicada (0 = pasillo)?
    pub fn applies_at(&self, room: u32) -> bool {
        if !self.areas.is_empty() {
            return false;
        }
        if !self.rooms.is_empty() {
            return self.rooms.contains(&room);
        }
        match self.scope {
            DarknessScope::All => true,
            DarknessScope::Rooms => room > 0,
            DarknessScope::Corridors => room == 0,
        }
    }

    /// ¿Aplica la limitación desde la casilla `(x, y)`? Tiene en cuenta las
    /// áreas concretas elegidas en el mapa (salas y pasillos).
    pub fn applies_at_cell(&self, map: &Map, x: i32, y: i32) -> bool {
        if !self.areas.is_empty() {
            return self.area_cells.binary_search(&(x, y)).is_ok();
        }
        self.applies_at(map.room_id_at(x, y))
    }
}

/// Trampa de deslizamiento: desde `(from_x, from_y)` arrastra hasta `(to_x, to_y)`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SlideTile {
    pub from_x: i32,
    pub from_y: i32,
    pub to_x: i32,
    pub to_y: i32,
}

/// Oro maldito que se coge al entrar en una sala (Misión 10).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MineGold {
    pub room: u32,
    pub amount: u32,
}

/// Reglas de entorno acuático (sección `[WATER]`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WaterRules {
    /// Toda la misión está bajo el agua (o solo las salas de `rooms`).
    #[serde(default)]
    pub submerged: bool,
    /// Salas sumergidas si no es toda la misión (vacío = todo el mapa).
    #[serde(default)]
    pub rooms: Vec<u32>,
    /// Los Héroes pueden respirar bajo el agua por magia de misión.
    #[serde(default)]
    pub magical_breathing: bool,
    /// Turnos que un Héroe sin Orbe puede estar bajo el agua (0 = sin apnea).
    #[serde(default)]
    pub apnea_turns: u8,
    /// El daño recibido por Héroes se descuenta de Mente en vez de Cuerpo.
    #[serde(default)]
    pub damage_to_mind: bool,
    /// +1 Dado Rojo de movimiento.
    #[serde(default)]
    pub movement_die_bonus: bool,
    /// Sala de la chimenea de llamas azules que restaura toda la Mente (1/héroe).
    #[serde(default)]
    pub blue_chimney_room: Option<u32>,
}

impl WaterRules {
    pub fn is_active(&self) -> bool {
        self.submerged
            || !self.rooms.is_empty()
            || self.magical_breathing
            || self.apnea_turns > 0
            || self.damage_to_mind
            || self.movement_die_bonus
            || self.blue_chimney_room.is_some()
    }
}

/// Casilla con un número de teletransporte (2-12; 2 y 12 pueden compartir).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TeleportCell {
    pub number: u8,
    pub x: i32,
    pub y: i32,
}

/// Dos casillas unidas por una trampilla/túnel.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrapdoorLink {
    pub ax: i32,
    pub ay: i32,
    pub bx: i32,
    pub by: i32,
}

/// Dos casillas unidas por un túnel de hielo (traslado instantáneo).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TunnelLink {
    pub ax: i32,
    pub ay: i32,
    pub bx: i32,
    pub by: i32,
}

/// Portal de teletransporte A → B (un solo sentido): al entrar en A se sale
/// por B; B no devuelve a A salvo que se declare otro enlace con B como A.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalLink {
    pub ax: i32,
    pub ay: i32,
    pub bx: i32,
    pub by: i32,
}

/// Lado visible de un portal en una casilla.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortalSide {
    A,
    B,
}

/// Letra de plano (A, B, C…) dibujada sobre una casilla.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapLabel {
    pub x: i32,
    pub y: i32,
    pub text: String,
}

/// Estilo visual de una puerta de borde.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DoorKind {
    #[default]
    Normal,
    /// Puerta de entrada (artes `Door_in.png`).
    Entrance,
    /// Puerta de salida (artes `Door_out.png`).
    Exit,
    /// Puerta de piedra de La Horda del Ogro (`Door_Stone.png`).
    Stone,
    /// Puerta grande (`Door_large.png`).
    Large,
    /// Puerta enrejada (`Grilled_door.png`).
    Grilled,
}

impl DoorKind {
    pub fn label(self) -> &'static str {
        match self {
            DoorKind::Normal => "Puerta",
            DoorKind::Entrance => "Puerta de entrada",
            DoorKind::Exit => "Puerta de salida",
            DoorKind::Stone => "Puerta de piedra",
            DoorKind::Large => "Puerta grande",
            DoorKind::Grilled => "Puerta enrejada",
        }
    }

    pub fn token(self) -> Option<&'static str> {
        match self {
            DoorKind::Normal => None,
            DoorKind::Entrance => Some("entrada"),
            DoorKind::Exit => Some("salida"),
            DoorKind::Stone => Some("piedra"),
            DoorKind::Large => Some("grande"),
            DoorKind::Grilled => Some("enrejada"),
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "normal" | "puerta" => Some(DoorKind::Normal),
            "entrada" | "in" | "entrance" => Some(DoorKind::Entrance),
            "salida" | "out" | "exit" => Some(DoorKind::Exit),
            "piedra" | "stone" | "stone_door" | "stone_doors" | "stone_doors.png" => {
                Some(DoorKind::Stone)
            }
            "grande" | "large" => Some(DoorKind::Large),
            "enrejada" | "grilled" | "grilled_door" | "reja" | "verja" => Some(DoorKind::Grilled),
            _ => None,
        }
    }
}

/// Puerta en el borde de una casilla: `dir` 0 = borde Este, 1 = borde Sur.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DoorEdge {
    pub x: i32,
    pub y: i32,
    pub dir: u8,
    pub open: bool,
    pub secret: bool,
    /// Era una puerta secreta y ya fue revelada (para conservar su ficha
    /// visual de casilla completa aunque `secret` pase a false).
    #[serde(default)]
    pub was_secret: bool,
    /// Puerta doble (puerta ancha de expansión).
    #[serde(default)]
    pub double: bool,
    /// Estilo de la puerta (normal, entrada, salida, piedra, grande, enrejada).
    #[serde(default)]
    pub kind: DoorKind,
}

impl Map {
    /// Carga el mapa por defecto resolviendo rutas relativas al proyecto.
    pub fn load(path: &str) -> Result<Self, String> {
        match Self::from_file(path) {
            Ok(map) => Ok(map),
            Err(first_err) => {
                let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
                Self::from_file(manifest.to_str().unwrap_or(path)).map_err(|_| first_err)
            }
        }
    }

    pub fn from_file(path: &str) -> Result<Self, String> {
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse_with_base(&content, path)
    }

    /// Como `parse`, pero resuelve `[BASE]` usando `mission_path` para
    /// localizar la plantilla. Es lo que usa el editor al guardar.
    pub fn parse_with_base(content: &str, mission_path: &str) -> Result<Self, String> {
        let content = Self::apply_base(content, mission_path)?;
        let mut map = Self::parse(&content)?;
        map.delthrak_potions = mission_path.replace('\\', "/").contains("maps/delthrak/");
        Ok(map)
    }

    /// Si el mapa declara `[BASE] ruta`, carga la plantilla común y fusiona
    /// su `[TILES]` con la máscara de la misión:
    /// - `#` desactiva la casilla (pared),
    /// - `:` copia la casilla de la plantilla,
    /// - cualquier otro símbolo la sobrescribe.
    fn apply_base(content: &str, mission_path: &str) -> Result<String, String> {
        let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
        let Some(base_idx) = lines
            .iter()
            .position(|l| l.trim().to_ascii_uppercase().starts_with("[BASE]"))
        else {
            return Ok(content.to_string());
        };
        let marker = lines[base_idx].trim().to_string();
        let inline = marker
            .split_once(']')
            .map(|(_, rest)| rest.trim().to_string())
            .unwrap_or_default();
        let base_path = if !inline.is_empty() {
            inline
        } else {
            let mut idx = base_idx + 1;
            while idx < lines.len() {
                let candidate = lines[idx].trim();
                if candidate.is_empty() || candidate.starts_with('#') {
                    idx += 1;
                    continue;
                }
                break;
            }
            if idx >= lines.len() {
                return Err("[BASE] sin ruta de plantilla".into());
            }
            let path = lines[idx].trim().to_string();
            lines.remove(idx);
            path
        };
        lines.remove(base_idx);

        let base_content = Self::read_base_template(&base_path, mission_path)?;
        let base_tiles = Self::extract_tiles(&base_content)
            .ok_or_else(|| format!("La plantilla '{base_path}' no tiene [TILES]"))?;
        let mask_tiles = Self::extract_tiles(&lines.join("\n"));
        let merged = match mask_tiles {
            Some(mask) => Self::merge_tiles(&base_tiles, &mask)?,
            None => base_tiles,
        };
        Ok(Self::replace_tiles_section(&lines.join("\n"), &merged))
    }

    fn read_base_template(base_path: &str, mission_path: &str) -> Result<String, String> {
        let mut candidates = Vec::new();
        let mission = std::path::Path::new(mission_path);
        if let Some(parent) = mission.parent() {
            candidates.push(parent.join(base_path));
        }
        candidates.push(std::path::PathBuf::from(base_path));
        candidates.push(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(base_path));
        for candidate in candidates {
            if let Ok(text) = std::fs::read_to_string(&candidate) {
                return Ok(text);
            }
        }
        Err(format!("No se encuentra la plantilla [BASE] '{base_path}'"))
    }

    fn extract_tiles(content: &str) -> Option<Vec<String>> {
        let mut out = Vec::new();
        let mut inside = false;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.eq_ignore_ascii_case("[TILES]") {
                inside = true;
                continue;
            }
            if inside {
                if trimmed.starts_with('[') {
                    break;
                }
                if !trimmed.is_empty() {
                    out.push(trimmed.to_string());
                }
            }
        }
        (!out.is_empty()).then_some(out)
    }

    fn merge_tiles(base: &[String], mask: &[String]) -> Result<Vec<String>, String> {
        if base.len() != mask.len()
            || base.first().map(String::len) != mask.first().map(String::len)
        {
            return Err(format!(
                "La máscara [TILES] ({}x{}) no coincide con la plantilla ({}x{})",
                mask.first().map(String::len).unwrap_or(0),
                mask.len(),
                base.first().map(String::len).unwrap_or(0),
                base.len()
            ));
        }
        let mut out = Vec::with_capacity(base.len());
        for (brow, mrow) in base.iter().zip(mask) {
            let mut row = String::with_capacity(brow.len());
            for (b, m) in brow.chars().zip(mrow.chars()) {
                row.push(match m {
                    '#' => '#',
                    ':' => b,
                    other => other,
                });
            }
            out.push(row);
        }
        Ok(out)
    }

    fn replace_tiles_section(content: &str, tiles: &[String]) -> String {
        let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
        let Some(start) = lines
            .iter()
            .position(|l| l.trim().eq_ignore_ascii_case("[TILES]"))
        else {
            let mut out = content.to_string();
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("[TILES]\n");
            out.push_str(&tiles.join("\n"));
            out.push('\n');
            return out;
        };
        let mut end = start + 1;
        while end < lines.len() {
            if lines[end].trim().starts_with('[') {
                break;
            }
            end += 1;
        }
        let mut replacement: Vec<String> = vec!["[TILES]".into()];
        replacement.extend(tiles.iter().cloned());
        lines.splice(start..end, replacement);
        lines.join("\n")
    }

    pub fn parse(content: &str) -> Result<Self, String> {
        let mut section = String::new();
        let mut tile_lines: Vec<String> = Vec::new();
        let mut entity_lines: Vec<String> = Vec::new();
        let mut object_lines: Vec<String> = Vec::new();
        let mut door_lines: Vec<String> = Vec::new();
        let mut stair_lines: Vec<String> = Vec::new();
        let mut tile_rot_lines: Vec<String> = Vec::new();
        let mut trap_lines: Vec<String> = Vec::new();
        let mut darkness_lines: Vec<String> = Vec::new();
        let mut teleport_lines: Vec<String> = Vec::new();
        let mut mine_gold_lines: Vec<String> = Vec::new();
        let mut trapdoor_lines: Vec<String> = Vec::new();
        let mut tunnel_lines: Vec<String> = Vec::new();
        let mut portal_lines: Vec<String> = Vec::new();
        let mut exit_line: Option<String> = None;
        let mut room_note_lines: Vec<String> = Vec::new();
        let mut label_lines: Vec<String> = Vec::new();
        let mut entry_lines: Vec<String> = Vec::new();
        let mut lock_lines: Vec<String> = Vec::new();
        let mut effect_lines: Vec<String> = Vec::new();
        let mut mission_lines: Vec<String> = Vec::new();
        let mut objective_lines: Vec<String> = Vec::new();
        let mut notes_lines: Vec<String> = Vec::new();
        let mut rift_lines: Vec<String> = Vec::new();
        let mut heart_lines: Vec<String> = Vec::new();
        let mut no_shop = false;
        let mut black_market = false;
        let mut disguise = false;
        let mut reputation = 0u32;
        let mut wandering_undisguised: Option<Vec<String>> = None;
        let mut objective_ends = false;
        let mut reinforcement_lines: Vec<String> = Vec::new();
        let mut forge_hazard_room: Option<u32> = None;
        let mut water_lines: Vec<String> = Vec::new();
        let mut room_tile_lines: Vec<String> = Vec::new();
        let edge_walls = content
            .lines()
            .any(|l| l.trim().eq_ignore_ascii_case("[DOORS]"));

        for raw in content.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if line.eq_ignore_ascii_case("[TILES]") {
                section = "TILES".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[ENTITIES]") {
                section = "ENTITIES".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[OBJECTS]") || line.eq_ignore_ascii_case("[OBJETOS]") {
                section = "OBJECTS".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[ROOM_TILES]")
                || line.eq_ignore_ascii_case("[TILES_HABITACION]")
                || line.eq_ignore_ascii_case("[TILES_HABITACIÓN]")
            {
                section = "ROOM_TILES".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[DOORS]") {
                section = "DOORS".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[STAIRS]") {
                section = "STAIRS".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[TILE_ROT]")
                || line.eq_ignore_ascii_case("[TILE_ROTATIONS]")
                || line.eq_ignore_ascii_case("[GIROS]")
            {
                section = "TILE_ROT".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[TRAPS]") || line.eq_ignore_ascii_case("[TRAMPAS]") {
                section = "TRAPS".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[DARKNESS]")
                || line.eq_ignore_ascii_case("[OSCURIDAD]")
                || line.eq_ignore_ascii_case("[OSCURIDAD_MAGICA]")
                || line.eq_ignore_ascii_case("[OSCURIDAD_MÁGICA]")
            {
                section = "DARKNESS".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[TELEPORT]")
                || line.eq_ignore_ascii_case("[TELETRANSPORTE]")
            {
                section = "TELEPORT".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[MINE_GOLD]") || line.eq_ignore_ascii_case("[ORO_MINA]") {
                section = "MINE_GOLD".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[TRAPDOOR]") || line.eq_ignore_ascii_case("[TRAMPILLA]") {
                section = "TRAPDOOR".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[TUNNEL]") || line.eq_ignore_ascii_case("[TUNEL]") {
                section = "TUNNEL".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[PORTAL]") || line.eq_ignore_ascii_case("[PORTALES]") {
                section = "PORTAL".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[EXIT]") || line.eq_ignore_ascii_case("[SALIDA]") {
                section = "EXIT".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[ROOM_NOTE]") || line.eq_ignore_ascii_case("[NOTA_SALA]")
            {
                section = "ROOM_NOTE".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[LOCK]") || line.eq_ignore_ascii_case("[CERRADURA]") {
                section = "LOCK".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[EFFECT]") || line.eq_ignore_ascii_case("[EFECTO]") {
                section = "EFFECT".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[ENTRY]") || line.eq_ignore_ascii_case("[ENTRADA]") {
                section = "ENTRY".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[LABEL]") || line.eq_ignore_ascii_case("[LETRA]") {
                section = "LABEL".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[MISSION]") {
                section = "MISSION".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[OBJECTIVE]") || line.eq_ignore_ascii_case("[OBJETIVO]") {
                section = "OBJECTIVE".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[NOTES]") || line.eq_ignore_ascii_case("[NOTAS]") {
                section = "NOTES".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[RIFT]") || line.eq_ignore_ascii_case("[FISURA]") {
                section = "RIFT".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[HEART]")
                || line.eq_ignore_ascii_case("[CORAZON]")
                || line.eq_ignore_ascii_case("[CORAZÓN]")
            {
                section = "HEART".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[NO_SHOP]") {
                no_shop = true;
                section = "NO_SHOP".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[BLACK_MARKET]")
                || line.eq_ignore_ascii_case("[MERCADO_NEGRO]")
            {
                black_market = true;
                section = "BLACK_MARKET".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[DISGUISE]") || line.eq_ignore_ascii_case("[DISFRAZ]") {
                disguise = true;
                section = "DISGUISE".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[REPUTATION]")
                || line.eq_ignore_ascii_case("[REPUTACION]")
                || line.eq_ignore_ascii_case("[REPUTACIÓN]")
            {
                section = "REPUTATION".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[OBJECTIVE_ENDS]")
                || line.eq_ignore_ascii_case("[OBJETIVO_FINAL]")
            {
                objective_ends = true;
                section = "OBJECTIVE_ENDS".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[REFUERZOS]")
                || line.eq_ignore_ascii_case("[REINFORCEMENTS]")
            {
                section = "REINFORCEMENTS".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[FORJA]") || line.eq_ignore_ascii_case("[FORGE]") {
                section = "FORGE".into();
                continue;
            }
            if line.eq_ignore_ascii_case("[WATER]") || line.eq_ignore_ascii_case("[AGUA]") {
                section = "WATER".into();
                continue;
            }
            match section.as_str() {
                "TILES" => tile_lines.push(line.to_string()),
                "ENTITIES" => {
                    if !line.starts_with('#') {
                        entity_lines.push(line.to_string());
                    }
                }
                "OBJECTS" => {
                    if !line.starts_with('#') {
                        object_lines.push(line.to_string());
                    }
                }
                "ROOM_TILES" => {
                    if !line.starts_with('#') {
                        room_tile_lines.push(line.to_string());
                    }
                }
                "MISSION" => {
                    mission_lines.push(raw.to_string());
                }
                "OBJECTIVE" => objective_lines.push(line.to_string()),
                "NOTES" => {
                    notes_lines.push(raw.to_string());
                }
                "DOORS" => {
                    if !line.starts_with('#') {
                        door_lines.push(line.to_string());
                    }
                }
                "STAIRS" => {
                    if !line.starts_with('#') {
                        stair_lines.push(line.to_string());
                    }
                }
                "TILE_ROT" => {
                    if !line.starts_with('#') {
                        tile_rot_lines.push(line.to_string());
                    }
                }
                "TRAPS" => {
                    if !line.starts_with('#') {
                        trap_lines.push(line.to_string());
                    }
                }
                "DARKNESS" => {
                    if !line.starts_with('#') {
                        darkness_lines.push(line.to_string());
                    }
                }
                "TELEPORT" => {
                    if !line.starts_with('#') {
                        teleport_lines.push(line.to_string());
                    }
                }
                "MINE_GOLD" => {
                    if !line.starts_with('#') {
                        mine_gold_lines.push(line.to_string());
                    }
                }
                "TRAPDOOR" => {
                    if !line.starts_with('#') {
                        trapdoor_lines.push(line.to_string());
                    }
                }
                "TUNNEL" => {
                    if !line.starts_with('#') {
                        tunnel_lines.push(line.to_string());
                    }
                }
                "PORTAL" => {
                    if !line.starts_with('#') {
                        portal_lines.push(line.to_string());
                    }
                }
                "EXIT" => {
                    if !line.starts_with('#') {
                        exit_line = Some(line.to_string());
                    }
                }
                "ROOM_NOTE" => {
                    if !line.starts_with('#') {
                        room_note_lines.push(line.to_string());
                    }
                }
                "LABEL" => {
                    if !line.starts_with('#') {
                        label_lines.push(line.to_string());
                    }
                }
                "ENTRY" => {
                    if !line.starts_with('#') {
                        entry_lines.push(line.to_string());
                    }
                }
                "LOCK" => {
                    if !line.starts_with('#') {
                        lock_lines.push(line.to_string());
                    }
                }
                "EFFECT" => {
                    if !line.starts_with('#') {
                        effect_lines.push(line.to_string());
                    }
                }
                "RIFT" => {
                    if !line.starts_with('#') {
                        rift_lines.push(line.to_string());
                    }
                }
                "HEART" => {
                    if !line.starts_with('#') {
                        heart_lines.push(line.to_string());
                    }
                }
                "REINFORCEMENTS" => {
                    if !line.starts_with('#') {
                        reinforcement_lines.push(line.to_string());
                    }
                }
                "FORGE" => {
                    if !line.starts_with('#') {
                        forge_hazard_room = Some(
                            line.trim()
                                .parse::<u32>()
                                .map_err(|_| format!("Sala de forja inválida: '{line}'"))?,
                        );
                    }
                }
                "WATER" => {
                    if !line.starts_with('#') {
                        water_lines.push(line.to_string());
                    }
                }
                "REPUTATION" => {
                    if !line.starts_with('#') {
                        let raw = line
                            .split_once('=')
                            .map(|(k, v)| {
                                if matches!(
                                    k.trim().to_lowercase().as_str(),
                                    "inicial" | "start" | "tokens"
                                ) {
                                    v.trim()
                                } else {
                                    line.trim()
                                }
                            })
                            .unwrap_or(line.trim());
                        reputation = raw
                            .parse::<u32>()
                            .map_err(|_| format!("Fichas de reputación inválidas: '{line}'"))?;
                    }
                }
                _ => {
                    if !line.starts_with('#') {
                        return Err(format!("Línea fuera de sección: '{}'", line));
                    }
                }
            }
        }

        if tile_lines.is_empty() {
            return Err("La sección [TILES] está vacía".into());
        }

        let (mut tiles, mut room_ids, width, height) = parse_tiles(&tile_lines)?;
        let mut undetectable_traps: Vec<(i32, i32)> = Vec::new();
        let mut slide_tiles: Vec<SlideTile> = Vec::new();
        for line in &trap_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!(
                    "Trampa inválida: '{line}' (x, y, foso|lanza|bloque|hacha|cuchilla|acido|enredadera|arenas|desliz)"
                ));
            }
            let x: i32 = parts[0]
                .parse()
                .map_err(|_| format!("x inválida en '{line}'"))?;
            let y: i32 = parts[1]
                .parse()
                .map_err(|_| format!("y inválida en '{line}'"))?;
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                return Err(format!("Trampa fuera del mapa en '{line}'"));
            }
            let kind = parts[2].to_ascii_lowercase();
            let idx = y as usize * width + x as usize;
            let (mut discovered, mut active, mut identified) = (false, true, false);
            let mut undetectable = false;
            let is_slide = matches!(
                kind.as_str(),
                "desliz" | "deslizamiento" | "resbalon" | "resbalón" | "slide"
            );
            let flag_start = if is_slide && parts.len() >= 5 {
                let tx: i32 = parts[3]
                    .parse()
                    .map_err(|_| format!("Destino X inválido en '{line}'"))?;
                let ty: i32 = parts[4]
                    .parse()
                    .map_err(|_| format!("Destino Y inválido en '{line}'"))?;
                if tx < 0 || ty < 0 || tx as usize >= width || ty as usize >= height {
                    return Err(format!(
                        "Destino de deslizamiento fuera del mapa en '{line}'"
                    ));
                }
                slide_tiles.push(SlideTile {
                    from_x: x,
                    from_y: y,
                    to_x: tx,
                    to_y: ty,
                });
                5
            } else {
                3
            };
            for flag in parts.iter().skip(flag_start) {
                match flag.trim().to_ascii_lowercase().as_str() {
                    "descubierta" | "discovered" => discovered = true,
                    "identificada" | "identified" => identified = true,
                    "inactiva" | "inactive" => active = false,
                    "indetectable" | "undetectable" => undetectable = true,
                    other => {
                        return Err(format!(
                            "Indicador de trampa desconocido '{other}' en '{line}'"
                        ));
                    }
                }
            }
            if undetectable {
                undetectable_traps.push((x, y));
            }
            let tile = match kind.as_str() {
                "foso" | "pit" => Tile::Pit {
                    discovered,
                    active,
                    identified,
                },
                "lanza" | "spear" => Tile::Trap {
                    kind: TrapType::Spear,
                    discovered,
                    active,
                    identified,
                },
                "bloque" | "bloque_movil" | "bloque_móvil" | "falling_block" | "derrumbar"
                | "escombros" => Tile::Trap {
                    kind: TrapType::FallingBlock,
                    discovered,
                    active,
                    identified,
                },
                "hacha" | "swinging_axe" | "axe" => Tile::Trap {
                    kind: TrapType::SwingingAxe,
                    discovered,
                    active,
                    identified,
                },
                "cuchilla" | "blade" | "swinging_blade" | "pendulo" | "péndulo" | "pendulum"
                | "pendulum_trigger" => Tile::Trap {
                    kind: TrapType::PendulumTrigger,
                    discovered,
                    active,
                    identified,
                },
                "pendulo_zona" | "péndulo_zona" | "pendulum_area" | "pendulum_blade" | "hoja"
                | "zona_pendulo" => Tile::Trap {
                    kind: TrapType::PendulumArea,
                    discovered,
                    active,
                    identified,
                },
                "acido" | "ácido" | "acid" => Tile::Trap {
                    kind: TrapType::Acid,
                    discovered,
                    active,
                    identified,
                },
                "enredadera" | "vine" => Tile::Trap {
                    kind: TrapType::Vine,
                    discovered,
                    active,
                    identified,
                },
                "estalactita" | "stalactite" => Tile::Trap {
                    kind: TrapType::Stalactite,
                    discovered,
                    active,
                    identified,
                },
                "errante" | "wandering" | "wandering_monster" => Tile::Trap {
                    kind: TrapType::WanderingMonster,
                    discovered,
                    active,
                    identified,
                },
                "arenas" | "arenas_movedizas" | "arena_movediza" | "quicksand" => Tile::Trap {
                    kind: TrapType::Quicksand,
                    discovered,
                    active,
                    identified,
                },
                "desliz" | "deslizamiento" | "resbalon" | "resbalón" | "slide" => Tile::Trap {
                    kind: TrapType::Slide,
                    discovered,
                    active,
                    identified,
                },
                other => {
                    return Err(format!("Tipo de trampa desconocido '{other}' en '{line}'"));
                }
            };
            tiles[idx] = tile;
        }
        // Escaleras, trampas y fosos dentro de una sala heredan su número
        // (en el texto son sala 0, pero pertenecen a la habitación). Se
        // evalúan por componentes conexas para que grupos como el Péndulo
        // Cortante (activador + zona plateada) hereden la sala completa.
        {
            let walkable = |tile: &Tile| {
                matches!(
                    tile,
                    Tile::Floor
                        | Tile::Stairs
                        | Tile::Trap { .. }
                        | Tile::Pit { .. }
                        | Tile::Door { open: true }
                        | Tile::SecretDoor {
                            discovered: true,
                            open: true
                        }
                )
            };
            let special =
                |tile: &Tile| matches!(tile, Tile::Stairs | Tile::Trap { .. } | Tile::Pit { .. });
            let mut visited = vec![vec![false; width]; height];
            let mut assign: Vec<(usize, usize, u32)> = Vec::new();
            for y in 0..height {
                for x in 0..width {
                    if room_ids[y][x] != 0 || visited[y][x] || !special(&tiles[y * width + x]) {
                        continue;
                    }
                    // Componente conexa de casillas especiales sin sala.
                    let mut comp: Vec<(usize, usize)> = Vec::new();
                    let mut stack = vec![(x, y)];
                    visited[y][x] = true;
                    while let Some((cx, cy)) = stack.pop() {
                        comp.push((cx, cy));
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let nx = cx as i32 + dx;
                            let ny = cy as i32 + dy;
                            if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                                continue;
                            }
                            let (nx, ny) = (nx as usize, ny as usize);
                            if visited[ny][nx]
                                || room_ids[ny][nx] != 0
                                || !special(&tiles[ny * width + nx])
                            {
                                continue;
                            }
                            visited[ny][nx] = true;
                            stack.push((nx, ny));
                        }
                    }
                    let comp_set: std::collections::HashSet<(usize, usize)> =
                        comp.iter().copied().collect();
                    let mut counts: std::collections::HashMap<u32, usize> =
                        std::collections::HashMap::new();
                    let mut boundary = 0usize;
                    for &(cx, cy) in &comp {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let nx = cx as i32 + dx;
                            let ny = cy as i32 + dy;
                            if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                                continue;
                            }
                            let (nx, ny) = (nx as usize, ny as usize);
                            if comp_set.contains(&(nx, ny)) {
                                continue;
                            }
                            let idx = ny * width + nx;
                            if !walkable(&tiles[idx]) {
                                continue;
                            }
                            boundary += 1;
                            *counts.entry(room_ids[ny][nx]).or_insert(0) += 1;
                        }
                    }
                    let inherited = counts
                        .iter()
                        .find_map(|(&room, &n)| (room > 0 && n == boundary).then_some(room));
                    let inherited = inherited.or_else(|| {
                        // Escalera en el borde de una sala: si hay una sala
                        // claramente dominante entre sus vecinas, es suya.
                        if comp.len() == 1 && matches!(tiles[y * width + x], Tile::Stairs) {
                            let mut top: Vec<(u32, usize)> =
                                counts.into_iter().filter(|(r, _)| *r > 0).collect();
                            top.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
                            if let Some(&(room, n)) = top.first()
                                && n >= 2
                                && top.get(1).is_none_or(|(_, n2)| n > *n2)
                            {
                                return Some(room);
                            }
                        }
                        None
                    });
                    if let Some(room) = inherited {
                        for (cx, cy) in comp {
                            assign.push((cx, cy, room));
                        }
                    }
                }
            }
            for (x, y, room) in assign {
                room_ids[y][x] = room;
            }
        }

        let mut entries: Vec<(i32, i32)> = Vec::new();
        for line in &entry_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 2 {
                return Err(format!("Entrada inválida: '{}' (x, y)", line));
            }
            let x: i32 = parts[0]
                .parse()
                .map_err(|_| format!("Coordenada x inválida: '{}'", parts[0]))?;
            let y: i32 = parts[1]
                .parse()
                .map_err(|_| format!("Coordenada y inválida: '{}'", parts[1]))?;
            if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
                return Err(format!("Entrada ({x},{y}) fuera del tablero"));
            }
            let idx = y as usize * width + x as usize;
            tiles[idx] = Tile::Floor;
            room_ids[y as usize][x as usize] = 0;
            entries.push((x, y));
        }
        let mut hero_spawns: Vec<(i32, i32)> = Vec::new();
        let mut entity_placements = Vec::new();
        let mut furniture = Vec::new();
        let mut wandering: Vec<String> = vec!["Goblin".to_string()];
        let mut special_treasures: Vec<SpecialTreasure> = Vec::new();

        for line in &entity_lines {
            // Directiva de misión: Wandering, Orco, Momia, ...
            // Variante sin disfraz: WanderingSinDisfraz, Guardia Mágico.
            if line.trim().to_ascii_lowercase().starts_with("wandering") {
                let lower = line.trim().to_ascii_lowercase();
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                let races: Vec<String> = parts
                    .into_iter()
                    .skip(1)
                    .filter(|s| !s.is_empty() && !is_default_marker(s))
                    .map(|s| s.to_string())
                    .collect();
                if !races.is_empty() {
                    if lower.contains("sin_disfraz")
                        || lower.contains("sindisfraz")
                        || lower.contains("sin disfraz")
                        || lower.contains("undisguised")
                        || lower.contains("no_disguise")
                    {
                        wandering_undisguised = Some(races);
                    } else {
                        wandering = races;
                    }
                }
                continue;
            }
            // Tesoro especial: Treasure, sala, etiqueta, oro.
            if line.trim().to_ascii_lowercase().starts_with("treasure") {
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                if parts.len() < 4 {
                    return Err(format!(
                        "Línea '{}' inválida: Treasure requiere sala,etiqueta,oro",
                        line
                    ));
                }
                let room: u32 = parts[1]
                    .parse()
                    .map_err(|_| format!("Sala inválida: '{}'", parts[1]))?;
                let gold: u32 = parts[3]
                    .parse()
                    .map_err(|_| format!("Oro inválido: '{}'", parts[3]))?;
                let extra = parts.get(4).map(|s| s.to_string());
                let extra_key = extra
                    .as_deref()
                    .map(crate::game::cartas::normalizar)
                    .unwrap_or_default();
                let random_potion = matches!(
                    extra_key.as_str(),
                    "pocion al azar" | "pocion aleatoria" | "alquimia" | "random"
                );
                let potion = if random_potion { None } else { extra };
                if let Some(name) = &potion
                    && crate::entity::shared::potion::by_name(name).is_none()
                {
                    return Err(format!("Poción desconocida: '{name}'"));
                }
                special_treasures.push(SpecialTreasure {
                    room,
                    label: parts[2].to_string(),
                    gold,
                    scroll: None,
                    weapon: None,
                    armor: None,
                    artifact: None,
                    potion,
                    equipment: None,
                    equipment_count: 0,
                    random_potion,
                    reagent: None,
                });
                continue;
            }
            // Reactivo: Reagent, sala, etiqueta, id.
            // (p. ej. `Reagent, 8, Alambique, flor_misteriosa`).
            if line.trim().to_ascii_lowercase().starts_with("reagent")
                || line.trim().to_ascii_lowercase().starts_with("reactivo")
            {
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                if parts.len() < 4 {
                    return Err(format!(
                        "Línea '{}' inválida: Reagent requiere sala,etiqueta,id",
                        line
                    ));
                }
                let room: u32 = parts[1]
                    .parse()
                    .map_err(|_| format!("Sala inválida: '{}'", parts[1]))?;
                let Some(reagent) = crate::game::alchemy::ReagentKind::from_id(parts[3]) else {
                    return Err(format!("Reactivo desconocido: '{}'", parts[3]));
                };
                special_treasures.push(SpecialTreasure {
                    room,
                    label: parts[2].to_string(),
                    gold: 0,
                    scroll: None,
                    weapon: None,
                    armor: None,
                    artifact: None,
                    potion: None,
                    equipment: None,
                    equipment_count: 0,
                    random_potion: false,
                    reagent: Some(reagent.id().to_string()),
                });
                continue;
            }
            // Equipo especial: Equipment, sala, etiqueta, id[, cantidad].
            // (p. ej. `Equipment, 21, Abrojos del cofre, abrojos`).
            if line.trim().to_ascii_lowercase().starts_with("equipment")
                || line.trim().to_ascii_lowercase().starts_with("equipo")
            {
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                if parts.len() < 4 {
                    return Err(format!(
                        "Línea '{}' inválida: Equipment requiere sala,etiqueta,id",
                        line
                    ));
                }
                let room: u32 = parts[1]
                    .parse()
                    .map_err(|_| format!("Sala inválida: '{}'", parts[1]))?;
                let Some(equipment) = crate::game::shop::special_equipment_id(parts[3]) else {
                    return Err(format!("Equipo especial desconocido: '{}'", parts[3]));
                };
                let count: u32 = parts
                    .get(4)
                    .map(|s| {
                        s.parse()
                            .map_err(|_| format!("Cantidad de equipo inválida: '{}'", s))
                    })
                    .transpose()?
                    .unwrap_or(1)
                    .max(1);
                special_treasures.push(SpecialTreasure {
                    room,
                    label: parts[2].to_string(),
                    gold: 0,
                    scroll: None,
                    weapon: None,
                    armor: None,
                    artifact: None,
                    potion: None,
                    equipment: Some(equipment.to_string()),
                    equipment_count: count,
                    random_potion: false,
                    reagent: None,
                });
                continue;
            }
            // Pergamino escondido: Scroll, sala, etiqueta, hechizo.
            // (p. ej. `Scroll, 3, Altar, Bola de Fuego`).
            if line.trim().to_ascii_lowercase().starts_with("scroll") {
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                if parts.len() < 4 {
                    return Err(format!(
                        "Línea '{}' inválida: Scroll requiere sala,etiqueta,hechizo",
                        line
                    ));
                }
                let room: u32 = parts[1]
                    .parse()
                    .map_err(|_| format!("Sala inválida: '{}'", parts[1]))?;
                let spell_name = parts[3].to_string();
                if crate::entity::shared::spell::by_name(&spell_name).is_none() {
                    return Err(format!("Hechizo desconocido: '{}'", parts[3]));
                }
                special_treasures.push(SpecialTreasure {
                    room,
                    label: parts[2].to_string(),
                    gold: 0,
                    scroll: Some(spell_name),
                    weapon: None,
                    armor: None,
                    artifact: None,
                    potion: None,
                    equipment: None,
                    equipment_count: 0,
                    random_potion: false,
                    reagent: None,
                });
                continue;
            }
            // Artefacto de un solo uso: Artifact, sala, etiqueta, id.
            // (p. ej. `Artifact, 10, Anillo del Retorno, retorno`).
            if line.trim().to_ascii_lowercase().starts_with("artifact")
                || line.trim().to_ascii_lowercase().starts_with("artefacto")
            {
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                if parts.len() < 4 {
                    return Err(format!(
                        "Línea '{}' inválida: Artifact requiere sala,etiqueta,id",
                        line
                    ));
                }
                let room: u32 = parts[1]
                    .parse()
                    .map_err(|_| format!("Sala inválida: '{}'", parts[1]))?;
                let artifact = parts[3].to_ascii_lowercase();
                if !is_known_artifact(&artifact) {
                    return Err(format!("Artefacto desconocido: '{}'", parts[3]));
                }
                special_treasures.push(SpecialTreasure {
                    room,
                    label: parts[2].to_string(),
                    gold: 0,
                    scroll: None,
                    weapon: None,
                    armor: None,
                    artifact: Some(artifact),
                    potion: None,
                    equipment: None,
                    equipment_count: 0,
                    random_potion: false,
                    reagent: None,
                });
                continue;
            }
            // Armadura/artefacto escondido: Armor, sala, etiqueta, id.
            // (p. ej. `Armor, 4, Armero B, borin`).
            if line.trim().to_ascii_lowercase().starts_with("armor")
                || line.trim().to_ascii_lowercase().starts_with("armadura")
            {
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                if parts.len() < 4 {
                    return Err(format!(
                        "Línea '{}' inválida: Armor requiere sala,etiqueta,id",
                        line
                    ));
                }
                let room: u32 = parts[1]
                    .parse()
                    .map_err(|_| format!("Sala inválida: '{}'", parts[1]))?;
                let armor_id = parts[3].to_ascii_lowercase();
                if crate::game::shop::armor_item(&armor_id).is_none() {
                    return Err(format!("Armadura desconocida: '{}'", parts[3]));
                }
                special_treasures.push(SpecialTreasure {
                    room,
                    label: parts[2].to_string(),
                    gold: 0,
                    scroll: None,
                    weapon: None,
                    armor: Some(armor_id),
                    artifact: None,
                    potion: None,
                    equipment: None,
                    equipment_count: 0,
                    random_potion: false,
                    reagent: None,
                });
                continue;
            }
            // Arma escondida: Weapon, sala, etiqueta, arma.
            // (p. ej. `Weapon, 4, Armero, Espada larga`).
            if line.trim().to_ascii_lowercase().starts_with("weapon") {
                let parts: Vec<&str> = line.split(',').map(str::trim).collect();
                if parts.len() < 4 {
                    return Err(format!(
                        "Línea '{}' inválida: Weapon requiere sala,etiqueta,arma",
                        line
                    ));
                }
                let room: u32 = parts[1]
                    .parse()
                    .map_err(|_| format!("Sala inválida: '{}'", parts[1]))?;
                let weapon_name = parts[3].to_string();
                if crate::entity::shared::weapon::by_name(&weapon_name).is_none() {
                    return Err(format!("Arma desconocida: '{}'", parts[3]));
                }
                special_treasures.push(SpecialTreasure {
                    room,
                    label: parts[2].to_string(),
                    gold: 0,
                    scroll: None,
                    weapon: Some(weapon_name),
                    armor: None,
                    artifact: None,
                    potion: None,
                    equipment: None,
                    equipment_count: 0,
                    random_potion: false,
                    reagent: None,
                });
                continue;
            }
            match parse_entity_line(line, &tiles, &room_ids, width, height)? {
                EntityKind::Hero {
                    x,
                    y,
                    room,
                    race,
                    class,
                    weapon,
                    spells,
                } => {
                    hero_spawns.push((x, y));
                    let mut entity = crate::entity::hero::new_hero(
                        &race,
                        &class,
                        weapon,
                        crate::entity::Position::new(x, y),
                        room,
                    );
                    if let Some(spells) = spells {
                        entity.spells.extend(spells);
                        entity.spell_used = vec![false; entity.spells.len()];
                    }
                    entity_placements.push(EntityPlacement {
                        entity,
                        declared_room: room,
                    });
                }
                EntityKind::Enemy {
                    x,
                    y,
                    room,
                    race,
                    class,
                    weapon,
                    spells,
                    attack,
                    defense_override,
                    body_override,
                    mind_override,
                    movement_override,
                    name_override,
                    terror,
                    fire_immune,
                    escape_to,
                    dormant,
                    loot_weapon,
                    loot_artifacts,
                    only_spirit_blade,
                    vulnerable_fire,
                    vulnerable_dagger,
                    is_ally,
                    is_npc,
                    agile,
                    strategist,
                    poisonous,
                    spawner,
                    roots,
                    large,
                    alas,
                    counter,
                    flight,
                    summon_goblins,
                    sleep_immune,
                    sweep,
                    silencing_snare,
                    forge_breath,
                    ranged,
                    range,
                    diagonal,
                    wake_on_hit,
                    mind_attack,
                    terror_charges,
                    rescue_flag,
                    avoid_key,
                    shapeshifter,
                    break_magic,
                    resist_damage,
                    divert_attack,
                    boss_phases,
                } => {
                    let mut entity = crate::entity::enemy::new_enemy(
                        &race,
                        &class,
                        weapon,
                        crate::entity::Position::new(x, y),
                        room,
                    );
                    if let Some(spells) = spells {
                        entity.spells.extend(spells);
                        entity.spell_used = vec![false; entity.spells.len()];
                    }
                    if let Some(attack) = attack {
                        entity.combat.attack = attack;
                    }
                    if let Some(defense) = defense_override {
                        entity.combat.defense = defense;
                    }
                    if let Some(body) = body_override {
                        entity.vitality.body = body;
                        entity.vitality.max_body = body;
                    }
                    if let Some(mind) = mind_override {
                        entity.vitality.mind = mind;
                        entity.vitality.max_mind = mind;
                    }
                    if let Some(movement) = movement_override {
                        entity.fixed_movement = movement;
                    }
                    if let Some(name) = name_override {
                        entity.identity.name = name;
                        // Las criaturas con nombre propio son inmunes al aturdimiento.
                        entity.stun_immune = true;
                    }
                    if let Some(terror) = terror {
                        entity.terror_spells = terror;
                        entity.terror_used = vec![false; entity.terror_spells.len()];
                    }
                    if fire_immune.unwrap_or(false) {
                        entity.abilities.fire_immune = true;
                    }
                    entity.escape_to = escape_to;
                    if dormant.unwrap_or(false) {
                        entity.dormant = true;
                    }
                    if let Some(weapon) = loot_weapon {
                        entity.loot_weapon = Some(weapon);
                        entity.direct_loot = true;
                    }
                    entity.loot_artifacts = loot_artifacts;
                    if only_spirit_blade.unwrap_or(false) {
                        entity.only_spirit_blade = true;
                    }
                    if vulnerable_fire.unwrap_or(false) {
                        entity.vulnerable_fire = true;
                    }
                    if vulnerable_dagger.unwrap_or(false) {
                        entity.vulnerable_dagger = true;
                    }
                    if agile.unwrap_or(false) {
                        entity.abilities.agile = true;
                    }
                    if strategist.unwrap_or(false) {
                        entity.abilities.cunning_strategist = true;
                    }
                    if poisonous.unwrap_or(false) {
                        entity.abilities.poisonous = true;
                    }
                    if spawner.unwrap_or(false) {
                        entity.abilities.spawner = true;
                    }
                    if roots.unwrap_or(false) {
                        entity.abilities.grasping_roots = true;
                    }
                    if large.unwrap_or(false) {
                        entity.abilities.large = true;
                    }
                    if alas.unwrap_or(false) {
                        entity.dark_wings = true;
                    }
                    if counter.unwrap_or(false) {
                        entity.abilities.counter_spell = true;
                    }
                    if flight.unwrap_or(false) {
                        entity.abilities.dragon_flight = true;
                        entity.abilities.agile = true;
                        entity.abilities.can_cross_pits = true;
                        entity.abilities.can_pass_through_monsters = true;
                        entity.abilities.triggers_traps = false;
                    }
                    if summon_goblins.unwrap_or(false) {
                        entity.abilities.summon_goblins = true;
                    }
                    if sleep_immune.unwrap_or(false) {
                        entity.abilities.sleep_immune = true;
                    }
                    if sweep.unwrap_or(false) {
                        entity.abilities.sweep = true;
                    }
                    if silencing_snare.unwrap_or(false) {
                        entity.abilities.silencing_snare = true;
                    }
                    if forge_breath.unwrap_or(false) {
                        entity.abilities.forge_breath = true;
                    }
                    if ranged.unwrap_or(false) {
                        entity.abilities.ranged = true;
                        if range.is_none() {
                            entity.abilities.range = 99;
                        }
                    }
                    if let Some(range) = range {
                        entity.abilities.range = range;
                    }
                    if diagonal.unwrap_or(false) {
                        entity.abilities.can_attack_diagonal = true;
                    }
                    if wake_on_hit.unwrap_or(false) {
                        entity.abilities.wake_on_hit = true;
                    }
                    if mind_attack.unwrap_or(false) {
                        entity.abilities.mind_attack = true;
                    }
                    if let Some(charges) = terror_charges {
                        entity.terror_charges = vec![charges; entity.terror_spells.len()];
                    }
                    if let Some(flag) = rescue_flag {
                        entity.rescue_flag = Some(flag);
                    }
                    if let Some(key) = avoid_key {
                        entity.avoid_key = Some(key);
                    }
                    if shapeshifter.unwrap_or(false) {
                        entity.abilities.shapeshifter = true;
                    }
                    if break_magic.unwrap_or(false) {
                        entity.abilities.break_magic = true;
                    }
                    if resist_damage.unwrap_or(false) {
                        entity.abilities.resist_damage = true;
                    }
                    if divert_attack.unwrap_or(false) {
                        entity.abilities.divert_attack = true;
                    }
                    entity.boss_phases = boss_phases;
                    if is_ally {
                        entity.entity_type = EntityType::Ally;
                        entity.combat.attack = attack.unwrap_or(0);
                        entity.fixed_movement = movement_override.unwrap_or(0);
                        entity.terror_spells.clear();
                        entity.terror_used.clear();
                        entity.spells.clear();
                        entity.spell_used.clear();
                    }
                    if is_npc {
                        entity.entity_type = EntityType::Npc;
                        entity.combat.attack = 0;
                        entity.combat.defense = defense_override.unwrap_or(0);
                        entity.vitality.body = body_override.unwrap_or(1);
                        entity.vitality.max_body = entity.vitality.body;
                        entity.vitality.mind = mind_override.unwrap_or(0);
                        entity.vitality.max_mind = entity.vitality.mind;
                        entity.fixed_movement = 0;
                        entity.dormant = false;
                        entity.terror_spells.clear();
                        entity.terror_used.clear();
                        entity.spells.clear();
                        entity.spell_used.clear();
                    }
                    entity_placements.push(EntityPlacement {
                        entity,
                        declared_room: room,
                    });
                }
                EntityKind::Furniture {
                    x,
                    y,
                    room,
                    name,
                    symbol,
                    width: fw,
                    height: fh,
                    blocks_movement,
                    blocks_vision,
                    trap,
                    rotation,
                } => {
                    furniture.push(Furniture {
                        name,
                        symbol,
                        x,
                        y,
                        width: fw,
                        height: fh,
                        blocks_movement,
                        blocks_vision,
                        room_id: room,
                        trap,
                        rotation,
                        spawnlings_on_destroy: 0,
                        gold_on_destroy: 0,
                        potion_on_destroy: None,
                        monster_on_destroy: None,
                        end_turn_on_destroy: false,
                    });
                }
            }
        }

        for line in &object_lines {
            furniture.push(parse_object_line(line, &tiles, &room_ids, width, height)?);
        }

        if hero_spawns.is_empty() {
            return Err("No hay héroes definidos en [ENTITIES]".into());
        }

        // Giros de casillas/escaleras (sección opcional [TILE_ROT]).
        let mut tile_rotations: Vec<(i32, i32, u16)> = Vec::new();
        for line in &tile_rot_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!("Giro de casilla inválido: '{line}' (x, y, grados)"));
            }
            let x: i32 = parts[0]
                .parse()
                .map_err(|_| format!("x inválida en '{line}'"))?;
            let y: i32 = parts[1]
                .parse()
                .map_err(|_| format!("y inválida en '{line}'"))?;
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                return Err(format!("Giro de casilla fuera del mapa en '{line}'"));
            }
            let raw_deg = parts[2]
                .trim()
                .strip_prefix("giro=")
                .or_else(|| parts[2].trim().strip_prefix("giro:"))
                .unwrap_or(parts[2].trim());
            let deg: u16 = raw_deg
                .parse()
                .map_err(|_| format!("Giro inválido en '{line}'"))?;
            let rot = (deg / 90 % 4) * 90;
            tile_rotations.retain(|&(rx, ry, _)| rx != x || ry != y);
            if rot != 0 {
                tile_rotations.push((x, y, rot));
            }
        }

        // Escaleras declaradas explícitamente con su sala (esquinas de sala).
        for line in &stair_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!("Escalera inválida: '{line}' (x, y, sala)"));
            }
            let x: i32 = parts[0]
                .parse()
                .map_err(|_| format!("x inválida en '{line}'"))?;
            let y: i32 = parts[1]
                .parse()
                .map_err(|_| format!("y inválida en '{line}'"))?;
            let room: u32 = parts[2]
                .parse()
                .map_err(|_| format!("sala inválida en '{line}'"))?;
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                return Err(format!("Escalera fuera del mapa en '{line}'"));
            }
            tiles[y as usize * width + x as usize] = Tile::Stairs;
            room_ids[y as usize][x as usize] = room;
        }

        let max_room = room_ids
            .iter()
            .flat_map(|r| r.iter())
            .copied()
            .max()
            .unwrap_or(0);
        if let Some(room) = forge_hazard_room
            && (room == 0 || !room_ids.iter().flatten().any(|r| *r == room))
        {
            return Err(format!(
                "Sala de forja inválida: la sala {room} no existe en el mapa (máx. {max_room})"
            ));
        }
        let mut locks: Vec<MapLock> = Vec::new();
        for line in &lock_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return Err(format!("Cerradura inválida: '{line}' (x, y, E|S, objeto)"));
            }
            let x: i32 = parts[0]
                .parse()
                .map_err(|_| format!("Cerradura x inválida: '{line}'"))?;
            let y: i32 = parts[1]
                .parse()
                .map_err(|_| format!("Cerradura y inválida: '{line}'"))?;
            let dir = match parts[2].to_ascii_uppercase().as_str() {
                "E" => 0,
                "S" => 1,
                _ => return Err(format!("Cerradura con dirección inválida: '{line}'")),
            };
            locks.push(MapLock {
                x,
                y,
                dir,
                item: parts[3].to_string(),
            });
        }

        let mut active_rooms = vec![false; (max_room + 1) as usize];
        active_rooms[0] = true;

        let mut doors: Vec<DoorEdge> = Vec::new();
        for line in &door_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!(
                    "Puerta inválida: '{line}' (x, y, E|S[, secreta][, abierta])"
                ));
            }
            let x: i32 = parts[0]
                .parse()
                .map_err(|_| format!("x inválida en '{line}'"))?;
            let y: i32 = parts[1]
                .parse()
                .map_err(|_| format!("y inválida en '{line}'"))?;
            let dir = match parts[2].to_ascii_uppercase().as_str() {
                "E" | "ESTE" => 0u8,
                "S" | "SUR" => 1u8,
                _ => return Err(format!("Lado de puerta inválido en '{line}'")),
            };
            let mut secret = false;
            let mut open = false;
            let mut double = false;
            let mut kind = DoorKind::Normal;
            for flag in parts.iter().skip(3) {
                let token = flag.trim();
                if let Some(parsed) = DoorKind::parse(token) {
                    kind = parsed;
                    continue;
                }
                match token.to_ascii_lowercase().as_str() {
                    "secreta" | "secret" => secret = true,
                    "abierta" | "abierto" | "open" => open = true,
                    "doble" | "double" => double = true,
                    other => {
                        return Err(format!(
                            "Atributo de puerta desconocido '{other}' en '{line}' (secreta|abierta|doble|entrada|salida|piedra|grande|enrejada)"
                        ));
                    }
                }
            }
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                return Err(format!("Puerta fuera del mapa en '{line}'"));
            }
            doors.push(DoorEdge {
                x,
                y,
                dir,
                open,
                secret,
                was_secret: secret,
                double,
                kind,
            });
        }

        let effects = parse_effects(
            &effect_lines,
            &tiles,
            &room_ids,
            width,
            height,
            &doors,
            max_room,
        )?;

        let mut teleport_cells = Vec::new();
        for line in &teleport_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!("Teletransporte inválido: '{line}' (número, x, y)"));
            }
            let x: i32 = parts[1]
                .parse()
                .map_err(|_| format!("x inválida en '{line}'"))?;
            let y: i32 = parts[2]
                .parse()
                .map_err(|_| format!("y inválida en '{line}'"))?;
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                return Err(format!("Teletransporte fuera del mapa en '{line}'"));
            }
            for raw_number in parts[0].split('/') {
                let number: u8 = raw_number
                    .trim()
                    .parse()
                    .map_err(|_| format!("número inválido en '{line}'"))?;
                if !(2..=12).contains(&number) {
                    return Err(format!(
                        "número de teletransporte fuera de 2-12 en '{line}'"
                    ));
                }
                teleport_cells.push(TeleportCell { number, x, y });
            }
        }

        let mut trapdoors = Vec::new();
        for line in &trapdoor_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return Err(format!("Trampilla inválida: '{line}' (x1,y1,x2,y2)"));
            }
            let ax = parts[0]
                .parse()
                .map_err(|_| format!("Trampilla x1 inválida: '{line}'"))?;
            let ay = parts[1]
                .parse()
                .map_err(|_| format!("Trampilla y1 inválida: '{line}'"))?;
            let bx = parts[2]
                .parse()
                .map_err(|_| format!("Trampilla x2 inválida: '{line}'"))?;
            let by = parts[3]
                .parse()
                .map_err(|_| format!("Trampilla y2 inválida: '{line}'"))?;
            trapdoors.push(TrapdoorLink { ax, ay, bx, by });
        }

        let mut tunnels = Vec::new();
        for line in &tunnel_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return Err(format!("Túnel inválido: '{line}' (x1,y1,x2,y2)"));
            }
            tunnels.push(TunnelLink {
                ax: parts[0]
                    .parse()
                    .map_err(|_| format!("Túnel x1 inválido: '{line}'"))?,
                ay: parts[1]
                    .parse()
                    .map_err(|_| format!("Túnel y1 inválido: '{line}'"))?,
                bx: parts[2]
                    .parse()
                    .map_err(|_| format!("Túnel x2 inválido: '{line}'"))?,
                by: parts[3]
                    .parse()
                    .map_err(|_| format!("Túnel y2 inválido: '{line}'"))?,
            });
        }

        let mut portals = Vec::new();
        for line in &portal_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return Err(format!("Portal inválido: '{line}' (ax, ay, bx, by; A → B)"));
            }
            let ax: i32 = parts[0]
                .parse()
                .map_err(|_| format!("Portal xA inválido: '{line}'"))?;
            let ay: i32 = parts[1]
                .parse()
                .map_err(|_| format!("Portal yA inválido: '{line}'"))?;
            let bx: i32 = parts[2]
                .parse()
                .map_err(|_| format!("Portal xB inválido: '{line}'"))?;
            let by: i32 = parts[3]
                .parse()
                .map_err(|_| format!("Portal yB inválido: '{line}'"))?;
            if ax < 0
                || ay < 0
                || bx < 0
                || by < 0
                || ax as usize >= width
                || ay as usize >= height
                || bx as usize >= width
                || by as usize >= height
            {
                return Err(format!("Portal fuera del mapa en '{line}'"));
            }
            if (ax, ay) == (bx, by) {
                return Err(format!("Portal con A y B en la misma casilla: '{line}'"));
            }
            portals.push(PortalLink { ax, ay, bx, by });
        }

        let mut labels = Vec::new();
        for line in &label_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!("Etiqueta inválida: '{line}' (x,y,texto)"));
            }
            labels.push(MapLabel {
                x: parts[0]
                    .parse()
                    .map_err(|_| format!("Etiqueta x inválida: '{line}'"))?,
                y: parts[1]
                    .parse()
                    .map_err(|_| format!("Etiqueta y inválida: '{line}'"))?,
                text: parts[2].to_string(),
            });
        }

        let mut room_notes = Vec::new();
        for line in &room_note_lines {
            let Some((room, text)) = line.split_once(',') else {
                return Err(format!("Nota de sala inválida: '{line}' (sala, texto)"));
            };
            let room: u32 = room
                .trim()
                .parse()
                .map_err(|_| format!("Sala de nota inválida: '{line}'"))?;
            room_notes.push((room, text.trim().to_string()));
        }

        let (exit, exit_requires) = if let Some(line) = &exit_line {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 2 {
                return Err(format!("Salida inválida: '{line}' (x,y[,requiere])"));
            }
            let x = parts[0]
                .parse()
                .map_err(|_| format!("Salida x inválida: '{line}'"))?;
            let y = parts[1]
                .parse()
                .map_err(|_| format!("Salida y inválida: '{line}'"))?;
            let req = parts
                .get(2)
                .map(|v| {
                    let raw = v.trim().strip_prefix("requiere=").unwrap_or(v).trim();
                    let lower = raw.to_ascii_lowercase();
                    match lower.as_str() {
                        "libre" | "free" | "" => ExitRequirement::Free,
                        "kill_all" | "matar_todo" | "matartodo" => ExitRequirement::KillAll,
                        "objetivo" | "objective" => ExitRequirement::Objective,
                        _ => {
                            if let Some(rest) =
                                raw.split_once(':').map(|(_, r)| r.trim().to_string())
                            {
                                ExitRequirement::Item(rest)
                            } else {
                                ExitRequirement::Item(raw.to_string())
                            }
                        }
                    }
                })
                .unwrap_or_default();
            (Some((x, y)), req)
        } else {
            (None, ExitRequirement::Free)
        };

        let mine_gold = if let Some(line) = mine_gold_lines.first() {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 2 {
                return Err(format!("Oro de mina inválido: '{line}' (sala, cantidad)"));
            }
            Some(MineGold {
                room: parts[0]
                    .parse()
                    .map_err(|_| format!("sala inválida en '{line}'"))?,
                amount: parts[1]
                    .parse()
                    .map_err(|_| format!("cantidad inválida en '{line}'"))?,
            })
        } else {
            None
        };

        let intro = {
            let text = mission_lines.join("\n").trim().to_string();
            if text.is_empty() { None } else { Some(text) }
        };
        let notes = {
            let text = notes_lines.join("\n").trim().to_string();
            if text.is_empty() { None } else { Some(text) }
        };
        let rift = if rift_lines.is_empty() {
            None
        } else {
            let mut spawn = false;
            let mut clear_on_clear = false;
            for line in &rift_lines {
                if let Some((k, v)) = line.split_once('=') {
                    match k.trim().to_ascii_lowercase().as_str() {
                        "spawn" | "invocar" => {
                            spawn = matches!(
                                v.trim().to_ascii_lowercase().as_str(),
                                "1" | "si" | "sí" | "true" | "yes"
                            );
                        }
                        "clear" | "limpiar" | "retirar" => {
                            clear_on_clear = matches!(
                                v.trim().to_ascii_lowercase().as_str(),
                                "1" | "si" | "sí" | "true" | "yes"
                            );
                        }
                        _ => {}
                    }
                }
            }
            let cells: Vec<(i32, i32)> = tiles
                .iter()
                .enumerate()
                .filter(|(_, t)| matches!(t, Tile::Blocked))
                .map(|(i, _)| ((i % width) as i32, (i / width) as i32))
                .collect();
            Some(RiftSpec {
                cells,
                spawn,
                clear_on_clear,
            })
        };
        let heart = heart_lines.first().and_then(|line| {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() >= 2 {
                Some((parts[0].parse::<i32>().ok()?, parts[1].parse::<i32>().ok()?))
            } else {
                None
            }
        });
        let mut reinforcements = Vec::new();
        if !reinforcement_lines.is_empty() {
            let mut cells: Vec<(i32, i32)> = Vec::new();
            let mut races: Vec<String> = Vec::new();
            let mut per_turn = 1u8;
            let mut roll_red = false;
            for line in &reinforcement_lines {
                let Some((key, value)) = line.split_once('=') else {
                    return Err(format!("Refuerzo inválido: '{line}' (clave = valor)"));
                };
                let key = key.trim().to_ascii_lowercase();
                let value = value.trim();
                match key.as_str() {
                    "celdas" | "casillas" | "cells" => {
                        for raw in value.split(';') {
                            let raw = raw.trim();
                            if raw.is_empty() {
                                continue;
                            }
                            let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
                            if parts.len() < 2 {
                                return Err(format!("Casilla de refuerzo inválida: '{raw}'"));
                            }
                            let x: i32 = parts[0]
                                .parse()
                                .map_err(|_| format!("x inválida en refuerzo: '{raw}'"))?;
                            let y: i32 = parts[1]
                                .parse()
                                .map_err(|_| format!("y inválida en refuerzo: '{raw}'"))?;
                            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                                return Err(format!("Casilla de refuerzo fuera del mapa: '{raw}'"));
                            }
                            if matches!(
                                tiles[y as usize * width + x as usize],
                                Tile::Wall | Tile::Blocked
                            ) {
                                return Err(format!("Casilla de refuerzo sobre muro: '{raw}'"));
                            }
                            cells.push((x, y));
                        }
                    }
                    "razas" | "razas_monstruo" | "races" => {
                        for raw in value.split(';') {
                            let raw = raw.trim();
                            if raw.is_empty() {
                                continue;
                            }
                            if !crate::entity::enemy::is_known_race(raw) {
                                return Err(format!("Raza de refuerzo desconocida: '{raw}'"));
                            }
                            races.push(raw.to_string());
                        }
                    }
                    "por_turno" | "per_turn" => {
                        per_turn = value
                            .parse()
                            .map_err(|_| format!("por_turno inválido: '{value}'"))?;
                    }
                    "dado_rojo" | "roll_red" => {
                        roll_red = parse_bool(value)?;
                    }
                    other => return Err(format!("Clave de refuerzo desconocida: '{other}'")),
                }
            }
            if cells.is_empty() {
                return Err("[REFUERZOS] sin casillas de aparición".into());
            }
            if races.is_empty() {
                return Err("[REFUERZOS] sin razas reconocidas".into());
            }
            if per_turn == 0 {
                return Err("por_turno inválido en refuerzo: debe ser al menos 1".into());
            }
            reinforcements.push(ReinforcementSpec {
                cells,
                races,
                per_turn,
                roll_red,
            });
        }

        let mut room_tiles: Vec<RoomTile> = Vec::new();
        for line in &room_tile_lines {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 2 {
                return Err(format!(
                    "Tile de habitación inválido: '{line}' (sala, imagen[, opciones])"
                ));
            }
            let room: u32 = parts[0]
                .parse()
                .map_err(|_| format!("Sala inválida en tile de habitación: '{line}'"))?;
            if room == 0 {
                return Err(format!(
                    "Un tile de habitación no puede ser de pasillo: '{line}'"
                ));
            }
            let image = parts[1].to_string();
            if crate::map::room_tile::room_tile_path(&image).is_none() {
                return Err(format!(
                    "Imagen de tile de habitación desconocida: '{image}'"
                ));
            }
            let mut kind = RoomTileKind::Normal;
            let mut rect: [Option<i32>; 4] = [None; 4];
            let mut rotation: u16 = 0;
            let mut doors: Vec<(i32, i32)> = Vec::new();
            for token in parts.iter().skip(2) {
                let token = token.trim();
                if token.is_empty() {
                    continue;
                }
                let (key, value) = match token.split_once('=') {
                    Some((k, v)) => (k.trim().to_ascii_lowercase(), v.trim()),
                    None => ("tipo".to_string(), token),
                };
                match key.as_str() {
                    "tipo" | "kind" | "tile" => match value.to_ascii_lowercase().as_str() {
                        "normal" => kind = RoomTileKind::Normal,
                        "giratoria" | "rotating" => kind = RoomTileKind::Rotating,
                        "sanctasanctorum" | "sanctasanctórum" | "sanctum" => {
                            kind = RoomTileKind::Sanctum
                        }
                        "tobogan" | "tobogán" | "slide" | "ice_slide" => {
                            kind = RoomTileKind::IceSlide
                        }
                        other => {
                            return Err(format!(
                                "Tipo de tile de habitación desconocido '{other}' en '{line}'"
                            ));
                        }
                    },
                    "x" | "y" | "w" | "h" | "ancho" | "alto" => {
                        let n: i32 = value.parse().map_err(|_| {
                            format!("Valor '{value}' inválido para {key} en '{line}'")
                        })?;
                        let slot = match key.as_str() {
                            "x" => 0,
                            "y" => 1,
                            "w" | "ancho" => 2,
                            "h" | "alto" => 3,
                            _ => unreachable!(),
                        };
                        rect[slot] = Some(n);
                    }
                    "giro" | "rot" | "rotacion" | "rotación" | "rotation" => {
                        let degrees: i32 = value
                            .trim_end_matches("º")
                            .trim_end_matches("°")
                            .parse()
                            .map_err(|_| {
                                format!(
                                    "Rotación inválida '{value}' en '{line}' (0, 90, 180 o 270)"
                                )
                            })?;
                        rotation = match degrees {
                            0 => 0,
                            90 => 90,
                            180 => 180,
                            270 => 270,
                            _ => {
                                return Err(format!(
                                    "Rotación de tile de habitación inválida '{value}' en '{line}' (0, 90, 180 o 270)"
                                ));
                            }
                        };
                    }
                    "puertas" | "doors" => {
                        doors.clear();
                        for raw in value.split(';') {
                            let raw = raw.trim();
                            if raw.is_empty() {
                                continue;
                            }
                            let pair = raw
                                .split_once(':')
                                .or_else(|| raw.split_once('/'))
                                .ok_or_else(|| {
                                    format!("Puerta inválida '{raw}' en '{line}' (usa x:y;x:y;...)")
                                })?;
                            let px: i32 = pair.0.trim().parse().map_err(|_| {
                                format!("Coordenada x inválida '{raw}' en '{line}'")
                            })?;
                            let py: i32 = pair.1.trim().parse().map_err(|_| {
                                format!("Coordenada y inválida '{raw}' en '{line}'")
                            })?;
                            doors.push((px, py));
                        }
                    }
                    other => {
                        return Err(format!(
                            "Opción de tile de habitación desconocida '{other}' en '{line}'"
                        ));
                    }
                }
            }
            if room_tiles.iter().any(|rt| rt.room == room) {
                return Err(format!(
                    "La sala {room} tiene más de un tile de habitación (id duplicado)"
                ));
            }
            let mut min_x = i32::MAX;
            let mut min_y = i32::MAX;
            let mut max_x = i32::MIN;
            let mut max_y = i32::MIN;
            for (y, row) in room_ids.iter().enumerate().take(height) {
                for (x, id) in row.iter().enumerate().take(width) {
                    if *id == room {
                        min_x = min_x.min(x as i32);
                        min_y = min_y.min(y as i32);
                        max_x = max_x.max(x as i32);
                        max_y = max_y.max(y as i32);
                    }
                }
            }
            if min_x > max_x || min_y > max_y {
                return Err(format!(
                    "Tile de habitación para sala inexistente {room}: '{line}'"
                ));
            }
            let explicit_any = rect.iter().any(Option::is_some);
            let (x, y, w, h) = if explicit_any {
                let [Some(x), Some(y), Some(w), Some(h)] = rect else {
                    return Err(format!(
                        "El rectángulo explícito del tile necesita x, y, w y h: '{line}'"
                    ));
                };
                if w <= 0 || h <= 0 {
                    return Err(format!(
                        "Dimensiones de tile de habitación inválidas en '{line}'"
                    ));
                }
                (x, y, w as u32, h as u32)
            } else {
                (
                    min_x,
                    min_y,
                    (max_x - min_x + 1) as u32,
                    (max_y - min_y + 1) as u32,
                )
            };
            let mut tile = RoomTile {
                room,
                image,
                kind,
                x,
                y,
                w,
                h,
                rotation,
                doors,
            };
            if tile.x < 0
                || tile.y < 0
                || tile.x + tile.w as i32 > width as i32
                || tile.y + tile.h as i32 > height as i32
            {
                return Err(format!(
                    "Tile de habitación fuera del tablero en ({},{} {}x{}): '{line}'",
                    tile.x, tile.y, tile.w, tile.h
                ));
            }
            if tile.kind == RoomTileKind::Rotating {
                if tile.doors.len() != 4 {
                    return Err(format!(
                        "La Sala Giratoria necesita 4 puertas (puertas=x:y;...): '{line}'"
                    ));
                }
                for &(dx, dy) in &tile.doors {
                    if dx < 0 || dy < 0 || dx >= width as i32 || dy >= height as i32 {
                        return Err(format!(
                            "Puerta de Sala Giratoria fuera del tablero ({dx},{dy}): '{line}'"
                        ));
                    }
                    if tile.contains(dx, dy) {
                        return Err(format!(
                            "La puerta de Sala Giratoria ({dx},{dy}) debe estar fuera del tile: '{line}'"
                        ));
                    }
                }
            } else if !tile.doors.is_empty() {
                return Err(format!(
                    "Solo la Sala Giratoria puede declarar puertas: '{line}'"
                ));
            }
            // Evita rectángulos duplicados exactos en el mismo mapa.
            if room_tiles
                .iter()
                .any(|rt| rt.x == tile.x && rt.y == tile.y && rt.w == tile.w && rt.h == tile.h)
            {
                return Err(format!(
                    "Tile de habitación solapado con la misma geometría en '{line}'"
                ));
            }
            tile.doors.shrink_to_fit();
            room_tiles.push(tile);
        }

        let water = if water_lines.is_empty() {
            None
        } else {
            let mut rules = WaterRules::default();
            for line in &water_lines {
                let Some((key, value)) = line.split_once('=') else {
                    return Err(format!("Regla de agua inválida: '{line}' (clave=valor)"));
                };
                let key = key.trim().to_ascii_lowercase();
                let value = value.trim();
                match key.as_str() {
                    "inmersion" | "inmersión" | "submerged" => {
                        rules.submerged = match value.to_lowercase().as_str() {
                            "total" | "toda" | "todo" | "si" | "sí" | "1" | "true" | "yes" => true,
                            "no" | "0" | "false" | "parcial" => false,
                            other => return Err(format!("Inmersión inválida: '{other}'")),
                        };
                    }
                    "salas" | "rooms" => {
                        rules.rooms.clear();
                        for raw in value.split(';') {
                            let raw = raw.trim();
                            if raw.is_empty() {
                                continue;
                            }
                            let room: u32 = raw
                                .parse()
                                .map_err(|_| format!("Sala de agua inválida: '{raw}'"))?;
                            if room == 0 || room as usize >= active_rooms.len() {
                                return Err(format!("Sala de agua inexistente: '{raw}'"));
                            }
                            rules.rooms.push(room);
                        }
                    }
                    "respiracion" | "respiración" | "breathing" => match value
                        .to_lowercase()
                        .as_str()
                    {
                        "magica" | "mágica" | "magical" => rules.magical_breathing = true,
                        "orbes" | "orb" | "orbes_magicos" | "orbes_mágicos" => {
                            rules.magical_breathing = false
                        }
                        "ninguna" | "none" | "normal" => rules.magical_breathing = false,
                        other => return Err(format!("Modo de respiración desconocido: '{other}'")),
                    },
                    "apnea" | "apnea_turnos" | "turnos_aire" => {
                        rules.apnea_turns = value
                            .parse()
                            .map_err(|_| format!("Apnea inválida: '{value}'"))?;
                    }
                    "dano_mente" | "daño_mente" | "damage_to_mind" => {
                        rules.damage_to_mind = parse_bool(value)?;
                    }
                    "movimiento" | "movimiento_extra" | "movement_die_bonus" => {
                        rules.movement_die_bonus = parse_bool(value)?;
                    }
                    "chimenea" | "chimenea_azul" | "blue_chimney_room" => {
                        let room: u32 = value
                            .parse()
                            .map_err(|_| format!("Sala de chimenea inválida: '{value}'"))?;
                        if room == 0 || room as usize >= active_rooms.len() {
                            return Err(format!("Sala de chimenea inexistente: '{value}'"));
                        }
                        rules.blue_chimney_room = Some(room);
                    }
                    other => return Err(format!("Clave de agua desconocida: '{other}'")),
                }
            }
            if !rules.submerged && rules.rooms.is_empty() {
                rules.submerged = true;
            }
            rules.is_active().then_some(rules)
        };

        let darkness = if darkness_lines.is_empty() {
            None
        } else {
            let mut rules = DarknessRules::default();
            for line in &darkness_lines {
                let lower = line.trim().to_lowercase();
                let Some((key, value)) = lower.split_once('=') else {
                    if let Ok(radius) = lower.parse::<u32>() {
                        rules.vision_radius = Some(radius);
                        continue;
                    }
                    return Err(format!("Línea de oscuridad inválida: '{line}'"));
                };
                let key = key.trim();
                let value = value.trim();
                match key {
                    "radio" | "vision" | "visión" | "distancia" | "radius" => {
                        rules.vision_radius = Some(
                            value
                                .parse()
                                .map_err(|_| format!("Radio de visión inválido: '{value}'"))?,
                        );
                    }
                    "ataque" | "ataque_ciego" | "penalizacion" | "penalización"
                    | "attack_penalty" => {
                        rules.attack_penalty.clear();
                        for raw in value.split([',', ';']).map(str::trim) {
                            if raw.is_empty() {
                                continue;
                            }
                            rules.attack_penalty.push(raw.parse::<u8>().map_err(|_| {
                                format!("Penalización de ataque inválida: '{raw}'")
                            })?);
                        }
                    }
                    "magica" | "mágica" | "magic" => {
                        if parse_bool(value)? && rules.attack_penalty.is_empty() {
                            rules.attack_penalty = vec![2, 1];
                        }
                    }
                    "salas" | "habitaciones" | "rooms" => {
                        rules.rooms.clear();
                        for raw in value.split([',', ';']).map(str::trim) {
                            if raw.is_empty() {
                                continue;
                            }
                            rules.rooms.push(raw.parse::<u32>().map_err(|_| {
                                format!("Sala inválida en oscuridad/niebla: '{raw}'")
                            })?);
                        }
                    }
                    "zonas" | "zonas_mapa" | "areas" | "áreas" => {
                        rules.areas.clear();
                        for raw in value.split(';').map(str::trim) {
                            if raw.is_empty() {
                                continue;
                            }
                            let pos = parse_position(raw).map_err(|_| {
                                format!("Área de oscuridad/niebla inválida: '{raw}' (usa x,y)")
                            })?;
                            if pos.x < 0
                                || pos.y < 0
                                || pos.x as usize >= width
                                || pos.y as usize >= height
                            {
                                return Err(format!(
                                    "Área de oscuridad/niebla fuera del mapa: ({},{})",
                                    pos.x, pos.y
                                ));
                            }
                            rules.areas.push((pos.x, pos.y));
                        }
                    }
                    "ambito" | "ámbito" | "scope" | "aplica" => {
                        rules.scope = match value.trim() {
                            "salas" | "sala" | "habitaciones" | "rooms" => DarknessScope::Rooms,
                            "pasillos" | "pasillo" | "corredores" | "corridors" => {
                                DarknessScope::Corridors
                            }
                            "ambos" | "todo" | "todos" | "all" | "salas_y_pasillos" => {
                                DarknessScope::All
                            }
                            other => {
                                return Err(format!(
                                    "Ámbito de oscuridad/niebla inválido: '{other}' (salas|pasillos|ambos)"
                                ));
                            }
                        };
                    }
                    other => return Err(format!("Clave de oscuridad desconocida: '{other}'")),
                }
            }
            rules.area_cells =
                expand_darkness_areas(&rules.areas, &tiles, &room_ids, width, height);
            rules.area_cells.sort_unstable();
            rules.area_cells.dedup();
            (rules.vision_radius.is_some()
                || !rules.attack_penalty.is_empty()
                || !rules.areas.is_empty())
            .then_some(rules)
        };

        Ok(Self {
            width,
            height,
            tiles,
            visible: vec![vec![false; width]; height],
            room_ids,
            hero_spawns,
            entity_placements,
            furniture,
            active_rooms,
            wandering,
            special_treasures,
            tile_rotations,
            doors,
            open_passages: Vec::new(),
            edge_walls,
            intro,
            objective: (!objective_lines.is_empty()).then(|| objective_lines.join(" ")),
            notes,
            objective_ends,
            teleport_cells,
            mine_gold,
            trapdoors,
            tunnels,
            portals,
            room_tiles,
            exit,
            exit_requires,
            locks,
            entries,
            room_notes,
            labels,
            no_shop,
            black_market,
            disguise,
            reputation,
            wandering_undisguised,
            effects,
            rift,
            heart,
            reinforcements,
            forge_hazard_room,
            water,
            darkness,
            slide_tiles,
            undetectable_traps,
            delthrak_potions: false,
        })
    }

    pub fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        Some(y as usize * self.width + x as usize)
    }

    pub fn tile_at(&self, x: i32, y: i32) -> Option<&Tile> {
        let idx = self.index(x, y)?;
        Some(&self.tiles[idx])
    }

    pub fn tile_at_mut(&mut self, x: i32, y: i32) -> Option<&mut Tile> {
        let idx = self.index(x, y)?;
        Some(&mut self.tiles[idx])
    }

    /// Giro visual (grados) de una casilla o ficha de escalera.
    pub fn tile_rotation_at(&self, x: i32, y: i32) -> u16 {
        self.tile_rotations
            .iter()
            .rev()
            .find(|(rx, ry, _)| *rx == x && *ry == y)
            .map(|(_, _, rot)| *rot % 360)
            .unwrap_or(0)
    }

    pub fn room_id_at(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return 0;
        }
        self.room_ids[y as usize][x as usize]
    }

    /// Tile de habitación asignado a una sala. Una ficha grande puede cubrir
    /// varias salas (divididas por ID); se devuelve la ficha que contiene
    /// alguna casilla de la sala aunque su `room` principal sea otra.
    pub fn room_tile_for(&self, room: u32) -> Option<&RoomTile> {
        self.room_tiles.iter().find(|rt| {
            rt.room == room
                || (rt.w > 0
                    && rt.h > 0
                    && self.room_ids.iter().enumerate().any(|(y, row)| {
                        (y as i32) >= rt.y
                            && (y as i32) < rt.y + rt.h as i32
                            && row.iter().enumerate().any(|(x, &r)| {
                                r == room && (x as i32) >= rt.x && (x as i32) < rt.x + rt.w as i32
                            })
                    }))
        })
    }

    /// Tile de habitación cuyo rectángulo cubre la casilla (si hay).
    pub fn room_tile_at_cell(&self, x: i32, y: i32) -> Option<&RoomTile> {
        self.room_tiles.iter().find(|rt| rt.contains(x, y))
    }

    /// Casilla vecina en la dirección del borde (0 = Este, 1 = Sur).
    pub fn edge_neighbor(x: i32, y: i32, dir: u8) -> (i32, i32) {
        if dir == 0 { (x + 1, y) } else { (x, y + 1) }
    }

    /// Cerradura de la puerta de borde entre dos casillas ortogonales.
    pub fn lock_between(&self, ax: i32, ay: i32, bx: i32, by: i32) -> Option<&MapLock> {
        let (ex, ey, dir) = if bx == ax + 1 && by == ay {
            (ax, ay, 0u8)
        } else if bx == ax - 1 && by == ay {
            (bx, by, 0u8)
        } else if by == ay + 1 && bx == ax {
            (ax, ay, 1u8)
        } else if by == ay - 1 && bx == ax {
            (bx, by, 1u8)
        } else {
            return None;
        };
        self.locks
            .iter()
            .find(|l| l.x == ex && l.y == ey && l.dir == dir)
    }

    /// Borde canónico `(x, y, dir)` entre dos casillas ortogonales.
    pub fn edge_between(ax: i32, ay: i32, bx: i32, by: i32) -> Option<(i32, i32, u8)> {
        if bx == ax + 1 && by == ay {
            Some((ax, ay, 0u8))
        } else if bx == ax - 1 && by == ay {
            Some((bx, by, 0u8))
        } else if by == ay + 1 && bx == ax {
            Some((ax, ay, 1u8))
        } else if by == ay - 1 && bx == ax {
            Some((bx, by, 1u8))
        } else {
            None
        }
    }

    /// Índice de la puerta de borde entre dos casillas ortogonales.
    pub fn door_between(&self, ax: i32, ay: i32, bx: i32, by: i32) -> Option<usize> {
        let (ex, ey, dir) = Self::edge_between(ax, ay, bx, by)?;
        self.doors
            .iter()
            .position(|d| d.x == ex && d.y == ey && d.dir == dir)
    }

    /// ¿Hay un paso abierto por efecto en el borde entre dos casillas?
    pub fn passage_open_between(&self, ax: i32, ay: i32, bx: i32, by: i32) -> bool {
        Self::edge_between(ax, ay, bx, by).is_some_and(|edge| self.open_passages.contains(&edge))
    }

    /// Abre un paso sin puerta en `(x, y, dir)`. Devuelve `true` si es nuevo.
    pub fn open_passage(&mut self, x: i32, y: i32, dir: u8) -> bool {
        if dir > 1 {
            return false;
        }
        let (nx, ny) = Self::edge_neighbor(x, y, dir);
        if !self.in_bounds(x, y) || !self.in_bounds(nx, ny) {
            return false;
        }
        let edge = (x, y, dir);
        if self.open_passages.contains(&edge) {
            return false;
        }
        self.open_passages.push(edge);
        true
    }

    /// Muro entre dos casillas según el tablero: roca, casilla sólida o
    /// cambio de sala (las salas solo se comunican por puertas).
    pub fn edge_blocked(&self, ax: i32, ay: i32, bx: i32, by: i32) -> bool {
        if !self.in_bounds(bx, by) {
            return true;
        }
        if !self.edge_walls {
            // Mapas antiguos: los muros son casillas, no bordes.
            return false;
        }
        match (self.tile_at(ax, ay), self.tile_at(bx, by)) {
            (_, Some(Tile::Wall)) | (_, Some(Tile::Blocked)) | (_, None) | (None, _) => {
                return true;
            }
            _ => {}
        }
        let door_cell = |px: i32, py: i32| {
            matches!(
                self.tile_at(px, py),
                Some(Tile::Door { .. }) | Some(Tile::SecretDoor { .. })
            )
        };
        if door_cell(ax, ay) || door_cell(bx, by) {
            return false;
        }
        if self.passage_open_between(ax, ay, bx, by) {
            return false;
        }
        if let Some(i) = self.door_between(ax, ay, bx, by) {
            // Una puerta cerrada bloquea paso y vista hasta abrirla.
            return !self.doors[i].open;
        }
        let ra = self.room_id_at(ax, ay);
        let rb = self.room_id_at(bx, by);
        if ra == rb {
            return false;
        }
        (ra != 0) || (rb != 0)
    }

    /// Como `is_walkable`, pero considera las puertas cerradas (y las secretas
    /// ya descubiertas) como transitorias (se abren al andar). Útil para
    /// previsualizar movimiento. Una secreta oculta no cuenta: es un muro.
    pub fn is_walkable_or_door(&self, x: i32, y: i32) -> bool {
        matches!(
            self.tile_at(x, y),
            Some(Tile::Floor)
                | Some(Tile::Trap { .. })
                | Some(Tile::Pit { .. })
                | Some(Tile::Stairs)
                | Some(Tile::Door { .. })
                | Some(Tile::SecretDoor {
                    discovered: true,
                    ..
                })
        )
    }

    pub fn is_walkable(&self, x: i32, y: i32) -> bool {
        match self.tile_at(x, y) {
            Some(Tile::Floor)
            | Some(Tile::Trap { .. })
            | Some(Tile::Pit { .. })
            | Some(Tile::Stairs) => true,
            Some(Tile::Door { open }) => *open,
            Some(Tile::SecretDoor { discovered, open }) => *discovered && *open,
            Some(Tile::Wall) | Some(Tile::Blocked) | None => false,
        }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some()
    }

    pub fn mark_visible(&mut self, x: i32, y: i32) {
        if let Some(idx) = self.index(x, y) {
            let width = self.width;
            self.visible[idx / width][idx % width] = true;
        }
    }

    pub fn is_visible(&self, x: i32, y: i32) -> bool {
        self.index(x, y)
            .map(|idx| self.visible[idx / self.width][idx % self.width])
            .unwrap_or(false)
    }

    pub fn is_stairs(&self, x: i32, y: i32) -> bool {
        matches!(self.tile_at(x, y), Some(Tile::Stairs))
    }

    /// Casillas conectadas ortogonalmente de la misma sala que contienen
    /// `seed`. Una ficha grande puede tener varias regiones separadas que
    /// compartan número de sala; la visión y activación se hacen por región
    /// para no descubrir una zona al entrar en otra.
    pub fn room_component_cells(
        &self,
        room: u32,
        seed: crate::entity::Position,
    ) -> Vec<(i32, i32)> {
        if room == 0 || self.room_id_at(seed.x, seed.y) != room {
            return Vec::new();
        }
        let mut seen = vec![vec![false; self.width]; self.height];
        let mut stack = vec![(seed.x, seed.y)];
        let mut cells = Vec::new();
        if !self.in_bounds(seed.x, seed.y) {
            return cells;
        }
        seen[seed.y as usize][seed.x as usize] = true;
        while let Some((x, y)) = stack.pop() {
            cells.push((x, y));
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !self.in_bounds(nx, ny) {
                    continue;
                }
                let (ux, uy) = (nx as usize, ny as usize);
                if seen[uy][ux] || self.room_ids[uy][ux] != room {
                    continue;
                }
                if matches!(
                    self.tile_at(nx, ny),
                    Some(Tile::Wall) | Some(Tile::Blocked) | None
                ) {
                    continue;
                }
                seen[uy][ux] = true;
                stack.push((nx, ny));
            }
        }
        cells
    }

    /// Número de la casilla de teletransporte (si la hay).
    pub fn teleport_number_at(&self, x: i32, y: i32) -> Option<u8> {
        self.teleport_cells
            .iter()
            .find(|c| c.x == x && c.y == y)
            .map(|c| c.number)
    }

    /// Casilla a la que lleva un resultado de 2d6.
    pub fn teleport_destination(&self, number: u8) -> Option<crate::entity::Position> {
        self.teleport_cells
            .iter()
            .find(|c| c.number == number)
            .map(|c| crate::entity::Position::new(c.x, c.y))
    }

    /// ¿El mapa usa las puertas mágicas de teletransporte?
    pub fn has_teleport(&self) -> bool {
        !self.teleport_cells.is_empty()
    }

    /// Destino B de un portal A → B, si esta casilla es un origen A.
    pub fn portal_destination(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        self.portals
            .iter()
            .find(|p| p.ax == x && p.ay == y)
            .map(|p| (p.bx, p.by))
    }

    /// Lado A o B que dibuja un portal en la casilla indicada.
    pub fn portal_side_at(&self, x: i32, y: i32) -> Option<PortalSide> {
        if self.portals.iter().any(|p| p.ax == x && p.ay == y) {
            Some(PortalSide::A)
        } else if self.portals.iter().any(|p| p.bx == x && p.by == y) {
            Some(PortalSide::B)
        } else {
            None
        }
    }

    /// ¿El mapa tiene portales A/B?
    pub fn has_portals(&self) -> bool {
        !self.portals.is_empty()
    }

    pub fn reveal_room(&mut self, room_id: u32) {
        if room_id == 0 || room_id as usize >= self.active_rooms.len() {
            return;
        }
        self.active_rooms[room_id as usize] = true;
        for y in 0..self.height {
            for x in 0..self.width {
                if self.room_ids[y][x] == room_id {
                    self.visible[y][x] = true;
                }
            }
        }
    }

    /// Casilla enlazada por una trampilla, si la hay.
    pub fn trapdoor_at(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        for t in &self.trapdoors {
            if t.ax == x && t.ay == y {
                return Some((t.bx, t.by));
            }
            if t.bx == x && t.by == y {
                return Some((t.ax, t.ay));
            }
        }
        None
    }

    /// Etiqueta de plano en una casilla, si la hay.
    pub fn label_at(&self, x: i32, y: i32) -> Option<&str> {
        self.labels
            .iter()
            .find(|l| l.x == x && l.y == y)
            .map(|l| l.text.as_str())
    }

    /// Casilla enlazada por un túnel de hielo.
    pub fn tunnel_at(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        for t in &self.tunnels {
            if t.ax == x && t.ay == y {
                return Some((t.bx, t.by));
            }
            if t.bx == x && t.by == y {
                return Some((t.ax, t.ay));
            }
        }
        None
    }

    pub fn stairs(&self) -> Vec<(i32, i32)> {
        let mut result = Vec::new();
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                if matches!(self.tile_at(x, y), Some(Tile::Stairs)) {
                    result.push((x, y));
                }
            }
        }
        result
    }

    pub fn visible_monsters_for_room(&self, room: u32) -> bool {
        self.room_ids.iter().enumerate().any(|(y, row)| {
            row.iter()
                .enumerate()
                .any(|(x, r)| *r == room && self.visible[y][x])
        })
    }
}

type ParsedTiles = (Vec<Tile>, Vec<Vec<u32>>, usize, usize);

/// Expande las áreas de niebla/oscuridad a celdas: una sala (room > 0) ocupa
/// todas las casillas de ese ID; un pasillo (room 0) ocupa su componente
/// conexa de pasillo.
fn expand_darkness_areas(
    areas: &[(i32, i32)],
    tiles: &[Tile],
    room_ids: &[Vec<u32>],
    width: usize,
    height: usize,
) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let mut seen = vec![vec![false; width]; height];
    for &(ax, ay) in areas {
        if ax < 0 || ay < 0 || ax as usize >= width || ay as usize >= height {
            continue;
        }
        let room = room_ids[ay as usize][ax as usize];
        if room > 0 {
            for (y, row) in room_ids.iter().enumerate() {
                for (x, &cell_room) in row.iter().enumerate() {
                    if cell_room == room {
                        out.push((x as i32, y as i32));
                    }
                }
            }
            continue;
        }
        if seen[ay as usize][ax as usize] {
            continue;
        }
        let corridor = |x: i32, y: i32| -> bool {
            if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                return false;
            }
            if room_ids[y as usize][x as usize] != 0 {
                return false;
            }
            matches!(
                tiles[y as usize * width + x as usize],
                Tile::Floor
                    | Tile::Trap { .. }
                    | Tile::Pit { .. }
                    | Tile::Stairs
                    | Tile::Door { .. }
                    | Tile::SecretDoor { .. }
            )
        };
        let mut stack = vec![(ax, ay)];
        seen[ay as usize][ax as usize] = true;
        while let Some((x, y)) = stack.pop() {
            out.push((x, y));
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = x + dx;
                let ny = y + dy;
                if corridor(nx, ny) && !seen[ny as usize][nx as usize] {
                    seen[ny as usize][nx as usize] = true;
                    stack.push((nx, ny));
                }
            }
        }
    }
    out
}

fn parse_tiles(lines: &[String]) -> Result<ParsedTiles, String> {
    let width = lines[0].chars().count();
    let height = lines.len();
    let mut tiles = Vec::with_capacity(width * height);
    let mut room_ids = vec![vec![0u32; width]; height];

    for (y, line) in lines.iter().enumerate() {
        let line_width = line.chars().count();
        if line_width != width {
            return Err(format!(
                "Línea {} con ancho incorrecto ({} != {})",
                y, line_width, width
            ));
        }
        for (x, c) in line.chars().enumerate() {
            let (tile, room) = match c {
                '#' => (Tile::Wall, 0),
                '.' | ' ' => (Tile::Floor, 0),
                'X' => (Tile::Blocked, 0),
                '<' => (Tile::Stairs, 0),
                // Puertas de casilla de los mapas antiguos. Se usan '+' y '-'
                // para dejar 'D' libre como sala 13.
                '+' => (Tile::Door { open: false }, 0),
                '-' => (Tile::Door { open: true }, 0),
                'S' => (
                    Tile::SecretDoor {
                        discovered: false,
                        open: false,
                    },
                    0,
                ),
                's' => (
                    Tile::SecretDoor {
                        discovered: true,
                        open: true,
                    },
                    0,
                ),
                'v' => (
                    Tile::Trap {
                        kind: TrapType::Vine,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                't' => (
                    Tile::Trap {
                        kind: TrapType::Stalactite,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                'w' => (
                    Tile::Trap {
                        kind: TrapType::WanderingMonster,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                'q' => (
                    Tile::Trap {
                        kind: TrapType::Quicksand,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                'l' => (
                    Tile::Trap {
                        kind: TrapType::Slide,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '^' => (
                    Tile::Trap {
                        kind: TrapType::Spear,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '@' => (
                    Tile::Trap {
                        kind: TrapType::FallingBlock,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '!' => (
                    Tile::Trap {
                        kind: TrapType::SwingingAxe,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '=' => (
                    Tile::Trap {
                        kind: TrapType::PendulumTrigger,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '&' => (
                    Tile::Trap {
                        kind: TrapType::PendulumArea,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '~' => (
                    Tile::Trap {
                        kind: TrapType::Acid,
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '%' => (
                    Tile::Trap {
                        kind: TrapType::MovingBlock,
                        discovered: true,
                        active: true,
                        identified: true,
                    },
                    0,
                ),
                'P' => (
                    Tile::Pit {
                        discovered: false,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                '0' => (
                    Tile::Pit {
                        discovered: true,
                        active: true,
                        identified: false,
                    },
                    0,
                ),
                'o' => (
                    Tile::Pit {
                        discovered: true,
                        active: true,
                        identified: true,
                    },
                    0,
                ),
                d if d.is_ascii_digit() => {
                    let room = (d as u32) - ('0' as u32);
                    (Tile::Floor, room)
                }
                l if l.is_ascii_uppercase() => {
                    let room = 10 + (l as u32) - ('A' as u32);
                    (Tile::Floor, room)
                }
                other => {
                    return Err(format!("Símbolo inválido '{}' en ({},{})", other, x, y));
                }
            };
            tiles.push(tile);
            room_ids[y][x] = room;
        }
    }

    Ok((tiles, room_ids, width, height))
}

#[allow(clippy::large_enum_variant)]
enum EntityKind {
    Hero {
        x: i32,
        y: i32,
        room: u32,
        race: String,
        class: String,
        weapon: Option<crate::entity::Weapon>,
        spells: Option<Vec<spell::Spell>>,
    },
    Enemy {
        x: i32,
        y: i32,
        room: u32,
        race: String,
        class: String,
        weapon: Option<crate::entity::Weapon>,
        spells: Option<Vec<spell::Spell>>,
        /// Sobrescribe los dados de ataque (jefes con stats especiales).
        attack: Option<u8>,
        defense_override: Option<u8>,
        body_override: Option<u8>,
        mind_override: Option<u8>,
        movement_override: Option<u32>,
        name_override: Option<String>,
        /// Hechizos de Terror concretos (jefes).
        terror: Option<Vec<crate::game::TerrorSpell>>,
        /// Inmunidad solo a hechizos de fuego (Balur).
        fire_immune: Option<bool>,
        /// Destino de Huida Fugaz (jefe que se teletransporta).
        escape_to: Option<crate::entity::Position>,
        /// Gárgola-estatua inerte (misión 11).
        dormant: Option<bool>,
        /// Arma que suelta al morir (botín directo al que la mate).
        loot_weapon: Option<crate::entity::Weapon>,
        /// Artefactos que suelta al morir (`artefacto=capa_mago;...`).
        loot_artifacts: Vec<String>,
        /// Solo el Filo del Espíritu le daña.
        only_spirit_blade: Option<bool>,
        /// Permite también Fuego de la Ira / Bola de Fuego (trowl M10).
        vulnerable_fire: Option<bool>,
        /// Permite también la Daga Mágica Arrojadiza (trowl M10).
        vulnerable_dagger: Option<bool>,
        /// Línea `Ally`: aliado combatiente/rescatable.
        is_ally: bool,
        /// Línea `Npc`: PNJ no combatiente.
        is_npc: bool,
        agile: Option<bool>,
        strategist: Option<bool>,
        poisonous: Option<bool>,
        spawner: Option<bool>,
        roots: Option<bool>,
        large: Option<bool>,
        alas: Option<bool>,
        counter: Option<bool>,
        flight: Option<bool>,
        summon_goblins: Option<bool>,
        sleep_immune: Option<bool>,
        sweep: Option<bool>,
        silencing_snare: Option<bool>,
        forge_breath: Option<bool>,
        ranged: Option<bool>,
        range: Option<u32>,
        diagonal: Option<bool>,
        wake_on_hit: Option<bool>,
        mind_attack: Option<bool>,
        terror_charges: Option<u8>,
        rescue_flag: Option<String>,
        avoid_key: Option<String>,
        shapeshifter: Option<bool>,
        break_magic: Option<bool>,
        resist_damage: Option<bool>,
        divert_attack: Option<bool>,
        boss_phases: Vec<crate::entity::BossPhase>,
    },
    Furniture {
        x: i32,
        y: i32,
        room: u32,
        name: String,
        symbol: char,
        width: u32,
        height: u32,
        blocks_movement: bool,
        blocks_vision: bool,
        trap: Option<FurnitureTrap>,
        rotation: Option<u8>,
    },
}

fn parse_entity_line(
    line: &str,
    tiles: &[Tile],
    room_ids: &[Vec<u32>],
    width: usize,
    height: usize,
) -> Result<EntityKind, String> {
    let parts: Vec<&str> = line.split(',').map(str::trim).collect();
    if parts.is_empty() {
        return Err("Línea vacía".into());
    }

    match parts[0] {
        "Hero" | "Enemy" | "Ally" | "Aliado" | "Npc" | "NPC" | "PNJ" | "npc" | "pnj" => {
            if parts.len() < 6 {
                return Err(format!(
                    "Línea '{}' inválida: Hero/Enemy/Ally/Npc requiere tipo,x,y,sala,raza,clase[,arma[,hechizos]]",
                    line
                ));
            }
            let x: i32 = parts[1]
                .parse()
                .map_err(|_| format!("Coordenada x inválida: '{}'", parts[1]))?;
            let y: i32 = parts[2]
                .parse()
                .map_err(|_| format!("Coordenada y inválida: '{}'", parts[2]))?;
            let room: u32 = parts[3]
                .parse()
                .map_err(|_| format!("Sala inválida: '{}'", parts[3]))?;
            let race = parts[4].to_string();
            let class = parts[5].to_string();
            // Campos posicionales: arma, hechizos, ataque. Y overrides
            // `clave=valor` para jefes: ataque, defensa, cuerpo, mente, mov,
            // nombre. Ej.: `Enemy, 7, 15, 4, Orc, Warrior, -, -, ataque=4,
            // defensa=5, cuerpo=2, mente=3, mov=10, nombre=Ulag`.
            let mut positional: Vec<&str> = Vec::new();
            let mut ov_attack = None;
            let mut ov_defense = None;
            let mut ov_body = None;
            let mut ov_mind = None;
            let mut ov_move = None;
            let mut ov_name = None;
            let mut ov_terror = None;
            let mut ov_fire_immune = None;
            let mut ov_escape_to = None;
            let mut ov_dormant = None;
            let mut ov_loot_weapon = None;
            let mut ov_loot_artifacts: Vec<String> = Vec::new();
            let mut ov_only_spirit_blade = None;
            let mut ov_vulnerable_fire = None;
            let mut ov_vulnerable_dagger = None;
            let mut ov_agile = None;
            let mut ov_strategist = None;
            let mut ov_poisonous = None;
            let mut ov_spawner = None;
            let mut ov_roots = None;
            let mut ov_large = None;
            let mut ov_alas = None;
            let mut ov_counter = None;
            let mut ov_flight = None;
            let mut ov_summon_goblins = None;
            let mut ov_sleep_immune = None;
            let mut ov_sweep = None;
            let mut ov_silencing_snare = None;
            let mut ov_forge_breath = None;
            let mut ov_ranged = None;
            let mut ov_range = None;
            let mut ov_diagonal = None;
            let mut ov_wake_on_hit = None;
            let mut ov_mind_attack = None;
            let mut ov_terror_charges = None;
            let mut ov_rescue_flag = None;
            let mut ov_avoid_key = None;
            let mut ov_shapeshifter = None;
            let mut ov_break_magic = None;
            let mut ov_resist_damage = None;
            let mut ov_divert_attack = None;
            let mut ov_boss_phases: Vec<crate::entity::BossPhase> = Vec::new();
            for part in parts.iter().skip(6) {
                let part = part.trim();
                if let Some((key, value)) = part.split_once('=') {
                    let key = key.trim().to_ascii_lowercase();
                    let value = value.trim();
                    match key.as_str() {
                        "ataque" | "atk" => {
                            ov_attack = Some(
                                value
                                    .parse::<u8>()
                                    .map_err(|_| format!("Ataque inválido: '{value}'"))?,
                            )
                        }
                        "defensa" | "def" => {
                            ov_defense = Some(
                                value
                                    .parse::<u8>()
                                    .map_err(|_| format!("Defensa inválida: '{value}'"))?,
                            )
                        }
                        "cuerpo" | "pc" => {
                            ov_body = Some(
                                value
                                    .parse::<u8>()
                                    .map_err(|_| format!("Cuerpo inválido: '{value}'"))?,
                            )
                        }
                        "mente" | "pm" => {
                            ov_mind = Some(
                                value
                                    .parse::<u8>()
                                    .map_err(|_| format!("Mente inválida: '{value}'"))?,
                            )
                        }
                        "mov" | "movimiento" => {
                            ov_move = Some(
                                value
                                    .parse::<u32>()
                                    .map_err(|_| format!("Movimiento inválido: '{value}'"))?,
                            )
                        }
                        "nombre" | "name" => ov_name = Some(value.to_string()),
                        "terror" | "hechizos_terror" => {
                            ov_terror = Some(parse_terror_spells(value)?)
                        }
                        "inmune_fuego" | "fuego_inmune" => {
                            ov_fire_immune = Some(parse_bool(value)?)
                        }
                        "huida" | "escape" => ov_escape_to = Some(parse_position(value)?),
                        "inerte" | "dormido" | "dormant" => ov_dormant = Some(parse_bool(value)?),
                        "botin" | "loot" | "arma_botin" => {
                            let weapon = crate::entity::shared::weapon::by_name(value)
                                .ok_or_else(|| format!("Arma de botín desconocida: '{value}'"))?;
                            ov_loot_weapon = Some(weapon);
                        }
                        "artefacto" | "artefactos" | "artifact" | "artefacto_botin" => {
                            for raw in value.split(';') {
                                let id = raw.trim().to_ascii_lowercase();
                                if id.is_empty() {
                                    continue;
                                }
                                if !is_known_artifact(&id) {
                                    return Err(format!("Artefacto de botín desconocido: '{raw}'"));
                                }
                                ov_loot_artifacts.push(id);
                            }
                        }
                        "solo_filo" | "solo_espiritu" | "solo_espíritu" => {
                            ov_only_spirit_blade = Some(parse_bool(value)?);
                        }
                        "permite_fuego" | "vulnerable_fuego" => {
                            ov_vulnerable_fire = Some(parse_bool(value)?);
                        }
                        "permite_daga" | "vulnerable_daga" => {
                            ov_vulnerable_dagger = Some(parse_bool(value)?);
                        }
                        "agil" | "ágil" | "agile" => ov_agile = Some(parse_bool(value)?),
                        "estratega" | "cunning" | "astuto" => {
                            ov_strategist = Some(parse_bool(value)?)
                        }
                        "venenoso" | "poisonous" => ov_poisonous = Some(parse_bool(value)?),
                        "engendrar" | "spawner" => ov_spawner = Some(parse_bool(value)?),
                        "raices" | "raíces" | "roots" => ov_roots = Some(parse_bool(value)?),
                        "grande" | "large" => ov_large = Some(parse_bool(value)?),
                        "alas" | "alas_demonio" => ov_alas = Some(parse_bool(value)?),
                        "contrahechizo" | "counter_spell" => ov_counter = Some(parse_bool(value)?),
                        "vuelo" | "vuelo_draconico" | "vuelo_dracónico" | "flight" => {
                            ov_flight = Some(parse_bool(value)?)
                        }
                        "invoca_goblins" | "goblins" | "summon_goblins" => {
                            ov_summon_goblins = Some(parse_bool(value)?)
                        }
                        "inmune_sueno" | "inmune_sueño" | "sleep_immune" => {
                            ov_sleep_immune = Some(parse_bool(value)?)
                        }
                        "barrido" | "sweep" => ov_sweep = Some(parse_bool(value)?),
                        "trampa_silencio" | "silencing_snare" => {
                            ov_silencing_snare = Some(parse_bool(value)?)
                        }
                        "aliento" | "forge_breath" | "aliento_creacion" => {
                            ov_forge_breath = Some(parse_bool(value)?)
                        }
                        "distancia" | "ranged" => ov_ranged = Some(parse_bool(value)?),
                        "rango" | "range" | "alcance" => {
                            ov_range = Some(
                                value
                                    .parse::<u32>()
                                    .map_err(|_| format!("Rango inválido: '{value}'"))?,
                            )
                        }
                        "despierta_al_atacar" | "wake_on_hit" | "guardia" => {
                            ov_wake_on_hit = Some(parse_bool(value)?)
                        }
                        "ataque_mental" | "mind_attack" => {
                            ov_mind_attack = Some(parse_bool(value)?)
                        }
                        "evita_llave" | "avoid_key" => {
                            ov_avoid_key = Some(value.to_string());
                        }
                        "cambiaformas" | "shapeshifter" => {
                            ov_shapeshifter = Some(parse_bool(value)?)
                        }
                        "romper" | "break_magic" => ov_break_magic = Some(parse_bool(value)?),
                        "resistir" | "resist_damage" => ov_resist_damage = Some(parse_bool(value)?),
                        "desviar" | "divert_attack" => ov_divert_attack = Some(parse_bool(value)?),
                        "fases" | "phases" => {
                            ov_boss_phases = parse_boss_phases(value)?;
                        }
                        "rescatar" | "rescate" | "rescue" => {
                            if value.is_empty() {
                                return Err("Bandera de rescate vacía".into());
                            }
                            ov_rescue_flag = Some(value.to_string());
                        }
                        "cargas_terror" | "terror_charges" => {
                            ov_terror_charges =
                                Some(value.parse::<u8>().map_err(|_| {
                                    format!("Cargas de Terror inválidas: '{value}'")
                                })?)
                        }
                        "diagonal" | "diag" | "ataca_diagonal" => {
                            ov_diagonal = Some(parse_bool(value)?)
                        }
                        other => return Err(format!("Override desconocido: '{other}'")),
                    }
                } else {
                    positional.push(part);
                }
            }
            let weapon = positional
                .first()
                .and_then(|name| crate::entity::hero::weapon_from_name(Some(name)));
            let spells = positional
                .get(1)
                .filter(|s| !is_default_marker(s))
                .map(|s| parse_spells(s))
                .transpose()?;
            let attack = positional
                .get(2)
                .filter(|s| !is_default_marker(s))
                .map(|s| {
                    s.parse::<u8>()
                        .map_err(|_| format!("Ataque inválido: '{}'", s))
                })
                .transpose()?
                .or(ov_attack);

            validate_entity_placement(x, y, room, tiles, room_ids, width, height, parts[0])?;

            let kind_lower = parts[0].to_ascii_lowercase();
            let is_ally = matches!(kind_lower.as_str(), "ally" | "aliado");
            let is_npc = matches!(kind_lower.as_str(), "npc" | "pnj");
            if kind_lower == "hero" {
                Ok(EntityKind::Hero {
                    x,
                    y,
                    room,
                    race,
                    class,
                    weapon,
                    spells,
                })
            } else {
                Ok(EntityKind::Enemy {
                    x,
                    y,
                    room,
                    race,
                    class,
                    weapon,
                    spells,
                    attack,
                    defense_override: ov_defense,
                    body_override: ov_body,
                    mind_override: ov_mind,
                    movement_override: ov_move,
                    name_override: ov_name,
                    terror: ov_terror,
                    fire_immune: ov_fire_immune,
                    escape_to: ov_escape_to,
                    dormant: ov_dormant,
                    loot_weapon: ov_loot_weapon,
                    loot_artifacts: ov_loot_artifacts,
                    only_spirit_blade: ov_only_spirit_blade,
                    vulnerable_fire: ov_vulnerable_fire,
                    vulnerable_dagger: ov_vulnerable_dagger,
                    is_ally,
                    is_npc,
                    agile: ov_agile,
                    strategist: ov_strategist,
                    poisonous: ov_poisonous,
                    spawner: ov_spawner,
                    roots: ov_roots,
                    large: ov_large,
                    alas: ov_alas,
                    counter: ov_counter,
                    flight: ov_flight,
                    summon_goblins: ov_summon_goblins,
                    sleep_immune: ov_sleep_immune,
                    sweep: ov_sweep,
                    silencing_snare: ov_silencing_snare,
                    forge_breath: ov_forge_breath,
                    ranged: ov_ranged,
                    range: ov_range,
                    diagonal: ov_diagonal,
                    wake_on_hit: ov_wake_on_hit,
                    mind_attack: ov_mind_attack,
                    terror_charges: ov_terror_charges,
                    rescue_flag: ov_rescue_flag,
                    avoid_key: ov_avoid_key,
                    shapeshifter: ov_shapeshifter,
                    break_magic: ov_break_magic,
                    resist_damage: ov_resist_damage,
                    divert_attack: ov_divert_attack,
                    boss_phases: ov_boss_phases,
                })
            }
        }
        "Furniture" => {
            if parts.len() < 8 {
                return Err(format!(
                    "Línea '{}' inválida: Furniture requiere tipo,x,y,sala,nombre,símbolo,w,h[,bloquea_vision]",
                    line
                ));
            }
            let x: i32 = parts[1]
                .parse()
                .map_err(|_| format!("Coordenada x inválida: '{}'", parts[1]))?;
            let y: i32 = parts[2]
                .parse()
                .map_err(|_| format!("Coordenada y inválida: '{}'", parts[2]))?;
            let room: u32 = parts[3]
                .parse()
                .map_err(|_| format!("Sala inválida: '{}'", parts[3]))?;
            let name = parts[4].to_string();
            let symbol = parts[5]
                .chars()
                .next()
                .ok_or_else(|| format!("Símbolo de mueble vacío: '{}'", parts[5]))?;
            let w: u32 = parts[6]
                .parse()
                .map_err(|_| format!("Ancho inválido: '{}'", parts[6]))?;
            let h: u32 = parts[7]
                .parse()
                .map_err(|_| format!("Alto inválido: '{}'", parts[7]))?;
            // Giro manual opcional: cualquier parte con forma `giro=N`.
            let mut rotation: Option<u8> = None;
            let mut parts: Vec<&str> = parts;
            parts.retain(|p| {
                let lower = p.to_ascii_lowercase();
                if let Some(v) = lower.strip_prefix("giro=") {
                    if let Ok(deg) = v.trim().parse::<u32>() {
                        rotation = Some(((deg / 90) % 4) as u8);
                    }
                    false
                } else {
                    true
                }
            });
            let (blocks_vision, trap) = match parts.get(8) {
                None => (false, None),
                Some(extra) if extra.eq_ignore_ascii_case("true") => (
                    true,
                    parts
                        .get(9)
                        .map(|s| parse_furniture_trap(s))
                        .transpose()?
                        .flatten(),
                ),
                Some(extra) if extra.eq_ignore_ascii_case("false") => (
                    false,
                    parts
                        .get(9)
                        .map(|s| parse_furniture_trap(s))
                        .transpose()?
                        .flatten(),
                ),
                Some(extra) => (
                    parts
                        .get(9)
                        .map(|s| s.eq_ignore_ascii_case("true"))
                        .unwrap_or(false),
                    parse_furniture_trap(extra)?,
                ),
            };

            validate_entity_placement(x, y, room, tiles, room_ids, width, height, "Furniture")?;
            // Los tamaños canónicos mandan sobre los escritos en el mapa
            // (aceptando su rotado, como en el plano del libro).
            let (w, h) = match furniture_size(&name) {
                Some((cw, ch)) if (w, h) == (ch, cw) => (w, h),
                Some((cw, ch)) => (cw, ch),
                None => (w, h),
            };

            Ok(EntityKind::Furniture {
                x,
                y,
                room,
                name,
                symbol,
                width: w,
                height: h,
                blocks_movement: true,
                blocks_vision,
                trap,
                rotation,
            })
        }
        other => Err(format!("Tipo de entidad desconocido: '{}'", other)),
    }
}

/// Línea de `[OBJECTS]`: `Furniture|Overlay, x, y, sala, nombre, ancho, alto[, opciones]`.
/// Las opciones son `clave=valor` (`bloquea`, `vision`, `giro`, `trampa`).
/// El símbolo no se escribe: se deriva del nombre para la TUI.
/// Objetos altos que tapian la visión aunque no se indique `vision=si`.
pub(crate) fn inferred_blocks_vision(name: &str) -> bool {
    let n = name.trim().to_lowercase();
    n.contains("librer")
        || n.contains("estanter")
        || n.contains("bibliotec")
        || n.contains("armario")
        || n.contains("aparador")
        || n.contains("columna")
        || n.contains("estatua")
        || n.contains("crisalida")
        || n.contains("crisálida")
        || n.contains("capullo")
        || n.contains("nucleo de cristal")
        || n.contains("núcleo de cristal")
        || n.contains("chimenea")
        || n.contains("forja")
        || n.contains("trono grande")
        || n.contains("prision")
        || n.contains("prisión")
        || n.contains("muro de")
        || n.contains("pino")
        || n.contains("arbol")
        || n.contains("árbol")
        || n.contains("tree")
}

fn parse_object_line(
    line: &str,
    tiles: &[Tile],
    room_ids: &[Vec<u32>],
    width: usize,
    height: usize,
) -> Result<Furniture, String> {
    let parts: Vec<&str> = line.split(',').map(str::trim).collect();
    if parts.len() < 7 {
        return Err(format!(
            "Línea '{}' inválida: OBJECTS requiere tipo,x,y,sala,nombre,ancho,alto",
            line
        ));
    }
    let kind = parts[0].to_lowercase();
    let overlay = matches!(
        kind.as_str(),
        "overlay" | "superposicion" | "superposición" | "objeto"
    );
    let is_furniture = kind == "furniture" || kind == "mueble";
    if !overlay && !is_furniture {
        return Err(format!(
            "Tipo de objeto desconocido '{}': usa Furniture u Overlay",
            parts[0]
        ));
    }
    let x: i32 = parts[1]
        .parse()
        .map_err(|_| format!("Coordenada x inválida: '{}'", parts[1]))?;
    let y: i32 = parts[2]
        .parse()
        .map_err(|_| format!("Coordenada y inválida: '{}'", parts[2]))?;
    let room: u32 = parts[3]
        .parse()
        .map_err(|_| format!("Sala inválida: '{}'", parts[3]))?;
    let name = parts[4].to_string();
    let w: u32 = parts[5]
        .parse()
        .map_err(|_| format!("Ancho inválido: '{}'", parts[5]))?;
    let h: u32 = parts[6]
        .parse()
        .map_err(|_| format!("Alto inválido: '{}'", parts[6]))?;
    let mut blocks_movement = !overlay;
    let mut blocks_vision = inferred_blocks_vision(&name);
    let mut rotation: Option<u8> = None;
    let mut trap: Option<FurnitureTrap> = None;
    let mut explicit_size: Option<(u32, u32)> = None;
    let mut spawnlings_on_destroy: u8 = 0;
    let mut gold_on_destroy: u32 = 0;
    let mut potion_on_destroy: Option<String> = None;
    let mut monster_on_destroy: Option<String> = None;
    let mut end_turn_on_destroy = false;
    for option in &parts[7..] {
        if option.is_empty() {
            continue;
        }
        let (key, value) = option
            .split_once('=')
            .map(|(k, v)| (k.trim().to_lowercase(), v.trim()))
            .or_else(|| {
                // Compatibilidad: un `true`/`false` suelto se interpreta como
                // bloquea visión, igual que en el formato antiguo.
                let lower = option.to_lowercase();
                (lower == "true" || lower == "false").then(|| ("vision".to_string(), *option))
            })
            .ok_or_else(|| format!("Opción de objeto inválida: '{}'", option))?;
        match key.as_str() {
            "bloquea" | "bloquea_movimiento" | "blocks" => {
                blocks_movement = matches!(
                    value.to_lowercase().as_str(),
                    "si" | "sí" | "true" | "1" | "yes"
                );
            }
            "vision" | "bloquea_vision" => {
                blocks_vision = matches!(
                    value.to_lowercase().as_str(),
                    "si" | "sí" | "true" | "1" | "yes"
                );
            }
            "giro" | "rotacion" | "rotación" => {
                if let Ok(deg) = value.parse::<u32>() {
                    rotation = Some(((deg / 90) % 4) as u8);
                }
            }
            "trampa" => {
                trap = parse_furniture_trap(value)?;
            }
            "engendros" | "spawnlings" => {
                spawnlings_on_destroy = value
                    .parse()
                    .map_err(|_| format!("Engendros inválidos: '{option}'"))?;
            }
            "oro" | "gold" => {
                gold_on_destroy = value
                    .parse()
                    .map_err(|_| format!("Oro inválido: '{option}'"))?;
            }
            "pocion" | "poción" | "potion" => {
                if crate::entity::shared::potion::by_name(value).is_none() {
                    return Err(format!("Poción desconocida: '{value}'"));
                }
                potion_on_destroy = Some(value.to_string());
            }
            "spawn" | "monstruo" => {
                monster_on_destroy = Some(value.to_string());
            }
            "fin_turno" | "end_turn" => {
                end_turn_on_destroy = matches!(
                    value.to_lowercase().as_str(),
                    "si" | "sí" | "true" | "1" | "yes"
                );
            }
            "tamano" | "tamaño" | "tam" | "size" | "dimensiones" => {
                let lower = value.to_lowercase();
                let (sw, sh) = lower
                    .split_once('x')
                    .or_else(|| lower.split_once('*'))
                    .ok_or_else(|| format!("Tamaño inválido '{option}' (usa ANCHOxALTO)"))?;
                let sw: u32 = sw
                    .trim()
                    .parse()
                    .map_err(|_| format!("Ancho inválido en '{option}'"))?;
                let sh: u32 = sh
                    .trim()
                    .parse()
                    .map_err(|_| format!("Alto inválido en '{option}'"))?;
                if sw == 0 || sh == 0 {
                    return Err(format!("Tamaño inválido '{option}'"));
                }
                explicit_size = Some((sw, sh));
            }
            _ => return Err(format!("Opción de objeto desconocida: '{}'", option)),
        }
    }
    validate_entity_placement(x, y, room, tiles, room_ids, width, height, "Furniture")?;
    let (w, h) = if let Some(size) = explicit_size {
        size
    } else {
        match furniture_size(&name) {
            Some((cw, ch)) if (w, h) == (ch, cw) => (w, h),
            Some((cw, ch)) => (cw, ch),
            None => (w, h),
        }
    };
    Ok(Furniture {
        symbol: name.chars().next().unwrap_or('?'),
        name,
        x,
        y,
        width: w,
        height: h,
        blocks_movement,
        blocks_vision,
        room_id: room,
        trap,
        rotation,
        spawnlings_on_destroy,
        gold_on_destroy,
        potion_on_destroy,
        monster_on_destroy,
        end_turn_on_destroy,
    })
}

fn is_default_marker(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "" | "-" | "none" | "default" | "ninguno"
    )
}

/// Trampa de cofre/mobiliario: `Nombre:daño`, p. ej. `Aguja envenenada:1`.
/// Los campos `-` o vacíos significan sin trampa.
fn parse_furniture_trap(value: &str) -> Result<Option<FurnitureTrap>, String> {
    if is_default_marker(value) {
        return Ok(None);
    }
    let (name, damage) = match value.rsplit_once(':') {
        Some((name, damage)) => (name.trim(), damage.trim()),
        None => {
            return Err(format!(
                "Trampa de mueble inválida: '{}' (formato Nombre:daño)",
                value
            ));
        }
    };
    if name.is_empty() {
        return Err(format!("Trampa de mueble sin nombre: '{}'", value));
    }
    let damage: u8 = damage
        .parse()
        .map_err(|_| format!("Daño de trampa inválido: '{}'", value))?;
    Ok(Some(FurnitureTrap {
        name: name.to_string(),
        damage,
        discovered: false,
        active: true,
    }))
}

fn parse_spells(value: &str) -> Result<Vec<spell::Spell>, String> {
    let mut result = Vec::new();
    for raw in value.split([';', '|']) {
        let name = raw.trim();
        if name.is_empty() {
            continue;
        }
        let spell =
            spell::by_name(name).ok_or_else(|| format!("Hechizo desconocido: '{}'", name))?;
        result.push(spell);
    }
    Ok(result)
}

/// Fases de jefe: `Nombre, mov/atk/def/cuerpo/mente; Nombre2, ...`.
fn parse_boss_phases(value: &str) -> Result<Vec<crate::entity::BossPhase>, String> {
    let mut phases = Vec::new();
    for raw in value.split(';') {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let (name, stats) = raw
            .split_once(',')
            .or_else(|| raw.split_once(':'))
            .ok_or_else(|| format!("Fase de jefe inválida: '{raw}'"))?;
        let nums: Vec<&str> = stats.split('/').map(str::trim).collect();
        if nums.len() != 5 {
            return Err(format!(
                "La fase '{raw}' debe ser nombre, mov/atk/def/cuerpo/mente"
            ));
        }
        let parse = |s: &str| {
            s.parse::<u32>()
                .map_err(|_| format!("Estadística inválida en fase '{raw}': '{s}'"))
        };
        let movement = parse(nums[0])?;
        let attack = parse(nums[1])? as u8;
        let defense = parse(nums[2])? as u8;
        let body = parse(nums[3])? as u8;
        let mind = parse(nums[4])? as u8;
        phases.push(crate::entity::BossPhase {
            name: name.trim().to_string(),
            movement,
            attack,
            defense,
            body,
            mind,
        });
    }
    if phases.is_empty() {
        return Err("Fases de jefe vacías".into());
    }
    Ok(phases)
}

fn parse_terror_spells(value: &str) -> Result<Vec<crate::game::TerrorSpell>, String> {
    let mut result = Vec::new();
    for raw in value.split([';', '|']) {
        let mut name = raw.trim();
        if name.is_empty() {
            continue;
        }
        let mut at_will = false;
        for marker in ["(voluntad)", "(a voluntad)", "[voluntad]"] {
            if let Some(stripped) = name
                .to_ascii_lowercase()
                .strip_suffix(marker)
                .map(str::to_string)
            {
                name = &raw.trim()[..stripped.len()];
                at_will = true;
                break;
            }
        }
        while let Some(stripped) = name.strip_suffix(['*', '!']) {
            at_will = true;
            name = stripped.trim_end();
        }
        let mut spell = crate::game::terror::by_name(name)
            .ok_or_else(|| format!("Hechizo de Terror desconocido: '{}'", name))?;
        if at_will {
            spell.at_will = true;
        }
        result.push(spell);
    }
    Ok(result)
}

fn parse_bool(value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "si" | "sí" | "yes" => Ok(true),
        "0" | "false" | "no" => Ok(false),
        other => Err(format!("Valor booleano inválido: '{other}'")),
    }
}

/// Ids canónicos de todos los artefactos reconocidos por el formato.
pub(crate) const KNOWN_ARTIFACTS: &[&str] = &[
    "retorno",
    "estrella",
    "hechizos",
    "anillo_fortaleza",
    "craneo_zafiros",
    "brazalete_raptor",
    "anillo_fuego",
    "capa_elfica_paso",
    "cenizas_fenix",
    "garra_cuervo",
    "manto_sombras",
    "botas_conejos",
    "brazalete_curacion",
    "aguja_veneno",
    "pluma_veneno",
    "polvo_desaparicion",
    "amuleto_norte",
    "brazaletes_elficos",
    "talisman_sabiduria",
    "botas_elficas",
    "capa_mago",
    "anillo_calidez",
    "brazalete_hielo",
    "tomo_hechicero",
    "varita_magica",
    "vara_telekinesis",
    "dedo_con_anillo",
    "familiar_mago",
    "esfera_celestial",
    "pergamino_hechizado",
    "varita_hueso",
    "baculo_ancestral",
    "raquetas_nieve",
    "vial_unguento",
    "aceite_inmunidad",
    "cuerno_guerra",
    "relicario_sigmar",
    "mascara_sagrada",
];

pub(crate) fn is_known_artifact(id: &str) -> bool {
    let lower = id.trim().to_ascii_lowercase();
    KNOWN_ARTIFACTS.contains(&lower.as_str())
}

fn parse_effect_trigger(value: &str) -> Result<EffectTrigger, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "inicio" | "start" | "comienzo" => Ok(EffectTrigger::Start),
        "entrar_sala" | "entrar" | "enter_room" => Ok(EffectTrigger::EnterRoom),
        "buscar_tesoro" | "registrar" | "search_treasure" => Ok(EffectTrigger::SearchTreasure),
        "matar" | "muerte" | "kill" => Ok(EffectTrigger::Kill),
        "buscar_trampas" | "search_traps" => Ok(EffectTrigger::SearchTraps),
        "fin_turno" | "end_turn" => Ok(EffectTrigger::EndTurn),
        "turno_zargon" | "zargon_turn" | "enemy_turn" => Ok(EffectTrigger::ZargonTurn),
        "pisar_casilla" | "pisar" | "step_cell" | "enter_cell" | "step" => {
            Ok(EffectTrigger::StepCell)
        }
        "cerca_casilla" | "cerca" | "proximidad" | "near_cell" | "near" | "radio" => {
            Ok(EffectTrigger::NearCell)
        }
        "usar_casilla" | "usar" | "interactuar" | "use_cell" | "interact" | "use" => {
            Ok(EffectTrigger::UseCell)
        }
        other => Err(format!(
            "Disparador de efecto desconocido: '{other}' (inicio, entrar_sala, buscar_tesoro, matar, buscar_trampas, fin_turno, turno_zargon, pisar_casilla, cerca_casilla, usar_casilla)"
        )),
    }
}

fn parse_effect_condition(value: &str) -> Result<EffectCondition, String> {
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    if lower == "sin_monstruos" || lower == "no_enemies" {
        return Ok(EffectCondition::NoEnemies);
    }
    if lower == "objetivo" || lower == "objective" {
        return Ok(EffectCondition::ObjectiveMet);
    }
    let Some((kind, rest)) = value.split_once(':') else {
        return Err(format!(
            "Condición de efecto inválida: '{value}' (llave:, flag:, no_flag:, oro:, enemigo:, sin_enemigo:)"
        ));
    };
    let kind = kind.trim().to_ascii_lowercase();
    let rest = rest.trim();
    if rest.is_empty() {
        return Err(format!("Condición de efecto sin valor: '{value}'"));
    }
    match kind.as_str() {
        "llave" | "objeto" | "key" | "item" => Ok(EffectCondition::HasKey(rest.to_string())),
        "flag" | "bandera" => Ok(EffectCondition::HasFlag(rest.to_string())),
        "no_flag" | "sin_flag" | "not_flag" => Ok(EffectCondition::NotFlag(rest.to_string())),
        "oro" | "gold" => {
            Ok(EffectCondition::Gold(rest.parse().map_err(|_| {
                format!("Oro inválido en condición: '{value}'")
            })?))
        }
        "enemigo" | "enemy" => Ok(EffectCondition::EnemyName(rest.to_string())),
        "sin_enemigo" | "no_enemigo" | "sin_enemigos" | "no_enemy" => {
            Ok(EffectCondition::NoEnemy(rest.to_string()))
        }
        "reputacion" | "reputación" | "reputation" => Ok(EffectCondition::HasReputation(
            rest.parse()
                .map_err(|_| format!("Reputación inválida en condición: '{value}'"))?,
        )),
        "agua_bendita" | "holy_water" | "agua" => Ok(EffectCondition::HasHolyWater(
            rest.parse()
                .map_err(|_| format!("Agua Bendita inválida en condición: '{value}'"))?,
        )),
        _ => Err(format!("Condición de efecto desconocida: '{value}'")),
    }
}

fn parse_effect_action(value: &str) -> Result<EffectAction, String> {
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    if lower == "objetivo" || lower == "objective" {
        return Ok(EffectAction::MarkObjective);
    }
    let Some((kind, rest)) = value.split_once(':') else {
        return Err(format!(
            "Acción de efecto inválida: '{value}' (mensaje:, flag:, llave:, oro:, abrir:...)"
        ));
    };
    let kind = kind.trim().to_ascii_lowercase();
    let rest = rest.trim();
    match kind.as_str() {
        "mensaje" | "aviso" | "message" => Ok(EffectAction::Message(rest.to_string())),
        "flag" | "bandera" => Ok(EffectAction::SetFlag(rest.to_string())),
        "quitar_flag" | "clear_flag" => Ok(EffectAction::ClearFlag(rest.to_string())),
        "llave" | "objeto" | "key" | "item" => Ok(EffectAction::GiveKey(rest.to_string())),
        "oro" | "gold" => {
            Ok(EffectAction::GiveGold(rest.parse().map_err(|_| {
                format!("Oro inválido en acción: '{value}'")
            })?))
        }
        "curar" | "heal" => {
            Ok(EffectAction::Heal(rest.parse().map_err(|_| {
                format!("Curación inválida en acción: '{value}'")
            })?))
        }
        "abrir" | "open" => {
            let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!("Apertura inválida: '{value}' (abrir:x,y,E|S)"));
            }
            let x = parts[0]
                .parse()
                .map_err(|_| format!("x inválida en '{value}'"))?;
            let y = parts[1]
                .parse()
                .map_err(|_| format!("y inválida en '{value}'"))?;
            Ok(EffectAction::OpenDoor {
                x,
                y,
                dir: parse_door_dir(parts[2], value)?,
            })
        }
        "spawn" | "invocar" => {
            let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                return Err(format!(
                    "Invocación inválida: '{value}' (spawn:Raza,x,y,sala)"
                ));
            }
            Ok(EffectAction::Spawn {
                race: parts[0].to_string(),
                x: parts[1]
                    .parse()
                    .map_err(|_| format!("x inválida en '{value}'"))?,
                y: parts[2]
                    .parse()
                    .map_err(|_| format!("y inválida en '{value}'"))?,
                room: parts[3]
                    .parse()
                    .map_err(|_| format!("sala inválida en '{value}'"))?,
            })
        }
        "teleport" | "teletransporte" => {
            let pos = parse_position(rest).map_err(|_| format!("Destino inválido en '{value}'"))?;
            Ok(EffectAction::Teleport { x: pos.x, y: pos.y })
        }
        "revelar" | "reveal" | "aparecer" | "aparecer_sala" | "revelar_sala" => {
            Ok(EffectAction::RevealRoom(rest.parse().map_err(|_| {
                format!("Sala inválida en acción: '{value}'")
            })?))
        }
        "paso" | "abrir_paso" | "pasaje" | "conectar" | "passage" | "open_passage" => {
            let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
            if parts.len() < 3 {
                return Err(format!("Paso inválido: '{value}' (paso:x,y,E|S)"));
            }
            let x = parts[0]
                .parse()
                .map_err(|_| format!("x inválida en '{value}'"))?;
            let y = parts[1]
                .parse()
                .map_err(|_| format!("y inválida en '{value}'"))?;
            Ok(EffectAction::OpenPassage {
                x,
                y,
                dir: parse_door_dir(parts[2], value)?,
            })
        }
        "despertar" | "wake" | "wake_enemy" => Ok(EffectAction::WakeEnemy(rest.to_string())),
        "artefacto" | "artifact" | "reliquia" => {
            Ok(EffectAction::GiveArtifact(rest.to_ascii_lowercase()))
        }
        "reputacion" | "reputación" | "reputation" => Ok(EffectAction::GiveReputation(
            rest.parse()
                .map_err(|_| format!("Reputación inválida en acción: '{value}'"))?,
        )),
        "gastar_reputacion" | "gastar_reputación" | "spend_reputation" => {
            Ok(EffectAction::SpendReputation(rest.parse().map_err(
                |_| format!("Reputación inválida en acción: '{value}'"),
            )?))
        }
        "quitar_oro" | "gastar_oro" | "spend_gold" => {
            Ok(EffectAction::SpendGold(rest.parse().map_err(|_| {
                format!("Oro inválido en acción: '{value}'")
            })?))
        }
        "agua_bendita" | "holy_water" | "entregar_agua_bendita" => {
            Ok(EffectAction::GiveHolyWater(rest.parse().map_err(|_| {
                format!("Agua Bendita inválida en acción: '{value}'")
            })?))
        }
        "gastar_agua_bendita" | "spend_holy_water" => Ok(EffectAction::SpendHolyWater(
            rest.parse()
                .map_err(|_| format!("Agua Bendita inválida en acción: '{value}'"))?,
        )),
        "despejar" | "limpiar" | "clear_blocked" | "desbloquear" => {
            let pos = parse_position(rest)
                .map_err(|_| format!("Casilla inválida en acción: '{value}' (despejar:x,y)"))?;
            Ok(EffectAction::ClearBlocked { x: pos.x, y: pos.y })
        }
        "equipo" | "equipment" => {
            let parts: Vec<&str> = rest.split(',').map(str::trim).collect();
            let raw_id = parts.first().copied().unwrap_or("");
            let Some(id) = crate::game::shop::special_equipment_id(raw_id) else {
                return Err(format!("Equipo especial desconocido en acción: '{value}'"));
            };
            let count = parts
                .get(1)
                .map(|n| {
                    n.parse::<u32>()
                        .map_err(|_| format!("Cantidad inválida en acción: '{value}'"))
                })
                .transpose()?
                .unwrap_or(1);
            if count == 0 {
                return Err(format!(
                    "Cantidad inválida en acción: '{value}' (debe ser >= 1)"
                ));
            }
            Ok(EffectAction::GiveEquipment {
                id: id.to_string(),
                count,
            })
        }
        _ => Err(format!("Acción de efecto desconocida: '{value}'")),
    }
}

fn parse_door_dir(value: &str, line: &str) -> Result<u8, String> {
    match value.trim().to_ascii_uppercase().as_str() {
        "E" | "ESTE" => Ok(0),
        "S" | "SUR" => Ok(1),
        _ => Err(format!("Lado de puerta inválido en '{line}' (E|S)")),
    }
}

fn parse_effect_bool(value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "si" | "sí" | "true" | "1" | "yes" => Ok(true),
        "no" | "false" | "0" => Ok(false),
        _ => Err(format!("Valor booleano inválido: '{value}' (si|no)")),
    }
}

#[allow(clippy::too_many_arguments)]
fn validate_effect(
    effect: &MissionEffect,
    tiles: &[Tile],
    room_ids: &[Vec<u32>],
    width: usize,
    height: usize,
    doors: &[DoorEdge],
    max_room: u32,
) -> Result<(), String> {
    if effect.id.trim().is_empty() {
        return Err("Efecto sin id".into());
    }
    if effect.actions.is_empty() {
        return Err(format!("El efecto '{}' no tiene ninguna acción", effect.id));
    }
    if effect.trigger == EffectTrigger::Start && effect.room.is_some() {
        return Err(format!(
            "El efecto '{}' es de inicio y no admite 'sala'",
            effect.id
        ));
    }
    if effect.trigger == EffectTrigger::ZargonTurn && effect.room.is_some() {
        return Err(format!(
            "El efecto '{}' es de turno de Zargon y no admite 'sala'",
            effect.id
        ));
    }
    if matches!(
        effect.trigger,
        EffectTrigger::StepCell | EffectTrigger::NearCell | EffectTrigger::UseCell
    ) {
        let Some((x, y)) = effect.trigger_cell else {
            return Err(format!(
                "El efecto '{}' necesita 'casilla = x, y' para el disparador {}",
                effect.id,
                match effect.trigger {
                    EffectTrigger::StepCell => "pisar_casilla",
                    EffectTrigger::UseCell => "usar_casilla",
                    _ => "cerca_casilla",
                }
            ));
        };
        if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
            return Err(format!(
                "La casilla ({x},{y}) del efecto '{}' está fuera del mapa",
                effect.id
            ));
        }
        let idx = y as usize * width + x as usize;
        if effect.trigger != EffectTrigger::UseCell
            && matches!(tiles.get(idx), Some(Tile::Wall | Tile::Blocked))
        {
            return Err(format!(
                "La casilla ({x},{y}) del efecto '{}' es un muro o roca",
                effect.id
            ));
        }
        if effect.trigger == EffectTrigger::NearCell && effect.trigger_radius == 0 {
            return Err(format!(
                "El efecto '{}' con cerca_casilla necesita un radio mayor que 0",
                effect.id
            ));
        }
        if let Some(room) = effect.room
            && effect.trigger != EffectTrigger::UseCell
        {
            let actual = room_ids[y as usize][x as usize];
            if room > 0 && actual != room {
                return Err(format!(
                    "El efecto '{}' declara sala {room} pero su casilla ({x},{y}) pertenece a la sala {actual}",
                    effect.id
                ));
            }
        }
    }
    if let Some(room) = effect.room
        && room > max_room
    {
        return Err(format!(
            "El efecto '{}' referencia la sala {room}, que no existe (máx. {max_room})",
            effect.id
        ));
    }
    if let Some(room) = effect.room
        && room > 0
        && !room_ids.iter().flatten().any(|r| *r == room)
    {
        return Err(format!(
            "El efecto '{}' referencia la sala {room}, que no existe (máx. {max_room})",
            effect.id
        ));
    }
    for action in &effect.actions {
        match action {
            EffectAction::OpenDoor { x, y, dir } => {
                if *x < 0 || *y < 0 || *x as usize >= width || *y as usize >= height {
                    return Err(format!(
                        "El efecto '{}' abre una puerta fuera del mapa: ({x},{y})",
                        effect.id
                    ));
                }
                if !doors
                    .iter()
                    .any(|d| d.x == *x && d.y == *y && d.dir == *dir)
                {
                    return Err(format!(
                        "El efecto '{}' abre una puerta inexistente en ({x},{y})",
                        effect.id
                    ));
                }
            }
            EffectAction::Spawn { race, x, y, room } => {
                if race.trim().is_empty() || !crate::entity::enemy::is_known_race(race) {
                    return Err(format!(
                        "El efecto '{}' invoca una raza desconocida: '{race}'",
                        effect.id
                    ));
                }
                if *x < 0 || *y < 0 || *x as usize >= width || *y as usize >= height {
                    return Err(format!(
                        "El efecto '{}' invoca a {race} fuera del mapa: ({x},{y})",
                        effect.id
                    ));
                }
                let idx = *y as usize * width + *x as usize;
                if matches!(tiles.get(idx), Some(Tile::Wall | Tile::Blocked)) {
                    return Err(format!(
                        "El efecto '{}' invoca a {race} sobre un muro en ({x},{y})",
                        effect.id
                    ));
                }
                let actual = room_ids[*y as usize][*x as usize];
                if actual != *room {
                    return Err(format!(
                        "El efecto '{}' invoca a {race} en ({x},{y}) declarando sala {room}, pero la casilla es de la sala {actual}",
                        effect.id
                    ));
                }
                if *room > max_room {
                    return Err(format!(
                        "El efecto '{}' invoca en la sala {room}, que no existe",
                        effect.id
                    ));
                }
            }
            EffectAction::Teleport { x, y } => {
                if *x < 0 || *y < 0 || *x as usize >= width || *y as usize >= height {
                    return Err(format!(
                        "El efecto '{}' teletransporta fuera del mapa: ({x},{y})",
                        effect.id
                    ));
                }
                let idx = *y as usize * width + *x as usize;
                if matches!(tiles.get(idx), Some(Tile::Wall | Tile::Blocked)) {
                    return Err(format!(
                        "El efecto '{}' teletransporta a un muro en ({x},{y})",
                        effect.id
                    ));
                }
            }
            EffectAction::RevealRoom(room)
                if *room == 0
                    || *room > max_room
                    || !room_ids.iter().flatten().any(|r| *r == *room) =>
            {
                return Err(format!(
                    "El efecto '{}' revela la sala {room}, que no existe",
                    effect.id
                ));
            }
            EffectAction::OpenPassage { x, y, dir } => {
                let (nx, ny) = Map::edge_neighbor(*x, *y, *dir);
                if *x < 0
                    || *y < 0
                    || *x as usize >= width
                    || *y as usize >= height
                    || *dir > 1
                    || nx < 0
                    || ny < 0
                    || nx as usize >= width
                    || ny as usize >= height
                {
                    return Err(format!(
                        "El efecto '{}' abre un paso fuera del mapa: ({x},{y})",
                        effect.id
                    ));
                }
            }
            EffectAction::ClearBlocked { x, y } => {
                if *x < 0 || *y < 0 || *x as usize >= width || *y as usize >= height {
                    return Err(format!(
                        "El efecto '{}' despeja una casilla fuera del mapa: ({x},{y})",
                        effect.id
                    ));
                }
            }
            EffectAction::WakeEnemy(name) if name.trim().is_empty() => {
                return Err(format!(
                    "El efecto '{}' tiene 'despertar' sin nombre de monstruo",
                    effect.id
                ));
            }
            EffectAction::GiveArtifact(artifact) if !is_known_artifact(artifact) => {
                return Err(format!(
                    "El efecto '{}' entrega un artefacto desconocido: '{}'",
                    effect.id, artifact
                ));
            }
            EffectAction::SetFlag(flag) | EffectAction::ClearFlag(flag)
                if flag.trim().is_empty() =>
            {
                return Err(format!("El efecto '{}' usa una bandera vacía", effect.id));
            }
            EffectAction::GiveKey(item) if item.trim().is_empty() => {
                return Err(format!("El efecto '{}' entrega una llave vacía", effect.id));
            }
            _ => {}
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn parse_effects(
    lines: &[String],
    tiles: &[Tile],
    room_ids: &[Vec<u32>],
    width: usize,
    height: usize,
    doors: &[DoorEdge],
    max_room: u32,
) -> Result<Vec<MissionEffect>, String> {
    let mut effects: Vec<MissionEffect> = Vec::new();
    let mut current: Option<MissionEffect> = None;
    let mut ids = std::collections::HashSet::new();
    let flush = |effect: MissionEffect, effects: &mut Vec<MissionEffect>| -> Result<(), String> {
        validate_effect(&effect, tiles, room_ids, width, height, doors, max_room)?;
        effects.push(effect);
        Ok(())
    };
    for line in lines {
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("Efecto inválido: '{line}' (clave = valor)"));
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        if key == "id" {
            if let Some(effect) = current.take() {
                flush(effect, &mut effects)?;
            }
            if value.is_empty() {
                return Err(format!("Efecto sin id: '{line}'"));
            }
            if !ids.insert(value.to_string()) {
                return Err(format!("Efecto duplicado: '{value}'"));
            }
            current = Some(MissionEffect {
                id: value.to_string(),
                trigger: EffectTrigger::Start,
                room: None,
                requires: Vec::new(),
                actions: Vec::new(),
                repeat: false,
                trigger_cell: None,
                trigger_radius: 0,
            });
            continue;
        }
        let Some(effect) = current.as_mut() else {
            return Err(format!(
                "La clave '{}' aparece antes del primer 'id' en [EFFECT]",
                key
            ));
        };
        match key.as_str() {
            "trigger" | "disparador" => effect.trigger = parse_effect_trigger(value)?,
            "sala" | "room" => {
                effect.room = Some(
                    value
                        .parse()
                        .map_err(|_| format!("Sala inválida en efecto: '{value}'"))?,
                )
            }
            "requiere" | "requires" => effect.requires.push(parse_effect_condition(value)?),
            "accion" | "acción" | "action" => effect.actions.push(parse_effect_action(value)?),
            "repetir" | "repeat" => effect.repeat = parse_effect_bool(value)?,
            "casilla" | "celda" | "cell" | "trigger_cell" => {
                let pos = parse_position(value)
                    .map_err(|_| format!("Casilla de efecto inválida en '{line}' (usa x, y)"))?;
                effect.trigger_cell = Some((pos.x, pos.y));
            }
            "radio" | "distancia" | "radius" | "trigger_radius" => {
                effect.trigger_radius = value
                    .parse::<u32>()
                    .map_err(|_| format!("Radio de efecto inválido en '{line}'"))?;
            }
            other => return Err(format!("Clave de efecto desconocida: '{other}'")),
        }
    }
    if let Some(effect) = current.take() {
        flush(effect, &mut effects)?;
    }
    Ok(effects)
}

fn parse_position(value: &str) -> Result<crate::entity::Position, String> {
    // Se admiten 'x,y', 'x:y' y 'x/y' (la coma separa campos de la línea).
    let parts: Vec<&str> = value.split([',', ':', '/']).collect();
    if parts.len() != 2 {
        return Err(format!("Posición inválida: '{value}' (usa x:y)"));
    }
    Ok(crate::entity::Position::new(
        parts[0]
            .trim()
            .parse()
            .map_err(|_| format!("x inválida en '{value}'"))?,
        parts[1]
            .trim()
            .parse()
            .map_err(|_| format!("y inválida en '{value}'"))?,
    ))
}

#[allow(clippy::too_many_arguments)]
fn validate_entity_placement(
    x: i32,
    y: i32,
    room: u32,
    tiles: &[Tile],
    room_ids: &[Vec<u32>],
    width: usize,
    height: usize,
    kind: &str,
) -> Result<(), String> {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return Err(format!(
            "{} en ({},{}) está fuera del mapa ({}x{})",
            kind, x, y, width, height
        ));
    }
    let idx = y as usize * width + x as usize;
    let on_stairs = matches!(tiles.get(idx), Some(Tile::Stairs));
    if let Some(tile) = tiles.get(idx)
        && matches!(tile, Tile::Wall | Tile::Blocked)
    {
        return Err(format!("{} en ({},{}) está sobre un muro", kind, x, y));
    }
    // Los héroes pueden empezar sobre la Escalera (sala de inicio).
    if on_stairs && kind == "Hero" {
        return Ok(());
    }
    let actual_room = room_ids[y as usize][x as usize];
    if actual_room != room {
        return Err(format!(
            "{} en ({},{}) declara sala {} pero el tile pertenece a la sala {}",
            kind, x, y, room, actual_room
        ));
    }
    Ok(())
}

/// Helper para tests: construye un mapa desde cadenas.
pub fn from_parts(tiles: &str, entities: &str) -> Result<Map, String> {
    let content = format!("[TILES]\n{}\n[ENTITIES]\n{}", tiles.trim(), entities.trim());
    Map::parse(&content)
}

/// Evita que `weapon_by_name` quede sin usar si el parser cambia.
pub fn weapon_name_exists(name: &str) -> bool {
    weapon_by_name(name).is_some()
}

/// Comprueba si una entidad es un héroe (helper del parser).
pub fn is_hero(entity: &Entity) -> bool {
    entity.entity_type == EntityType::Hero
}
