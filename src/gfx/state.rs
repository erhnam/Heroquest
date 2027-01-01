use crate::Action;
use crate::game::Event;
use macroquad::prelude::Color;
use std::collections::{HashMap, HashSet, VecDeque};

/// Ventana modal abierta (bloquea el input del tablero).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Modal {
    #[default]
    None,
    SpellList,
    SpellTarget {
        kind: crate::game::CastKind,
        spell: usize,
    },
    AbilityList,
    AbilityTarget {
        spell: usize,
    },
    /// Luz purificadora: repartir 3 puntos de daño entre enemigos visibles.
    PrayerLight,
    /// Restauración Divina: elegir Cuerpo o Mente para cada héroe afectado.
    PrayerRestore,
    /// Bandeja de dados: el jugador tira y ve caer las caras reales.
    Dice,
    /// Historial de las últimas tiradas.
    DiceHistory,
    Potion,
    Equipment {
        filter: ItemFilter,
    },
    HolyWater,
    Search,
    /// Menú al pulsar una trampa descubierta adyacente: desactivar o saltar.
    TrapChoice {
        dir: crate::game::Direction,
    },
    Jump,
    Disarm,
    OpenDoor,
    CutVines,
    Familiar,
    /// Sin monstruos a la vista: tirar los dados o mover 8 sin tirar.
    MoveChoice,
    Shop {
        item: usize,
        hero_pos: usize,
        filter: ShopFilter,
        selling: bool,
    },
    /// Elfo: elige grupo elemental o hechizos élficos al empezar la misión.
    ElfChoice,
    /// Mago: elige 3 de los 4 grupos elementales.
    MageChoice,
    /// Sacerdote Guerrero: elige 3 Plegarias al empezar la misión.
    PrayerChoice,
    /// Opciones de sesión (mazo, velocidad, contraste).
    Options,
    /// Elaborar con el Estuche de Reactivos y consumir Reactivos (La Luna).
    Alchemy,
    /// Elegir objetivo de un artefacto activado (Vara de Telekinesis, Dedo con Anillo).
    ArtifactTarget {
        kind: ArtifactTargetKind,
    },
    /// Elegir un objeto de la mochila para tirarlo.
    DropItem,
    /// Diario de misión: objetivo, pistas, notas y registro (F4).
    Journal,
    /// Resumen al completar una misión antes de pasar a la tienda.
    MissionSummary,
    /// Ventana de grupo: intercambio de oro y objetos entre héroes.
    Group {
        hero: usize,
        item: usize,
        dest: usize,
        gold_step: u32,
        return_shop: bool,
        drag: Option<GroupDrag>,
    },
    Help,
    Notice,
    /// Carta mostrada (tesoro, hechizo o pergamino); se aplica al pulsar OK.
    Card,
    /// Carta de evento de mazmorra que pide una decisión.
    EventChoice,
    /// Delthrak: elección de siguiente camino de campaña.
    MissionChoice,
    /// Delthrak (Conclusión C): elegir poción de premio.
    RewardPotion,
    GameOver,
    /// Confirmación antes de abandonar la partida o salir del juego.
    ConfirmExit {
        action: PendingExit,
    },
    /// Tutorial breve e interactivo de la primera partida.
    Tutorial {
        step: usize,
    },
}

/// Salida de partida que debe confirmarse antes de abandonar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingExit {
    Menu,
    Missions,
    Quit,
}

/// Aviso breve no bloqueante dibujado sobre la partida.
#[derive(Debug, Clone)]
pub struct Toast {
    pub text: String,
    pub born_at: f64,
    pub until: f64,
    pub danger: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactTargetKind {
    Telekinesis,
    DedoAnillo,
}

/// Reparto pendiente de Luz purificadora en la interfaz gráfica.
#[derive(Debug, Clone)]
pub struct LightPickerState {
    pub spell: usize,
    pub targets: Vec<(crate::entity::EntityId, String)>,
    pub alloc: Vec<u8>,
    pub row: usize,
}

/// Elecciones Cuerpo/Mente pendientes de Restauración Divina.
#[derive(Debug, Clone)]
pub struct RestorePickerState {
    pub spell: usize,
    pub heroes: Vec<(crate::entity::EntityId, String)>,
    /// `true` = Mente, `false` = Cuerpo.
    pub mind: Vec<bool>,
    pub row: usize,
}

/// Esquema de teclas para mover a los héroes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ControlScheme {
    /// Flechas y teclado numérico.
    #[default]
    Both,
    /// Solo flechas.
    Arrows,
    /// Solo teclado numérico.
    Numpad,
}

impl ControlScheme {
    pub fn label(self) -> &'static str {
        match self {
            ControlScheme::Both => "Flechas + numérico",
            ControlScheme::Arrows => "Solo flechas",
            ControlScheme::Numpad => "Solo numérico",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ControlScheme::Both => ControlScheme::Arrows,
            ControlScheme::Arrows => ControlScheme::Numpad,
            ControlScheme::Numpad => ControlScheme::Both,
        }
    }
}

/// Objeto que se está arrastrando en la ventana de grupo. `slot: None`
/// representa oro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupDrag {
    pub from: usize,
    pub slot: Option<crate::game::event::InventorySlot>,
}

/// Filtro de la ficha de personaje (equipo y mochila).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItemFilter {
    #[default]
    All,
    Weapons,
    Armor,
    Potions,
    Scrolls,
    Artifacts,
    Tools,
    Mission,
}

impl ItemFilter {
    pub const ALL: [ItemFilter; 8] = [
        ItemFilter::All,
        ItemFilter::Weapons,
        ItemFilter::Armor,
        ItemFilter::Potions,
        ItemFilter::Scrolls,
        ItemFilter::Artifacts,
        ItemFilter::Tools,
        ItemFilter::Mission,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ItemFilter::All => "Todo",
            ItemFilter::Weapons => "Armas",
            ItemFilter::Armor => "Armaduras",
            ItemFilter::Potions => "Pociones",
            ItemFilter::Scrolls => "Pergaminos",
            ItemFilter::Artifacts => "Artefactos",
            ItemFilter::Tools => "Herramientas",
            ItemFilter::Mission => "Misión",
        }
    }
}

/// Filtro de la tienda entre misiones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShopFilter {
    #[default]
    All,
    Weapons,
    Armor,
    Potions,
    Tools,
    Mercenaries,
}

impl ShopFilter {
    pub const ALL: [ShopFilter; 6] = [
        ShopFilter::All,
        ShopFilter::Weapons,
        ShopFilter::Armor,
        ShopFilter::Potions,
        ShopFilter::Tools,
        ShopFilter::Mercenaries,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ShopFilter::All => "Todo",
            ShopFilter::Weapons => "Armas",
            ShopFilter::Armor => "Armaduras",
            ShopFilter::Potions => "Pociones",
            ShopFilter::Tools => "Herramientas",
            ShopFilter::Mercenaries => "Mercenarios",
        }
    }
}

/// Tirada de movimiento en curso en la ventana de elección.
#[derive(Debug, Clone)]
pub struct MoveTray {
    pub faces: Vec<u8>,
    pub rolling: bool,
    pub land_at: f64,
}

/// Qué significa el próximo click en el tablero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputMode {
    #[default]
    Move,
    Attack,
    Spell(crate::game::CastKind, usize),
    Disarm,
    OpenDoor,
    Jump,
    CutVines,
    Abrojos,
    SmokeBomb,
}

/// Un combatiente mostrado en la cabecera de la bandeja de dados.
#[derive(Debug, Clone)]
pub struct DuelSide {
    pub name: String,
    /// Icono PNG del héroe o monstruo (si existe).
    pub icon: Option<&'static str>,
    /// Vida actual y máxima para la barra de vida.
    pub body: u8,
    pub max_body: u8,
    /// Dados de ataque (atacante) o defensa (defensor) de esta tirada.
    pub dice: u8,
    pub is_hero: bool,
    /// Posición en el tablero (para emparejar hechizos sin dados con su objetivo).
    pub pos: (i32, i32),
}

/// Datos de un enfrentamiento ataque/defensa para dibujar la cabecera
/// con iconos, barras de vida, sangre por daño y X roja si cae.
#[derive(Debug, Clone)]
pub struct DuelInfo {
    pub attacker: DuelSide,
    pub defender: DuelSide,
    pub damage: u8,
    pub killed: bool,
    /// Etiquetas de la fila de dados de cada lado («Ataque»/«Defensa»,
    /// «Lanzador»/«Resistencia»...).
    pub attacker_role: &'static str,
    pub defender_role: &'static str,
}

/// Un lanzamiento pendiente de ver en la bandeja de dados.
#[derive(Debug, Clone)]
pub struct DiceRoll {
    pub title: String,
    /// Pasos enemigos que deben animarse antes de mostrar esta tirada.
    pub after_steps: usize,
    pub faces: Vec<DiceFaceView>,
    /// Segunda fila optativa (defensa bajo el ataque).
    pub faces2: Vec<DiceFaceView>,
    /// Número de casillas de la segunda fila aunque no se hayan tirado dados
    /// (p. ej. ataque fallido: la defensa no se tira, pero la fila se muestra
    /// para no delatar el resultado antes de pulsar ¡TIRAR!).
    pub faces2_slots: usize,
    pub result: String,
    /// Si es un ataque, datos para la cabecera visual de enfrentamiento.
    pub duel: Option<DuelInfo>,
}

/// Cara visible en la bandeja: dado de combate o dado rojo de movimiento.
#[derive(Debug, Clone, Copy)]
pub enum DiceFaceView {
    Combat(crate::dice::DiceFace),
    Red(u8),
}

impl DiceFaceView {
    pub fn png(&self) -> Option<&'static str> {
        match *self {
            DiceFaceView::Combat(f) => Some(crate::gfx::assets::combat_die(f)),
            DiceFaceView::Red(v) => crate::gfx::assets::red_die(v),
        }
    }
}

/// Un paso enemigo por animar en el tablero.
#[derive(Debug, Clone, Copy)]
pub struct EnemyStep {
    pub id: crate::entity::EntityId,
    pub from: (i32, i32),
    pub to: (i32, i32),
}

/// Deslizamiento de un monstruo entre dos casillas.
#[derive(Debug, Clone, Copy)]
pub struct EnemyAnim {
    pub id: crate::entity::EntityId,
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub t0: f64,
    pub dur: f32,
}

pub struct Anim {
    pub cell: (i32, i32),
    pub ttl: f32,
    pub color: Color,
}

/// Haz de hechizo entre lanzador y objetivo.
pub struct SpellFx {
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub color: Color,
    pub t0: f64,
    pub dur: f32,
}

/// Suavizado de entrada y salida para deslizamientos de movimiento.
pub fn ease_in_out(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Actualiza la memoria `seen` y los instantes de primer revelado. Devuelve
/// `true` si cambió algo. Se reinicia si cambian las dimensiones del mapa.
pub fn sync_seen_grid(
    seen: &mut Vec<Vec<bool>>,
    revealed_at: &mut Vec<Vec<f64>>,
    visible: &[Vec<bool>],
    now: f64,
    fade: bool,
) -> bool {
    let h = visible.len();
    let w = visible.first().map(Vec::len).unwrap_or(0);
    if seen.len() != h || seen.first().map(Vec::len) != Some(w) {
        *seen = vec![vec![false; w]; h];
        *revealed_at = vec![vec![0.0; w]; h];
    } else if revealed_at.len() != h || revealed_at.first().map(Vec::len) != Some(w) {
        *revealed_at = vec![vec![0.0; w]; h];
    }
    let mut changed = false;
    for y in 0..h {
        for x in 0..w {
            if visible[y].get(x).copied().unwrap_or(false) && !seen[y][x] {
                seen[y][x] = true;
                revealed_at[y][x] = if fade { now } else { 0.0 };
                changed = true;
            }
        }
    }
    changed
}

/// Avance de la barra de vida «fantasma»: al bajar la vida se queda un
/// instante en el valor anterior y se vacía suavemente hacia el nuevo.
pub fn step_hp_ghost(previous: Option<f32>, target: f32, reduce_motion: bool, dt: f32) -> f32 {
    let target = target.clamp(0.0, 1.0);
    let Some(prev) = previous else {
        return target;
    };
    if reduce_motion || prev <= target {
        return target;
    }
    (prev - dt * 0.75).max(target)
}

/// Progreso 0..1 de una animación de duración fija desde `start`.
pub fn anim_progress(now: f64, start: f64, duration: f64) -> f32 {
    if duration <= 0.0 {
        return 1.0;
    }
    ((now - start) / duration).clamp(0.0, 1.0) as f32
}

/// Instantánea para deshacer la última acción del jugador (Z).
pub struct UndoEntry {
    pub data: crate::game::SaveData,
    pub log_view: Vec<String>,
}

pub struct UiState {
    pub cursor: (i32, i32),
    pub hover: Option<(i32, i32)>,
    /// Entidad cuya ficha queda fijada al hacer clic (inspección).
    pub inspect: Option<crate::entity::EntityId>,
    /// Pila de acciones deshacibles (última al final).
    pub undo_stack: Vec<UndoEntry>,
    /// Pestaña del diario (0 Objetivo, 1 Pistas, 2 Notas, 3 Registro).
    pub journal_tab: usize,
    /// Pistas de Mentor reveladas en la misión actual.
    pub hints_revealed: usize,
    /// Notas largas descubiertas en la misión (búsquedas, notas de sala).
    pub journal_notes: Vec<String>,
    pub mode: InputMode,
    pub modal: Modal,
    pub pending: VecDeque<Action>,
    pub anims: Vec<Anim>,
    pub status: String,
    /// Registro simplificado propio (el del motor es demasiado verboso).
    pub log_view: Vec<String>,
    /// Arrastre de movimiento en curso: casillas del camino (la primera es
    /// la del héroe). Al soltar se convierten en pasos.
    pub drag_path: Vec<(i32, i32)>,
    /// Pasos arrastrados pendientes de la tirada: al soltar el camino con
    /// la tirada sin hacer, primero sale la bandeja y al darle a OK el
    /// héroe anda el camino.
    pub pending_drag: Vec<Action>,
    /// Movimientos enemigos por animar (uno por vez, con deslizamiento).
    pub enemy_queue: VecDeque<EnemyStep>,
    /// Deslizamiento enemigo en curso.
    pub enemy_anim: Option<EnemyAnim>,
    /// Pequeña pausa antes de pasar al siguiente monstruo de la cola.
    pub enemy_gap_until: f64,
    /// Pasos de héroes por animar (uno por vez, con deslizamiento).
    pub hero_queue: VecDeque<EnemyStep>,
    /// Deslizamiento de héroe en curso.
    pub hero_anim: Option<EnemyAnim>,
    /// Avisos importantes pendientes de aceptar con OK.
    pub notices: VecDeque<String>,
    /// Texto del aviso que corresponde a un mensaje de efecto pausado: al
    /// cerrarlo con OK/Enter se reanuda el efecto.
    pub effect_notice_text: Option<String>,
    /// Zoom y desplazamiento del mapa durante la partida (como en el editor).
    pub map_zoom: f32,
    pub map_pan: (f32, f32),
    pub map_pan_drag_last: Option<(f32, f32)>,
    /// Enemigos derrotados que siguen dibujados hasta ver la tirada:
    /// (id, x, y, raza, clase).
    pub dead_ghosts: Vec<(crate::entity::EntityId, i32, i32, String, String)>,
    /// Pasos enemigos ya animados en la fase actual.
    pub enemy_steps_done: usize,
    /// F2 activado: mapa revelado (al activarlo se recarga la misión).
    pub debug_revealed: bool,
    /// Índice de misión ya presentado (para mostrar su introducción).
    pub last_mission: Option<usize>,
    /// Coordenadas de depuración visibles en cada casilla (F2).
    pub debug_coords: bool,
    /// El jugador pidió volver al menú principal (botón Menú / F10).
    pub want_menu: bool,
    /// El jugador pidió abandonar la misión y volver al listado de misiones.
    pub want_missions: bool,
    /// El jugador pulsó deshacer; lo aplica game_frame.
    pub want_undo: bool,
    /// Evita que la misma pulsación que abre un modal lo cierre en el acto.
    pub modal_guard_until: f64,
    /// Salida pendiente confirmada desde un modal (menú, misiones o salir).
    pub pending_exit: Option<PendingExit>,
    /// Tutorial interactivo pendiente de mostrar al empezar la primera partida.
    pub tutorial_pending: bool,
    /// El jugador pidió reintentar desde la pantalla de fin de partida.
    pub pending_restart: bool,
    /// Desplazamiento propio de los modales de gestión.
    pub options_scroll: usize,
    pub shop_scroll: usize,
    pub sheet_scroll: usize,
    pub journal_scroll: usize,
    /// Avisos breves no bloqueantes (esquina inferior), con caducidad.
    pub toasts: Vec<Toast>,
    /// Fila seleccionada en el modal de lista actual.
    pub modal_index: usize,
    /// Primera fila visible del modal de lista.
    pub modal_scroll: usize,
    /// Sacerdote que está eligiendo plegarias y casillas marcadas.
    pub prayer_hero: Option<crate::entity::EntityId>,
    pub prayer_selection: Vec<usize>,
    /// Grupos elementales marcados por el Mago.
    pub mage_selection: Vec<usize>,
    /// Estado de reparto de Luz purificadora.
    pub light_picker: Option<LightPickerState>,
    /// Estado de elección de Restauración Divina.
    pub restore_picker: Option<RestorePickerState>,
    /// Opciones de accesibilidad/velocidad.
    pub enemy_anim_dur: f32,
    /// Duración configurable de la animación de la bandeja de dados (~0.9 s).
    pub dice_roll_duration: f64,
    pub high_contrast: bool,
    pub font_scale: f32,
    pub colorblind: bool,
    pub reduce_motion: bool,
    pub control_scheme: ControlScheme,
    pub volume: f32,
    pub muted: bool,
    pub music: bool,
    /// Regla casera: permitir atravesar muebles.
    pub intangible_furniture: bool,
    pub options_index: usize,
    pub spell_fx: Vec<SpellFx>,
    /// Efectos tipados derivados de eventos (texto flotante, impactos...).
    pub fx: Vec<super::fx::Fx>,
    /// No abrir la bandeja de dados antes de esta hora: deja ver el haz de
    /// hechizo antes de que el resultado tape el tablero.
    pub dice_gate_until: f64,
    /// Tirada de movimiento en curso (ventana de elección).
    pub move_tray: Option<MoveTray>,
    /// Tiradas pendientes de ver en la bandeja (el jugador las tira).
    pub dice_queue: VecDeque<DiceRoll>,
    /// Últimas tiradas vistas, para consultarlas con F7.
    pub dice_history: Vec<DiceRoll>,
    /// La tirada actual ya rueda (esperando a que caiga).
    pub dice_rolling: bool,
    pub dice_land_at: f64,
    /// Eventos con log/flash diferidos hasta ver los dados.
    pub pending_commit: Vec<Event>,
    /// El lote de `pending_commit` viene de resolver una carta ya mostrada:
    /// no debe abrir avisos modales duplicados.
    pub pending_commit_silent: bool,
    /// Foto visual del mapa anterior a la acción cuyas tiradas están en
    /// pantalla: evita descubrir trampas o cambios antes de tirar/aceptar.
    pub pending_map: Option<crate::map::Map>,
    /// Momento de apertura del modal actual (para fade/escala de 120 ms).
    pub modal_opened_at: f64,
    anim_modal: Modal,
    /// Texto de estado anterior y momento del cambio (crossfade de la placa).
    pub status_prev: String,
    pub status_changed_at: f64,
    anim_status: String,
    /// Última dirección horizontal de paso por entidad (`true` = izquierda).
    pub facing_left: HashSet<crate::entity::EntityId>,
    /// Momento de aterrizaje del último paso (squash breve de la ficha).
    pub step_landed_at: HashMap<crate::entity::EntityId, f64>,
    /// Vida mostrada con retardo («fantasma») por entidad, en ratio 0..1.
    pub hp_ghost: HashMap<crate::entity::EntityId, f32>,
    /// Memoria visual de casillas ya vistas (niebla con memoria).
    pub seen: Vec<Vec<bool>>,
    /// Momento en que cada casilla se reveló por primera vez (fade breve).
    pub revealed_at: Vec<Vec<f64>>,
    seen_pending: bool,
    last_hero: Option<crate::entity::EntityId>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            cursor: (0, 0),
            hover: None,
            inspect: None,
            undo_stack: Vec::new(),
            journal_tab: 0,
            hints_revealed: 0,
            journal_notes: Vec::new(),
            mode: InputMode::Move,
            modal: Modal::None,
            pending: VecDeque::new(),
            anims: Vec::new(),
            status: "C: hechizos | H: habilidades | F1: ayuda.".to_string(),
            log_view: vec!["La aventura comienza...".to_string()],
            notices: VecDeque::new(),
            effect_notice_text: None,
            map_zoom: 1.0,
            map_pan: (0.0, 0.0),
            map_pan_drag_last: None,
            dead_ghosts: Vec::new(),
            want_menu: false,
            want_missions: false,
            want_undo: false,
            last_mission: None,
            enemy_steps_done: 0,
            debug_revealed: false,
            debug_coords: false,
            modal_guard_until: 0.0,
            pending_exit: None,
            tutorial_pending: false,
            pending_restart: false,
            options_scroll: 0,
            shop_scroll: 0,
            sheet_scroll: 0,
            journal_scroll: 0,
            toasts: Vec::new(),
            modal_index: 0,
            modal_scroll: 0,
            prayer_hero: None,
            prayer_selection: Vec::new(),
            mage_selection: Vec::new(),
            light_picker: None,
            restore_picker: None,
            enemy_anim_dur: 0.28,
            dice_roll_duration: 0.9,
            high_contrast: false,
            font_scale: 1.0,
            colorblind: false,
            reduce_motion: false,
            control_scheme: ControlScheme::Both,
            volume: 0.6,
            muted: false,
            music: true,
            intangible_furniture: false,
            options_index: 0,
            spell_fx: Vec::new(),
            fx: Vec::new(),
            dice_gate_until: 0.0,
            pending_drag: Vec::new(),
            enemy_queue: VecDeque::new(),
            enemy_anim: None,
            enemy_gap_until: 0.0,
            hero_queue: VecDeque::new(),
            hero_anim: None,
            drag_path: Vec::new(),
            move_tray: None,
            dice_queue: VecDeque::new(),
            dice_history: Vec::new(),
            dice_rolling: false,
            dice_land_at: 0.0,
            pending_commit: Vec::new(),
            pending_commit_silent: false,
            pending_map: None,
            modal_opened_at: 0.0,
            anim_modal: Modal::None,
            status_prev: String::new(),
            status_changed_at: 0.0,
            anim_status: "C: hechizos | H: habilidades | F1: ayuda.".to_string(),
            facing_left: HashSet::new(),
            step_landed_at: HashMap::new(),
            hp_ghost: HashMap::new(),
            seen: Vec::new(),
            revealed_at: Vec::new(),
            seen_pending: false,
            last_hero: None,
        }
    }
}

impl UiState {
    pub fn push(&mut self, action: Action) {
        // El arrastre puede soltar hasta 12 pasos de golpe.
        if self.pending.len() < 16 {
            self.pending.push_back(action);
        }
    }

    pub fn close_modal(&mut self) {
        self.modal = Modal::None;
        self.pending_map = None;
        self.mode = InputMode::Move;
        self.drag_path.clear();
        self.pending_drag.clear();
        self.modal_index = 0;
        self.modal_scroll = 0;
        self.options_scroll = 0;
        self.shop_scroll = 0;
        self.sheet_scroll = 0;
        self.journal_scroll = 0;
        self.light_picker = None;
        self.restore_picker = None;
    }

    /// Añade una nota al diario de misión (sin duplicados).
    pub fn add_journal_note(&mut self, text: String) {
        let text = text.trim().to_string();
        if text.is_empty() || self.journal_notes.contains(&text) {
            return;
        }
        self.journal_notes.push(text);
        if self.journal_notes.len() > 60 {
            self.journal_notes.remove(0);
        }
    }

    /// Hay deslizamientos enemigos por ver (bloquean el input).
    pub fn enemy_busy(&self) -> bool {
        self.enemy_anim.is_some() || !self.enemy_queue.is_empty()
    }

    /// Hay deslizamientos de héroes por ver.
    pub fn hero_busy(&self) -> bool {
        self.hero_anim.is_some() || !self.hero_queue.is_empty()
    }

    /// Avanza la cola de pasos de héroes con la misma cadencia que Zargon.
    pub fn tick_hero(&mut self, now: f64) {
        // El movimiento del héroe se muestra después de ver y aceptar las
        // tiradas (p. ej. el salto de una trampa): nunca antes de los dados.
        if self.modal != Modal::None || !self.dice_queue.is_empty() {
            return;
        }
        let dur = if self.reduce_motion {
            0.0
        } else {
            (self.enemy_anim_dur * 0.40).clamp(0.07, 0.12)
        };
        if let Some(anim) = self.hero_anim
            && (now - anim.t0) as f32 >= anim.dur
        {
            self.anims.push(Anim {
                cell: anim.to,
                ttl: 0.35,
                color: Color::new(0.45, 0.80, 1.0, 0.85),
            });
            self.step_landed_at.insert(anim.id, now);
            self.hero_anim = None;
        }
        if self.hero_anim.is_none() {
            while let Some(step) = self.hero_queue.pop_front() {
                if step.from != step.to {
                    self.remember_facing(step.id, step.from, step.to);
                    self.hero_anim = Some(EnemyAnim {
                        id: step.id,
                        from: step.from,
                        to: step.to,
                        t0: now,
                        dur,
                    });
                    break;
                }
            }
        }
    }

    /// Avanza la cola de monstruos: uno se desliza cada 0,28 s y al llegar
    /// deja un destello rojo.
    pub fn tick_enemy(&mut self, now: f64) {
        // No movemos monstruos mientras el jugador está viendo dados o un modal.
        if self.modal != Modal::None {
            return;
        }
        let dur = if self.reduce_motion {
            0.0
        } else {
            self.enemy_anim_dur
        };
        if let Some(anim) = self.enemy_anim
            && (now - anim.t0) as f32 >= anim.dur
        {
            self.anims.push(Anim {
                cell: anim.to,
                ttl: 0.8,
                color: if self.colorblind {
                    Color::new(1.0, 0.55, 0.10, 1.0)
                } else {
                    Color::new(1.0, 0.25, 0.20, 1.0)
                },
            });
            self.step_landed_at.insert(anim.id, now);
            let next_is_other = self
                .enemy_queue
                .front()
                .is_some_and(|step| step.id != anim.id);
            if next_is_other && !self.reduce_motion && self.enemy_anim_dur >= 0.2 {
                self.enemy_gap_until = now + 0.12;
            }
            self.enemy_anim = None;
            self.enemy_steps_done += 1;
            // Si ya se han dado los pasos previos de la tirada pendiente, no
            // arrancar movimientos posteriores (p. ej. la retirada tras atacar)
            // hasta que el jugador vea y confirme los dados.
            if self
                .dice_queue
                .front()
                .is_some_and(|roll| roll.after_steps <= self.enemy_steps_done)
            {
                return;
            }
        }
        if self.enemy_anim.is_none() {
            if now < self.enemy_gap_until {
                return;
            }
            while let Some(step) = self.enemy_queue.pop_front() {
                if step.from == step.to {
                    self.enemy_steps_done += 1;
                    continue;
                }
                self.remember_facing(step.id, step.from, step.to);
                self.enemy_anim = Some(EnemyAnim {
                    id: step.id,
                    from: step.from,
                    to: step.to,
                    t0: now,
                    dur,
                });
                break;
            }
        }
    }

    /// Muestra un aviso breve no bloqueante (se limpia solo).
    pub fn toast(&mut self, text: impl Into<String>, danger: bool) {
        let text = text.into();
        if text.trim().is_empty() {
            return;
        }
        let now = macroquad::time::get_time();
        if let Some(last) = self.toasts.last_mut()
            && last.text == text
            && last.until > now
        {
            last.until = now + 3.2;
            return;
        }
        self.toasts.push(Toast {
            text,
            born_at: now,
            until: now + 3.2,
            danger,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn tick_toasts(&mut self) {
        let now = macroquad::time::get_time();
        self.toasts.retain(|t| t.until > now);
    }

    pub fn push_log(&mut self, line: String) {
        if let Some(last) = self.log_view.last()
            && last == &line
        {
            return;
        }
        self.log_view.push(line);
        if self.log_view.len() > 60 {
            let excess = self.log_view.len() - 60;
            self.log_view.drain(0..excess);
        }
    }

    pub fn tick_anims(&mut self, dt: f32) {
        let now = macroquad::time::get_time();
        self.spell_fx.retain(|fx| now - fx.t0 < fx.dur as f64);
        self.fx.retain(|fx| now - fx.t0 < fx.dur as f64);
        if self.fx.len() > super::fx::MAX_FX {
            let excess = self.fx.len() - super::fx::MAX_FX;
            self.fx.drain(0..excess);
        }
        for anim in &mut self.anims {
            anim.ttl -= dt;
        }
        self.anims.retain(|a| a.ttl > 0.0);
        if self.anims.len() > 64 {
            let excess = self.anims.len() - 64;
            self.anims.drain(0..excess);
        }
    }

    fn remember_facing(&mut self, id: crate::entity::EntityId, from: (i32, i32), to: (i32, i32)) {
        if to.0 < from.0 {
            self.facing_left.insert(id);
        } else if to.0 > from.0 {
            self.facing_left.remove(&id);
        }
    }

    /// Monstruo activo de Zargon: el que se desliza, el siguiente en cola o
    /// el que está embistiendo. Solo presentacional.
    pub fn active_enemy_id(&self, now: f64) -> Option<crate::entity::EntityId> {
        self.enemy_anim
            .map(|a| a.id)
            .or_else(|| self.enemy_queue.front().map(|s| s.id))
            .or_else(|| super::fx::lunge_attacker(self, now))
    }

    /// Borra la memoria visual ligada a una partida (carga, deshacer, F2...).
    pub fn clear_visual_memory(&mut self) {
        self.facing_left.clear();
        self.step_landed_at.clear();
        self.hp_ghost.clear();
        self.fx.clear();
        self.enemy_gap_until = 0.0;
        self.seen.clear();
        self.revealed_at.clear();
        self.seen_pending = false;
        self.status_prev.clear();
        self.status_changed_at = 0.0;
        self.status_last_sync();
    }

    fn status_last_sync(&mut self) {
        self.anim_status = self.status.clone();
    }

    /// Sincroniza el reloj de UI con cambios de modal/estado y avanza la barra
    /// de vida fantasma (sin tocar nunca el estado de reglas).
    pub fn sync_ui_animations(&mut self, game: &crate::game::GameState, now: f64, dt: f32) {
        if self.modal != self.anim_modal {
            self.anim_modal = self.modal;
            self.modal_opened_at = now;
        }
        if self.status != self.anim_status {
            self.status_prev = std::mem::replace(&mut self.anim_status, self.status.clone());
            self.status_changed_at = now;
        }
        let reduce = self.reduce_motion;
        // Niebla con memoria: usa la foto pendiente si existe para no
        // adelantar casillas antes de confirmar la tirada; al cambiarla se
        // reinicia el fade de revelado (invalidación de pending_map).
        let pending_now = self.pending_map.is_some();
        if pending_now != self.seen_pending {
            self.seen_pending = pending_now;
            for row in &mut self.revealed_at {
                row.fill(0.0);
            }
        }
        if let Some(pm) = &self.pending_map {
            sync_seen_grid(
                &mut self.seen,
                &mut self.revealed_at,
                &pm.visible,
                now,
                !reduce,
            );
        } else {
            sync_seen_grid(
                &mut self.seen,
                &mut self.revealed_at,
                &game.board.map.visible,
                now,
                !reduce,
            );
        }
        let mut seen: HashSet<crate::entity::EntityId> = HashSet::new();
        for entity in &game.board.entities {
            if entity.is_npc() {
                continue;
            }
            let target = if entity.vitality.max_body > 0 {
                entity.vitality.body as f32 / entity.vitality.max_body as f32
            } else {
                0.0
            };
            let shown = step_hp_ghost(self.hp_ghost.get(&entity.id).copied(), target, reduce, dt);
            self.hp_ghost.insert(entity.id, shown);
            seen.insert(entity.id);
        }
        self.hp_ghost.retain(|id, _| seen.contains(id));
        // Pasos con aterrizaje antiguo: no hace falta conservarlos más tiempo.
        self.step_landed_at.retain(|_, t| now - *t < 1.0);
    }

    /// El cursor sigue al héroe cuando cambia el turno.
    pub fn snap_to_hero(&mut self, game: &crate::game::GameState) {
        let current = game.current_hero_id();
        if current != self.last_hero {
            self.last_hero = current;
            if let Some(hero) = game.current_hero() {
                self.cursor = (hero.position.x, hero.position.y);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enemy_post_attack_move_waits_for_dice_after_pre_move() {
        let mut ui = UiState::default();
        ui.enemy_queue.push_back(EnemyStep {
            id: crate::entity::EntityId(1),
            from: (2, 2),
            to: (3, 2),
        });
        ui.enemy_queue.push_back(EnemyStep {
            id: crate::entity::EntityId(1),
            from: (3, 2),
            to: (4, 3),
        });
        ui.dice_queue.push_back(DiceRoll {
            after_steps: 1,
            title: "Ataque".into(),
            faces: Vec::new(),
            faces2: Vec::new(),
            faces2_slots: 0,
            result: String::new(),
            duel: None,
        });
        ui.tick_enemy(0.0);
        assert!(
            ui.enemy_anim.is_some(),
            "debe animar el paso previo al ataque"
        );
        ui.tick_enemy(1.0);
        assert_eq!(ui.enemy_steps_done, 1);
        assert!(
            ui.enemy_anim.is_none(),
            "el paso posterior al ataque no debe empezar antes de los dados"
        );
        assert_eq!(ui.enemy_queue.len(), 1, "la retirada sigue esperando");
    }

    #[test]
    fn enemy_steps_pause_briefly_between_monsters() {
        let mut ui = UiState {
            enemy_anim_dur: 0.28,
            ..Default::default()
        };
        ui.enemy_queue.push_back(EnemyStep {
            id: crate::entity::EntityId(1),
            from: (1, 1),
            to: (2, 1),
        });
        ui.enemy_queue.push_back(EnemyStep {
            id: crate::entity::EntityId(2),
            from: (5, 5),
            to: (6, 5),
        });
        ui.tick_enemy(10.0);
        assert_eq!(
            ui.enemy_anim.map(|a| a.id),
            Some(crate::entity::EntityId(1))
        );
        // Termina el primer monstruo: no arranca el segundo en el mismo tick.
        ui.tick_enemy(10.3);
        assert!(ui.enemy_anim.is_none());
        assert!(ui.enemy_busy(), "la cola sigue pendiente");
        // Antes de la pausa sigue esperando.
        ui.tick_enemy(10.35);
        assert!(ui.enemy_anim.is_none());
        // Pasada la pausa arranca el segundo.
        ui.tick_enemy(10.45);
        assert_eq!(
            ui.enemy_anim.map(|a| a.id),
            Some(crate::entity::EntityId(2))
        );
        // Con fast_zargon (animación corta) no hay pausa.
        let mut fast = UiState {
            enemy_anim_dur: 0.10,
            ..Default::default()
        };
        fast.enemy_queue.push_back(EnemyStep {
            id: crate::entity::EntityId(1),
            from: (1, 1),
            to: (2, 1),
        });
        fast.enemy_queue.push_back(EnemyStep {
            id: crate::entity::EntityId(2),
            from: (5, 5),
            to: (6, 5),
        });
        fast.tick_enemy(10.0);
        fast.tick_enemy(10.11);
        assert_eq!(
            fast.enemy_anim.map(|a| a.id),
            Some(crate::entity::EntityId(2))
        );
    }

    #[test]
    fn seen_memory_persists_and_resets_on_dimension_change() {
        let mut seen = Vec::new();
        let mut at = Vec::new();
        let vis1 = vec![vec![true, false], vec![false, true]];
        assert!(sync_seen_grid(&mut seen, &mut at, &vis1, 5.0, true));
        assert!(seen[0][0] && seen[1][1] && !seen[0][1]);
        assert_eq!(at[0][0], 5.0);
        // Ocultar una casilla no borra la memoria.
        let vis2 = vec![vec![false, false], vec![false, true]];
        assert!(!sync_seen_grid(&mut seen, &mut at, &vis2, 6.0, true));
        assert!(seen[0][0], "la casilla recordada sigue en penumbra");
        // Un mapa de otro tamaño invalida la memoria y el fade.
        let vis3 = vec![vec![true; 3]; 3];
        assert!(sync_seen_grid(&mut seen, &mut at, &vis3, 7.0, true));
        assert_eq!(seen.len(), 3);
        assert_eq!(at[2][2], 7.0);
        assert!(!seen.iter().flatten().any(|s| !s));
        // Con reduce_motion el revelado no guarda instante de fade.
        let mut seen2 = Vec::new();
        let mut at2 = Vec::new();
        sync_seen_grid(&mut seen2, &mut at2, &vis1, 8.0, false);
        assert_eq!(at2[0][0], 0.0);
    }

    #[test]
    fn hp_ghost_drains_and_respects_reduce_motion() {
        assert_eq!(step_hp_ghost(None, 0.5, false, 0.1), 0.5);
        let g = step_hp_ghost(Some(1.0), 0.25, false, 0.5);
        assert!((g - 0.625).abs() < 1e-6);
        assert_eq!(step_hp_ghost(Some(1.0), 0.25, true, 0.5), 0.25);
        // Al curar (objetivo mayor) el fantasma sube de inmediato.
        assert_eq!(step_hp_ghost(Some(0.4), 0.8, false, 0.1), 0.8);
    }

    #[test]
    fn anim_progress_clamps_and_handles_zero_duration() {
        assert_eq!(anim_progress(5.0, 5.0, 0.0), 1.0);
        assert_eq!(anim_progress(5.0, 5.0, 1.0), 0.0);
        assert_eq!(anim_progress(5.5, 5.0, 1.0), 0.5);
        assert_eq!(anim_progress(9.0, 5.0, 1.0), 1.0);
    }

    #[test]
    fn hero_movement_waits_until_dice_are_seen() {
        let mut ui = UiState::default();
        ui.hero_queue.push_back(EnemyStep {
            id: crate::entity::EntityId(1),
            from: (0, 0),
            to: (2, 0),
        });

        // Con la bandeja de dados abierta el héroe sigue en su casilla de origen.
        ui.modal = Modal::Dice;
        ui.tick_hero(10.0);
        assert!(ui.hero_anim.is_none());
        assert_eq!(ui.hero_queue.len(), 1);

        // Aunque el modal aún no se haya abierto, una tirada pendiente bloquea
        // la animación para que no se adelante a los dados.
        ui.modal = Modal::None;
        ui.dice_queue.push_back(DiceRoll {
            title: "Salto de Bárbaro".to_string(),
            after_steps: 0,
            faces: vec![DiceFaceView::Combat(crate::dice::DiceFace::WhiteShield)],
            faces2: Vec::new(),
            faces2_slots: 0,
            result: "¡Salta la trampa!".to_string(),
            duel: None,
        });
        ui.tick_hero(10.0);
        assert!(ui.hero_anim.is_none());
        assert_eq!(ui.hero_queue.len(), 1);

        // Tras cerrar las tiradas se anima el salto.
        ui.dice_queue.clear();
        ui.tick_hero(10.0);
        let anim = ui.hero_anim.expect("animación de salto");
        assert_eq!((anim.from, anim.to), ((0, 0), (2, 0)));
        assert!(ui.hero_queue.is_empty());
    }
}
