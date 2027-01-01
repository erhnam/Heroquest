use serde::{Deserialize, Serialize};

use crate::dice::DiceFace;
use crate::entity::Position;
use crate::map::TrapType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::North => (0, -1),
            Direction::South => (0, 1),
            Direction::East => (1, 0),
            Direction::West => (-1, 0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Direction::North => "Norte",
            Direction::South => "Sur",
            Direction::East => "Este",
            Direction::West => "Oeste",
        }
    }
}

/// Hueco de inventario que se puede pasar de un héroe a otro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventorySlot {
    Potion(usize),
    Scroll(usize),
    Weapon(usize),
    Armor(usize),
    Artifact(usize),
    Key(usize),
    Tools,
    HolyWater,
    WaterOrb,
    Abrojos,
    SmokeBomb,
    ReagentCase,
    Reagent(usize),
}

/// Elección del Hada (Druida): curar 2 PC a un Héroe o Buscar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FairyAction {
    Heal(crate::entity::EntityId),
    Search,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    /// Un paso en una dirección (UI).
    Step(Direction),
    /// Varios pasos seguidos (tests y atajos).
    Move {
        dir: Direction,
        steps: u8,
    },
    Jump(Direction),
    /// Activar voluntariamente una trampa de mueble descubierta adyacente.
    TriggerTrap(Direction),
    OpenDoor(Direction),
    Attack(crate::entity::EntityId),
    /// Atacar una ficha de Hielo Mágico/Sólido en una casilla (3 dados; 5 Calaveras la destruyen).
    AttackIce {
        x: i32,
        y: i32,
    },
    Cast {
        spell: usize,
        target: Option<crate::entity::EntityId>,
    },
    /// Restauración Divina: cada Héroe afectado elige Cuerpo (false) o Mente
    /// (true) a recuperar.
    CastRestore {
        spell: usize,
        choices: Vec<(crate::entity::EntityId, bool)>,
    },
    /// Luz purificadora: reparte exactamente 3 puntos de daño entre enemigos
    /// visibles (entidad, puntos).
    CastLight {
        spell: usize,
        allocations: Vec<(crate::entity::EntityId, u8)>,
    },
    /// Hada (Druida): elige entre curar 2 PC a un Héroe o buscar/revelar.
    CastFairy {
        spell: usize,
        action: FairyAction,
    },
    /// Genio: abrir una puerta concreta del tablero (dir 0/1 = borde, 2 = casilla).
    CastGenieDoor {
        x: i32,
        y: i32,
        dir: u8,
    },
    /// Lanzar un pergamino (nombres de hechizo del héroe): vale para
    /// cualquier héroe, un solo uso (se tacha tras lanzar).
    CastScroll {
        scroll: usize,
        target: Option<crate::entity::EntityId>,
    },
    /// Cambiar el arma equipada por otra de la mochila (gratis).
    EquipWeapon {
        weapon: usize,
    },
    /// Poner o guardar una pieza de armadura (índice en armaduras puestas y
    /// después guardadas; gratis).
    ToggleArmor {
        armor: usize,
    },
    /// Beber una poción (no consume acción; también vale para salvarse a 0).
    DrinkPotion {
        potion: usize,
    },
    /// Administrar una poción a un aliado animal adyacente (acción; ni el
    /// Héroe ni el aliado pueden estar adyacentes a un Monstruo).
    AdministerPotion {
        ally: crate::entity::EntityId,
        potion: usize,
    },
    /// Usar el Anillo del Retorno (devuelve a los héroes visibles al inicio).
    UseRingOfReturn,
    /// Delthrak: usar el Brazalete Raptoguardián para invocar al aliado Raptor.
    SummonRaptor,
    /// Bomba de Humo (La Luna del Terror): envuelve a un monstruo adyacente.
    UseSmokeBomb {
        target: crate::entity::EntityId,
    },
    /// Usar los Abrojos (coloca una ficha en una casilla ya transitada; gratis).
    UseAbrojos {
        target: Position,
    },
    /// Consumir un Reactivo directamente (Flor +1 PC, Planta +1 PM; gratis).
    UseReagent {
        reagent: usize,
    },
    /// Elaborar una Poción con el Estuche de Reactivos (acción, junto al Banco
    /// de Alquimista). `choice` es la opción dentro del Reactivo.
    CraftPotion {
        reagent: usize,
        choice: usize,
    },
    /// Activar la Máscara Sagrada (1/misión, gratis): atravesar enemigos este turno.
    UseSacredMask,
    /// Activar el Manto de las Sombras (acción, 1/misión).
    UseShadowCloak,
    /// Hacer sonar el Cuerno de Guerra de Mando (acción, 1/misión).
    UseWarHorn,
    /// Usar el Brazalete de Curación (1/misión; gratis).
    UseHealingBracelet,
    /// Leer el Tomo de Hechicero (1/misión; gratis).
    UseWizardTome,
    /// Vara de Telekinesis sobre un Monstruo visible (1/misión).
    UseTelekinesis {
        target: crate::entity::EntityId,
    },
    /// Dedo con Anillo: Fuego de la Ira sobre un Monstruo visible.
    UseDedoAnillo {
        target: crate::entity::EntityId,
    },
    /// Familiar de Mago: escuchar tras una puerta cerrada adyacente.
    UseFamiliar {
        dir: Direction,
    },
    /// Lanzar Polvo de Desaparición sobre un Héroe (un solo uso).
    UseDisappearanceDust {
        target: crate::entity::EntityId,
    },
    /// Usar las Cenizas de Fénix como Reactivo (0 = 5 Pociones de Curación,
    /// 1 = 1 Elixir de Vida).
    CraftWithPhoenixAshes {
        choice: usize,
    },
    /// Recoger el botín de la casilla (gratis, no consume acción).
    PickUp,
    /// Agua Bendita: en lugar de atacar, mata a un Muerto Viviente adyacente.
    UseHolyWater {
        target: crate::entity::EntityId,
    },
    /// Alternar las Fichas de Disfraz del grupo (La Luna del Terror).
    ToggleDisguise,
    SearchTreasure,
    /// Confirmar la carta de tesoro mostrada y aplicar su efecto.
    ResolveCard,
    /// Confirmar el mensaje modal de un efecto y continuar sus acciones.
    ResolveEffectMessage,
    SearchSecretDoors,
    SearchTraps,
    /// Tirar los dados de movimiento. `faces` vacías = los tira el motor
    /// (TUI); con valores = los ha tirado el jugador en la bandeja (gfx).
    RollMove {
        faces: Vec<u8>,
    },
    /// Ajustar los dados de movimiento pendientes (+1/-1, entre 1 y 8).
    AdjustMove {
        delta: i8,
    },
    /// Mover 8 sin tirar (regla de la mesa, sin monstruos a la vista).
    TakeEight,
    Disarm(Direction),
    /// Delthrak: el héroe enredado emplea su acción en liberarse/romper las
    /// enredaderas de su propia casilla.
    BreakFree,
    /// Delthrak: destruir las enredaderas de una casilla adyacente (o liberar
    /// a un héroe enredado adyacente) con una acción.
    CutVines(Direction),
    /// Delthrak: beber del Estanque Sagrado (acción, adyacente).
    DrinkPool,
    /// Delthrak: buscar Tesoro en una sala con Estanque de Agua optando por
    /// recuperar 1 PC en lugar de robar carta.
    SearchTreasurePool,
    /// Delthrak: activar el objetivo especial de la misión (sellar la fisura
    /// o tocar el corazón del Vástago).
    UseObjective,
    /// Interactuar con una casilla adyacente que tenga efectos `usar_casilla`.
    Interact {
        x: i32,
        y: i32,
    },
    /// Usar un Frasco de Sales Estimulantes: `Some(aliado)` cura su parálisis
    /// (cuesta acción); `None` las inhala el propio Héroe (inmunidad 3 turnos).
    UseSalts {
        target: Option<crate::entity::EntityId>,
    },
    /// Resolver una carta de evento de mazmorra que pide decisión.
    ResolveEvent {
        choice: usize,
    },
    /// Delthrak: elegir el siguiente camino de la campaña ramificada.
    ResolveMissionChoice {
        choice: usize,
    },
    /// Delthrak (Conclusión C): elegir la poción de premio para el héroe
    /// pendiente de la tienda del alquimista.
    ChooseRewardPotion {
        potion: String,
    },
    /// Desaparecer: el Héroe cancela voluntariamente el hechizo.
    CancelVanish,
    /// Pasar oro entre héroes (gratis; también entre misiones).
    TransferGold {
        from: crate::entity::EntityId,
        to: crate::entity::EntityId,
        amount: u32,
    },
    /// Pasar un objeto del inventario a otro héroe (gratis).
    TransferItem {
        from: crate::entity::EntityId,
        to: crate::entity::EntityId,
        slot: InventorySlot,
    },
    /// Tirar/soltar un objeto del inventario (se pierde).
    DropItem {
        hero: crate::entity::EntityId,
        slot: InventorySlot,
    },
    /// Sacerdote Guerrero: elige sus 3 Plegarias al empezar la misión.
    ChoosePrayers {
        hero: crate::entity::EntityId,
        names: Vec<String>,
    },
    /// Elfo: elige grupo elemental ("fire"/"water"/"earth"/"air") o "elven".
    ChooseElfSpells {
        element: String,
    },
    /// Mago: elige 3 de los 4 grupos elementales ("fire"/"water"/"earth"/"air").
    ChooseMageSpells {
        groups: Vec<String>,
    },
    EndTurn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventTone {
    Info,
    Good,
    Bad,
    Combat,
    Magic,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    TurnStarted {
        hero: crate::entity::EntityId,
        name: String,
        movement: u8,
        move_faces: Vec<u8>,
    },
    TurnEnded {
        hero: crate::entity::EntityId,
        name: String,
    },
    Moved {
        hero: crate::entity::EntityId,
        name: String,
        from: Position,
        to: Position,
        remaining: u8,
    },
    Blocked {
        hero: crate::entity::EntityId,
        name: String,
        reason: String,
    },
    DoorOpened {
        by: crate::entity::EntityId,
        name: String,
        pos: Position,
        secret: bool,
    },
    RoomRevealed {
        room: u32,
    },
    TrapDiscovered {
        pos: Position,
        kind: TrapType,
    },
    SecretDoorDiscovered {
        pos: Position,
    },
    TrapTriggered {
        hero: crate::entity::EntityId,
        name: String,
        pos: Position,
        kind: TrapType,
        damage: u8,
        dodged: bool,
        faces: Vec<DiceFace>,
    },
    TrapDisarmed {
        hero: crate::entity::EntityId,
        name: String,
        pos: Position,
        kind: TrapType,
        face: DiceFace,
    },
    TrapDisarmFailed {
        hero: crate::entity::EntityId,
        name: String,
        pos: Position,
        kind: TrapType,
        damage: u8,
        face: DiceFace,
    },
    AttackResolved {
        attacker: crate::entity::EntityId,
        attacker_name: String,
        defender: crate::entity::EntityId,
        defender_name: String,
        attack_dice: u8,
        attack_hits: u8,
        attack_faces: Vec<DiceFace>,
        defense_dice: u8,
        defense_blocks: u8,
        defense_faces: Vec<DiceFace>,
        defender_is_hero: bool,
        damage: u8,
        killed: bool,
        /// Ataque con arma contundente: los escudos son impactos.
        #[serde(default)]
        blunt: bool,
        /// El defensor queda aturdido en su próximo turno.
        #[serde(default)]
        stunned: bool,
    },
    SpellCast {
        caster: crate::entity::EntityId,
        caster_name: String,
        spell: String,
        target_name: Option<String>,
        /// Posición del objetivo en el momento del lanzamiento: permite
        /// dibujar el haz aunque el objetivo muera y salga del tablero.
        #[serde(default)]
        target_pos: Option<Position>,
        text: String,
    },
    MonsterTurnStarted,
    MonsterTurnEnded,
    MonsterMoved {
        enemy: crate::entity::EntityId,
        name: String,
        from: Position,
        to: Position,
    },
    MonsterStunned {
        enemy: crate::entity::EntityId,
        name: String,
    },
    HeroStunned {
        hero: crate::entity::EntityId,
        name: String,
    },
    HeroDied {
        hero: crate::entity::EntityId,
        name: String,
    },
    EnemyDied {
        enemy: crate::entity::EntityId,
        name: String,
    },
    SearchResult(String),
    /// Carta de tesoro mostrada al jugador, pendiente de pulsar OK para
    /// resolver su efecto (el motor la aplica en `ResolveCard`).
    TreasureCardShown {
        hero: crate::entity::EntityId,
        name: String,
        title: String,
        text: String,
    },
    /// Carta de hechizo (de Héroe o de Terror) mostrada antes de resolverla.
    CardShown {
        name: String,
        title: String,
        text: String,
    },
    FurnitureTrapDiscovered {
        pos: Position,
        name: String,
    },
    GoldFound {
        hero: crate::entity::EntityId,
        name: String,
        amount: u32,
        /// Aviso completo (título + texto de carta) si viene del mazo de Tesoro.
        #[serde(default)]
        card: Option<String>,
    },
    PotionFound {
        hero: crate::entity::EntityId,
        name: String,
        potion: String,
    },
    ScrollFound {
        hero: crate::entity::EntityId,
        name: String,
        scroll: String,
    },
    WeaponFound {
        hero: crate::entity::EntityId,
        name: String,
        weapon: String,
    },
    /// Armadura/artefacto encontrado (Armadura de Borin, etc.).
    ArmorFound {
        hero: crate::entity::EntityId,
        name: String,
        armor: String,
    },
    /// Artefacto de un solo uso encontrado (Anillo del Retorno, etc.).
    ArtifactFound {
        hero: crate::entity::EntityId,
        name: String,
        artifact: String,
    },
    /// Artefacto usado.
    ArtifactUsed {
        hero: crate::entity::EntityId,
        name: String,
        artifact: String,
    },
    HazardDrawn {
        hero: crate::entity::EntityId,
        name: String,
        hazard: String,
        damage: u8,
        /// Aviso completo (título + texto de carta) si viene del mazo de Tesoro.
        #[serde(default)]
        card: Option<String>,
    },
    WanderingMonster {
        enemy: crate::entity::EntityId,
        name: String,
        pos: Position,
    },
    MonstersSummoned {
        caster: crate::entity::EntityId,
        name: String,
        count: u8,
    },
    HeroAsleep {
        hero: crate::entity::EntityId,
        name: String,
    },
    MonsterAsleep {
        enemy: crate::entity::EntityId,
        name: String,
    },
    PotionDrunk {
        hero: crate::entity::EntityId,
        name: String,
        potion: String,
        text: String,
        /// Resultado de la tirada de Dado Rojo si la poción lo exige
        /// (p. ej. Poción Curativa: restaura 1d6 PC).
        #[serde(default)]
        roll: Option<u8>,
    },
    LootTaken {
        hero: crate::entity::EntityId,
        name: String,
        gold: u32,
        potions: Vec<String>,
        keys: Vec<String>,
        weapon: Option<String>,
    },
    ShopBought {
        hero: crate::entity::EntityId,
        name: String,
        item: String,
        price: u32,
    },
    /// Tirada de activación del mazo de eventos al final de la ronda.
    DungeonEventCheck {
        round: u32,
        roll: u8,
        threshold: u8,
        /// Se ha robado carta (se muestra el dado antes de la carta).
        drawn: bool,
    },
    /// Carta de evento resuelta (con el resumen de lo ocurrido).
    DungeonEventCard {
        card: crate::game::dungeon::DungeonCard,
        outcome: String,
    },
    /// Carta de evento que espera una decisión del jugador.
    DungeonEventChoice {
        card: crate::game::dungeon::DungeonCard,
    },
    /// Carta de evento mostrada, esperando que el jugador pulse Continuar.
    DungeonEventShow {
        card: crate::game::dungeon::DungeonCard,
    },
    /// Tirada de dados rojos de una carta de evento.
    DungeonRedRoll {
        title: String,
        faces: Vec<u8>,
        result: String,
    },
    /// Tirada de dados de combate de una carta de evento.
    DungeonDiceRoll {
        title: String,
        faces: Vec<DiceFace>,
        result: String,
    },
    /// Tirada de dados rojos de un hechizo (Fuego de la Ira, Bola de Fuego).
    SpellRoll {
        caster_name: String,
        spell: String,
        faces: Vec<u8>,
        result: String,
        /// Lanzador y objetivo únicos (para la cabecera de enfrentamiento).
        #[serde(default)]
        caster: Option<crate::entity::EntityId>,
        #[serde(default)]
        target: Option<crate::entity::EntityId>,
        #[serde(default)]
        target_name: Option<String>,
        #[serde(default)]
        damage: u8,
        #[serde(default)]
        killed: bool,
    },
    /// Tirada para saltar una trampa (1 dado de combate).
    JumpRoll {
        hero: crate::entity::EntityId,
        name: String,
        faces: Vec<DiceFace>,
        success: bool,
    },
    /// Tirada de 2 dados rojos para una puerta mágica (misión 10).
    TeleportRoll {
        name: String,
        faces: Vec<u8>,
        total: u8,
        to: Option<Position>,
    },
    /// Un héroe o monstruo se teletransporta.
    Teleported {
        hero: crate::entity::EntityId,
        name: String,
        from: Position,
        to: Position,
    },
    /// Un héroe coge las 5.000 monedas malditas de la mina.
    MineGoldTaken {
        hero: crate::entity::EntityId,
        name: String,
        amount: u32,
    },
    /// Un héroe suelta el oro de la mina y desaparece.
    MineGoldDropped {
        hero: crate::entity::EntityId,
        name: String,
        amount: u32,
    },
    /// Tirada de salida de la misión 10 (2 o 12).
    ExitRoll {
        faces: Vec<u8>,
        total: u8,
        success: bool,
    },
    ObjectiveMet,
    Victory,
    Defeat,
    Info(String),
    /// Mensaje configurable de una acción `mensaje:Texto` de `[EFFECT]`.
    /// La interfaz lo muestra como aviso modal cuando se activa el efecto.
    EffectMessage(String),
}

impl Event {
    pub fn tone(&self) -> EventTone {
        match self {
            Event::DoorOpened { .. }
            | Event::RoomRevealed { .. }
            | Event::TrapDiscovered { .. }
            | Event::FurnitureTrapDiscovered { .. }
            | Event::SecretDoorDiscovered { .. }
            | Event::TrapDisarmed { .. }
            | Event::EnemyDied { .. }
            | Event::GoldFound { .. }
            | Event::PotionFound { .. }
            | Event::ScrollFound { .. }
            | Event::WeaponFound { .. }
            | Event::ArmorFound { .. }
            | Event::ArtifactFound { .. }
            | Event::ArtifactUsed { .. }
            | Event::PotionDrunk { .. }
            | Event::LootTaken { .. }
            | Event::ShopBought { .. }
            | Event::ObjectiveMet
            | Event::Victory => EventTone::Good,
            Event::MineGoldTaken { .. } => EventTone::Bad,
            Event::JumpRoll { success: false, .. } => EventTone::Bad,
            Event::Blocked { .. }
            | Event::TrapTriggered { .. }
            | Event::TrapDisarmFailed { .. }
            | Event::HazardDrawn { .. }
            | Event::WanderingMonster { .. }
            | Event::HeroDied { .. }
            | Event::Defeat => EventTone::Bad,
            Event::AttackResolved { .. }
            | Event::MonsterMoved { .. }
            | Event::HeroStunned { .. }
            | Event::HeroAsleep { .. }
            | Event::MonsterAsleep { .. }
            | Event::MonstersSummoned { .. }
            | Event::MonsterStunned { .. } => EventTone::Combat,
            Event::DungeonEventCard { .. }
            | Event::DungeonEventChoice { .. }
            | Event::DungeonEventShow { .. }
            | Event::SpellRoll { .. }
            | Event::TeleportRoll { .. }
            | Event::Teleported { .. }
            | Event::ExitRoll { .. }
            | Event::JumpRoll { success: true, .. } => EventTone::Magic,
            Event::DungeonEventCheck { .. }
            | Event::DungeonRedRoll { .. }
            | Event::DungeonDiceRoll { .. } => EventTone::Info,
            Event::SpellCast { .. } => EventTone::Magic,
            Event::TurnStarted { .. }
            | Event::TurnEnded { .. }
            | Event::MonsterTurnStarted
            | Event::MonsterTurnEnded => EventTone::System,
            _ => EventTone::Info,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Event::TurnStarted {
                name,
                movement,
                move_faces,
                ..
            } => {
                let dice = if move_faces.is_empty() {
                    String::new()
                } else {
                    format!(
                        " [{}]",
                        move_faces
                            .iter()
                            .map(|d| d.to_string())
                            .collect::<Vec<_>>()
                            .join("+")
                    )
                };
                format!("Turno de {name}. Movimiento: {movement}{dice}.")
            }
            Event::TurnEnded { name, .. } => format!("{name} termina su turno."),
            Event::Moved {
                name,
                from,
                to,
                remaining,
                ..
            } => format!(
                "{name} se mueve de ({},{}) a ({},{}). Quedan {remaining}.",
                from.x, from.y, to.x, to.y
            ),
            Event::Blocked { name, reason, .. } => format!("{name}: {reason}"),
            Event::DoorOpened {
                name, pos, secret, ..
            } => {
                if *secret {
                    format!("{name} abre la puerta secreta en ({},{}).", pos.x, pos.y)
                } else {
                    format!("{name} abre la puerta en ({},{}).", pos.x, pos.y)
                }
            }
            Event::RoomRevealed { room } => format!("Habitación {room} revelada."),
            Event::TrapDiscovered { pos, kind: _ } => {
                format!(
                    "La casilla ({},{}) parece sospechosa: hay una trampa sin identificar.",
                    pos.x, pos.y
                )
            }
            Event::FurnitureTrapDiscovered { pos, name } => {
                format!("El {name} parece peligroso (en {},{}).", pos.x, pos.y)
            }
            Event::SecretDoorDiscovered { pos } => {
                format!("Puerta secreta descubierta en ({},{}).", pos.x, pos.y)
            }
            Event::TrapTriggered {
                name,
                pos,
                kind,
                damage,
                dodged,
                faces,
                ..
            } => {
                let dice = if faces.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", crate::dice::faces_text(faces))
                };
                if *dodged {
                    format!(
                        "{name} esquiva la trampa de {} en ({},{}){dice}.",
                        trap_name(*kind),
                        pos.x,
                        pos.y
                    )
                } else {
                    format!(
                        "{name} activa la trampa de {} en ({},{}){}: {} de daño.",
                        trap_name(*kind),
                        pos.x,
                        pos.y,
                        dice,
                        damage
                    )
                }
            }
            Event::TrapDisarmed {
                name,
                pos,
                kind,
                face,
                ..
            } => format!(
                "{name} desactiva la trampa de {} en ({},{}) [{}].",
                trap_name(*kind),
                pos.x,
                pos.y,
                face.glyph()
            ),
            Event::TrapDisarmFailed {
                name,
                pos,
                kind,
                damage,
                face,
                ..
            } => format!(
                "{name} falla al desactivar la trampa de {} en ({},{}) [{}]: {} de daño.",
                trap_name(*kind),
                pos.x,
                pos.y,
                face.glyph(),
                damage
            ),
            Event::AttackResolved {
                attacker_name,
                defender_name,
                attack_dice,
                attack_hits,
                attack_faces,
                defense_dice,
                defense_blocks,
                defense_faces,
                damage,
                killed,
                blunt,
                stunned,
                ..
            } => {
                let hits = if *blunt { "impactos" } else { "calaveras" };
                let mut text = format!(
                    "{attacker_name} ataca con {attack_dice} dados [{}]: {attack_hits} {hits}. {defender_name} defiende con {defense_dice} dados [{}]: {defense_blocks} escudos. Daño: {damage}.",
                    crate::dice::faces_text(attack_faces),
                    crate::dice::faces_text(defense_faces),
                );
                if *stunned {
                    text.push_str(" ¡Aturdido!");
                }
                if *killed {
                    text.push_str(" ¡Objetivo eliminado!");
                }
                text
            }
            Event::SpellCast {
                caster_name,
                spell,
                target_name,
                text,
                ..
            } => {
                let target = target_name
                    .as_ref()
                    .map(|t| format!(" sobre {t}"))
                    .unwrap_or_default();
                format!("{caster_name} lanza {spell}{target}: {text}")
            }
            Event::MonsterTurnStarted => "Turno de Zargon: actúan los monstruos.".into(),
            Event::MonsterTurnEnded => "Fin del turno de Zargon.".into(),
            Event::MonsterMoved { name, from, to, .. } => format!(
                "{name} se mueve de ({},{}) a ({},{}).",
                from.x, from.y, to.x, to.y
            ),
            Event::MonsterStunned { name, .. } => {
                format!("{name} está aturdido y pierde el turno.")
            }
            Event::HeroStunned { name, .. } => {
                format!("{name} está atenazado por el miedo y pierde el turno.")
            }
            Event::HeroDied { name, .. } => format!("¡{name} ha muerto!"),
            Event::EnemyDied { name, .. } => format!("{name} ha sido derrotado."),
            Event::SearchResult(text) => text.clone(),
            Event::TreasureCardShown {
                name, title, text, ..
            } => {
                format!("{name} encuentra la carta de tesoro «{title}»:\n\n{text}")
            }
            Event::CardShown { name, title, text } => {
                format!("{name} usa la carta «{title}»:\n\n{text}")
            }
            Event::GoldFound {
                name, amount, card, ..
            } => {
                if let Some(card) = card {
                    format!("{name} encuentra un tesoro: {card} (+{amount} de oro)")
                } else {
                    format!("{name} encuentra {amount} monedas de oro.")
                }
            }
            Event::PotionFound { name, potion, .. } => {
                let titulo = crate::game::cartas::titulo_o(potion, potion);
                let texto = crate::game::cartas::texto_o(potion, "");
                if texto.is_empty() {
                    format!("{name} encuentra una {titulo}.")
                } else {
                    format!("{name} encuentra una {titulo}: {texto}")
                }
            }
            Event::ScrollFound { name, scroll, .. } => {
                let titulo = crate::game::cartas::titulo_o(scroll, scroll);
                let texto = crate::game::cartas::texto_o_tipo(scroll, "Pergamino de Hechizo", "");
                if texto.is_empty() {
                    format!("{name} encuentra un pergamino de {titulo} (un solo uso).")
                } else {
                    format!("{name} encuentra un pergamino de {titulo} (un solo uso): {texto}")
                }
            }
            Event::WeaponFound { name, weapon, .. } => {
                let titulo = crate::game::cartas::titulo_o(weapon, weapon);
                let texto = crate::game::cartas::texto_o(weapon, "");
                if texto.is_empty() {
                    format!("{name} encuentra {titulo}.")
                } else {
                    format!("{name} encuentra {titulo}: {texto}")
                }
            }
            Event::ArmorFound { name, armor, .. } => {
                let titulo = crate::game::cartas::titulo_o(armor, armor);
                let texto = crate::game::cartas::texto_o(armor, "");
                if texto.is_empty() {
                    format!("{name} encuentra {titulo}.")
                } else {
                    format!("{name} encuentra {titulo}: {texto}")
                }
            }
            Event::ArtifactFound { name, artifact, .. } => {
                let titulo = crate::game::cartas::titulo_o(artifact, artifact);
                let texto = crate::game::cartas::texto_o(artifact, "");
                if texto.is_empty() {
                    format!("{name} encuentra el artefacto {titulo}.")
                } else {
                    format!("{name} encuentra el artefacto {titulo}: {texto}")
                }
            }
            Event::ArtifactUsed { name, artifact, .. } => {
                let titulo = crate::game::cartas::titulo_o(artifact, artifact);
                let texto = crate::game::cartas::texto_o(
                    artifact,
                    "todos los héroes visibles vuelven al inicio.",
                );
                format!("{name} invoca {titulo}: {texto}")
            }
            Event::HazardDrawn {
                name,
                hazard,
                damage,
                card,
                ..
            } => {
                if let Some(card) = card {
                    format!("{name} sufre una carta de peligro: {card} ({damage} de daño)")
                } else {
                    format!("{name} sufre {hazard}: {damage} de daño.")
                }
            }
            Event::WanderingMonster { name, pos, .. } => format!(
                "¡Monstruo errante! {name} aparece en ({},{}).",
                pos.x, pos.y
            ),
            Event::MonstersSummoned { name, count, .. } => {
                format!("¡{name} invoca {count} monstruo(s)!")
            }
            Event::HeroAsleep { name, .. } => {
                format!("{name} sigue dormido.")
            }
            Event::MonsterAsleep { name, .. } => {
                format!("{name} sigue dormido.")
            }
            Event::PotionDrunk {
                name, potion, text, ..
            } => {
                let titulo = crate::game::cartas::titulo_o(potion, potion);
                let cuerpo = text.trim().trim_end_matches('.');
                format!("{name} bebe {titulo}: {cuerpo}.")
            }
            Event::LootTaken {
                name,
                gold,
                potions,
                keys,
                weapon,
                ..
            } => {
                let mut parts = Vec::new();
                if *gold > 0 {
                    parts.push(format!("{gold} monedas de oro"));
                }
                parts.extend(potions.iter().cloned());
                parts.extend(keys.iter().cloned());
                if let Some(weapon) = weapon {
                    parts.push(format!("{weapon} (equipada)"));
                }
                if parts.is_empty() {
                    format!("{name} registra el botín pero no se lleva nada útil.")
                } else {
                    format!("{name} recoge: {}.", parts.join(", "))
                }
            }
            Event::ShopBought {
                name, item, price, ..
            } => {
                format!("{name} compra {item} por {price} de oro.")
            }
            Event::DungeonEventCheck {
                roll, threshold, ..
            } => {
                if *roll >= *threshold {
                    format!("Dado de eventos: {roll} (umbral {threshold}). ¡Se roba una carta!")
                } else {
                    format!("Dado de eventos: {roll} (umbral {threshold}). No ocurre nada.")
                }
            }
            Event::DungeonEventCard { card, outcome } => {
                let titulo = crate::game::cartas::titulo_o(card.name(), card.name());
                if outcome.is_empty() {
                    let texto = crate::game::cartas::texto_o(card.name(), card.text());
                    format!("Evento: {titulo} — {texto}")
                } else {
                    format!("Evento: {titulo} — {outcome}")
                }
            }
            Event::DungeonEventChoice { card } | Event::DungeonEventShow { card } => {
                let titulo = crate::game::cartas::titulo_o(card.name(), card.name());
                let texto = crate::game::cartas::texto_o(card.name(), card.text());
                format!("Evento: {titulo} — {texto}")
            }
            Event::DungeonRedRoll {
                title,
                faces,
                result,
            } => format!(
                "{title}: [{}] {result}",
                faces
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join("+")
            ),
            Event::DungeonDiceRoll {
                title,
                faces,
                result,
            } => format!("{title}: [{}] {result}", crate::dice::faces_text(faces)),
            Event::SpellRoll {
                caster_name,
                spell,
                faces,
                result,
                ..
            } => format!(
                "{caster_name} lanza {spell}: [{}] {result}",
                faces
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join("+")
            ),
            Event::JumpRoll {
                name,
                faces,
                success,
                ..
            } => format!(
                "{name} salta la trampa: [{}] {}",
                crate::dice::faces_text(faces),
                if *success {
                    "¡éxito!"
                } else {
                    "falla y cae en la trampa"
                }
            ),
            Event::TeleportRoll {
                name,
                faces,
                total,
                to,
            } => {
                let dice = faces
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join("+");
                match to {
                    Some(pos) => format!(
                        "{name} tira {dice} = {total}: puerta mágica a ({},{}).",
                        pos.x, pos.y
                    ),
                    None => format!("{name} tira {dice} = {total}: no hay casilla {total}."),
                }
            }
            Event::Teleported { name, from, to, .. } => format!(
                "{name} se teletransporta de ({},{}) a ({},{}).",
                from.x, from.y, to.x, to.y
            ),
            Event::MineGoldTaken { name, amount, .. } => format!(
                "¡{name} coge {amount} monedas de la mina! No puede atacar ni defenderse mientras las lleve."
            ),
            Event::MineGoldDropped { name, amount, .. } => {
                format!("{name} suelta {amount} monedas de la mina: desaparecen.")
            }
            Event::ExitRoll {
                faces,
                total,
                success,
            } => {
                let dice = faces
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join("+");
                if *success {
                    format!("La escalera mágica cede ({dice} = {total}): ¡salís de la misión!")
                } else {
                    format!("La escalera mágica no cede ({dice} = {total}): hacen falta 2 o 12.")
                }
            }
            Event::ObjectiveMet => "Objetivo cumplido. ¡Volved a la Escalera!".into(),
            Event::Victory => "¡Misión completada!".into(),
            Event::Defeat => "Todos los héroes han caído. Misión fallida.".into(),
            Event::Info(text) | Event::EffectMessage(text) => text.clone(),
        }
    }
}

pub fn trap_name(kind: TrapType) -> &'static str {
    match kind {
        TrapType::Spear => "lanza",
        TrapType::FallingBlock => "bloque movedizo",
        TrapType::SwingingAxe => "hacha oscilante",
        TrapType::PendulumTrigger => "péndulo cortante",
        TrapType::PendulumArea => "zona del péndulo cortante",
        TrapType::Acid => "ácido",
        TrapType::Pit => "foso",
        TrapType::MovingBlock => "bloque movedizo especial",
        TrapType::Vine => "enredadera",
        TrapType::Stalactite => "estalactita",
        TrapType::WanderingMonster => "monstruo errante",
        TrapType::Quicksand => "arenas movedizas",
        TrapType::Slide => "deslizamiento",
    }
}
