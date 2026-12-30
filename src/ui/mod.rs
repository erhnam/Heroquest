use std::io;
use std::time::Duration;

use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor;
use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyCode, KeyEvent, KeyEventKind};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use ratatui::{Frame, Terminal};

use crate::entity::{Entity, EntityId, EntityType};
use crate::game::{Action, Direction as MoveDirection, EventTone, GameState, Phase};
use crate::map::{Tile, TrapType};

pub fn run() -> Result<(), String> {
    loop {
        let action = text_menu()?;
        match action {
            MenuAction::Quit => return Ok(()),
            MenuAction::Campaign(classes) => {
                let game = if classes.is_empty() {
                    GameState::new()
                } else {
                    GameState::campaign_with_heroes(&classes)
                }?;
                run_game(game)?;
            }
            MenuAction::BaseCampaign(classes) => {
                let game = if classes.is_empty() {
                    GameState::new_base()
                } else {
                    GameState::base_campaign_with_heroes(&classes)
                }?;
                run_game(game)?;
            }
            MenuAction::Mission(path, classes) => {
                let game = if crate::game::profile::is_custom_mission_path(&path) {
                    let pool = choose_card_pool_tui()?;
                    GameState::single_mission_with_heroes_and_pool(&path, &classes, pool)?
                } else if classes.is_empty() {
                    GameState::single_mission(&path)?
                } else {
                    GameState::single_mission_with_heroes(&path, &classes)?
                };
                run_game(game)?;
            }
            MenuAction::Load => match GameState::load_from("savegame.json") {
                Ok(game) => run_game(game)?,
                Err(err) => {
                    println!("No se pudo cargar: {err}");
                    pause();
                }
            },
            MenuAction::Create => {
                if let Err(err) = create_mission_flow() {
                    println!("{err}");
                    pause();
                }
            }
        }
    }
}

enum MenuAction {
    Quit,
    Campaign(Vec<String>),
    BaseCampaign(Vec<String>),
    Mission(String, Vec<String>),
    Load,
    Create,
}

fn pause() {
    println!("Pulsa Enter para continuar...");
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
}

fn read_line_trimmed(prompt: &str) -> String {
    use std::io::Write;
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    line.trim().to_string()
}

fn collect_maps() -> Vec<String> {
    let mut maps = Vec::new();
    for dir in [
        std::path::PathBuf::from("maps"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("maps"),
    ] {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir()
                    && path.file_name().and_then(|n| n.to_str()) == Some("base")
                    && let Ok(sub) = std::fs::read_dir(&path)
                {
                    for entry in sub.flatten() {
                        let spath = entry.path();
                        if spath.extension().and_then(|e| e.to_str()) == Some("txt")
                            && let Some(name) = spath.file_name().and_then(|n| n.to_str())
                            && crate::map::campaign::mission_number_from_name(name) > 0
                        {
                            let rel = format!("maps/base/{name}");
                            if !maps.contains(&rel) {
                                maps.push(rel);
                            }
                        }
                    }
                }
                if path.extension().and_then(|e| e.to_str()) == Some("txt")
                    && let Some(name) = path.file_name().and_then(|n| n.to_str())
                {
                    let rel = format!("maps/{name}");
                    if !maps.contains(&rel) {
                        maps.push(rel);
                    }
                }
            }
        }
    }
    maps.sort();
    maps
}

/// Menú principal en texto: modo, misión, héroes (1-4), cargar y crear.
fn text_menu() -> Result<MenuAction, String> {
    println!("\n===== HEROQUEST =====");
    println!("1) Campaña (3 misiones)");
    println!("2) Campaña base (14 misiones)");
    let maps = collect_maps();
    for (i, path) in maps.iter().enumerate() {
        println!("{}) Misión: {path}", i + 3);
    }
    let mut next = maps.len() + 3;
    let load_index;
    if std::path::Path::new("savegame.json").exists() {
        println!("{next}) Cargar partida");
        load_index = Some(next);
        next += 1;
    } else {
        load_index = None;
    }
    println!("{next}) Editor de Misiones (plantilla + editor)");
    let create_index = next;
    next += 1;
    println!("{next}) Salir");
    let quit_index = next;

    let choice: usize = read_line_trimmed("Elige: ")
        .parse()
        .map_err(|_| "Opción no válida.".to_string())?;
    if choice == 1 {
        let classes = choose_heroes()?;
        return Ok(MenuAction::Campaign(classes));
    }
    if choice == 2 {
        let classes = choose_heroes()?;
        return Ok(MenuAction::BaseCampaign(classes));
    }
    if choice >= 3 && choice < 3 + maps.len() {
        let path = maps[choice - 3].clone();
        let classes = choose_heroes()?;
        return Ok(MenuAction::Mission(path, classes));
    }
    if Some(choice) == load_index {
        return Ok(MenuAction::Load);
    }
    if choice == create_index {
        return Ok(MenuAction::Create);
    }
    if choice == quit_index {
        return Ok(MenuAction::Quit);
    }
    Err("Opción no válida.".to_string())
}

/// Elegir entre 1 y 4 héroes (sin duplicados) por números de catálogo.
fn choose_heroes() -> Result<Vec<String>, String> {
    use crate::entity::hero::HERO_ARCHETYPES;
    println!("\nElige de 1 a 4 héroes (números separados por comas, ej. 1,3,4):");
    for (i, arch) in HERO_ARCHETYPES.iter().enumerate() {
        println!(
            "  {}) {} (Cuerpo {}/Mente {}, Def {}) — {}",
            i + 1,
            arch.display,
            arch.body,
            arch.mind,
            arch.defense,
            arch.special
        );
    }
    let line = read_line_trimmed("Héroes (vacío = los 4 clásicos): ");
    if line.trim().is_empty() {
        return Ok(vec![]);
    }
    let mut classes = Vec::new();
    for part in line.split([',', ' ']) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let n: usize = part
            .parse()
            .map_err(|_| format!("Número inválido: '{part}'."))?;
        if n < 1 || n > HERO_ARCHETYPES.len() {
            return Err(format!("Número fuera de rango: {n}."));
        }
        let class = HERO_ARCHETYPES[n - 1].class.to_string();
        if classes.contains(&class) {
            return Err(format!("Héroe duplicado: {class}."));
        }
        classes.push(class);
    }
    if classes.is_empty() || classes.len() > 4 {
        return Err("Debes elegir entre 1 y 4 héroes.".to_string());
    }
    Ok(classes)
}

/// Crear misión en TUI: plantilla editable con $EDITOR y carga al volver.
fn create_mission_flow() -> Result<(), String> {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = format!("maps/custom_{ts}.txt");
    let template = "# Misión personalizada (edítala y guarda)\n\
        # Leyenda: # muro, . suelo, D puerta cerrada, S secreta,\n\
        #   ^ lanza, @ bloque, ! hacha, = cuchilla, ~ ácido, P foso, < escalera\n\
        \n\
        [TILES]\n\
        ##########\n\
        #<1  #22#\n\
        #11  D22#\n\
        #11  #22#\n\
        ##########\n\
        \n\
        [ENTITIES]\n\
        # Héroes: los eliges al jugar; aquí van posiciones de ejemplo.\n\
        Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
        Hero, 2, 1, 1, Dwarf, Dwarf, short_sword\n\
        # Enemigos y muebles de ejemplo:\n\
        Enemy, 6, 1, 2, Goblin, Minion, -\n\
        Enemy, 7, 2, 2, Orc, Warrior, -\n\
        Furniture, 6, 3, 2, Mesa, T, 1, 1\n";
    std::fs::write(&path, template).map_err(|e| format!("No se pudo crear: {e}"))?;
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
    println!("Abriendo {editor} para editar {path}...");
    let status = std::process::Command::new(&editor)
        .arg(&path)
        .status()
        .map_err(|e| format!("No se pudo abrir el editor ({editor}): {e}"))?;
    if !status.success() {
        return Err("Edición cancelada.".to_string());
    }
    // Valida y juega directamente.
    let classes = choose_heroes().unwrap_or_default();
    let pool = choose_card_pool_tui()?;
    let game = GameState::single_mission_with_heroes_and_pool(&path, &classes, pool)
        .map_err(|e| format!("La misión tiene errores: {e}"))?;
    run_game(game)?;
    Ok(())
}

/// Selector de cartas para misiones personalizadas en la TUI:
/// Base + expansiones y, opcionalmente, ajuste carta a carta por categoría.
fn choose_card_pool_tui() -> Result<crate::game::CardPool, String> {
    use crate::game::{CardCategory, CardPool, cartas};
    println!("\nCartas de la misión: se incluye Base por defecto.");
    let mut expansions: Vec<String> = Vec::new();
    for card in cartas::todas() {
        if !expansions.contains(&card.expansion) {
            expansions.push(card.expansion.clone());
        }
    }
    for (i, exp) in expansions.iter().enumerate() {
        println!("  {}) {}", i + 1, exp);
    }
    let line = read_line_trimmed(
        "Añadir expansiones (números separados por comas; vacío = solo Base; * = todas): ",
    );
    let mut chosen = vec!["Base".to_string(), "Base (Extra FM)".to_string()];
    if line.trim() == "*" {
        chosen = expansions.clone();
    } else if !line.trim().is_empty() {
        for part in line.split([',', ' ']) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let n: usize = part
                .parse()
                .map_err(|_| format!("Número inválido: '{part}'."))?;
            if n == 0 || n > expansions.len() {
                return Err(format!("Expansión fuera de rango: {n}."));
            }
            let name = expansions[n - 1].clone();
            if !chosen.contains(&name) {
                chosen.push(name);
            }
        }
    }
    let refs: Vec<&str> = chosen.iter().map(String::as_str).collect();
    let mut pool = CardPool::for_expansions(&refs);

    if read_line_trimmed("¿Ajustar cartas por categoría? (s/N): ")
        .trim()
        .eq_ignore_ascii_case("s")
    {
        loop {
            println!("\nCategorías:");
            println!("  0) Terminar");
            for (i, cat) in CardCategory::ALL.iter().enumerate() {
                let total = cartas::todas().iter().filter(|c| cat.matches(c)).count();
                if total == 0 {
                    continue;
                }
                println!(
                    "  {}) {} ({}/{})",
                    i + 1,
                    cat.label(),
                    pool.count_in_category(*cat),
                    total
                );
            }
            let input = read_line_trimmed("Categoría (vacío = terminar): ");
            let input = input.trim();
            if input.is_empty() || input == "0" {
                break;
            }
            let n: usize = input
                .parse()
                .map_err(|_| format!("Categoría inválida: '{input}'."))?;
            if n == 0 || n > CardCategory::ALL.len() {
                return Err(format!("Categoría fuera de rango: {n}."));
            }
            let cat = CardCategory::ALL[n - 1];
            let cards: Vec<_> = cartas::todas().iter().filter(|c| cat.matches(c)).collect();
            if cards.is_empty() {
                println!("(sin cartas)");
                continue;
            }
            for (j, card) in cards.iter().enumerate() {
                let mark = if pool.contains_id(&card.id) { "X" } else { " " };
                println!(
                    "  {:2}. [{}] {} — {} ({})",
                    j + 1,
                    mark,
                    card.nombre,
                    card.expansion,
                    card.tipo
                );
            }
            let sel = read_line_trimmed("Números a alternar (t=todas, n=ninguna, vacío=volver): ");
            let sel = sel.trim();
            if sel == "t" {
                for card in &cards {
                    pool.set(&card.id, true);
                }
            } else if sel == "n" {
                for card in &cards {
                    pool.set(&card.id, false);
                }
            } else {
                for part in sel.split([',', ' ']) {
                    let part = part.trim();
                    if part.is_empty() {
                        continue;
                    }
                    let j: usize = part
                        .parse()
                        .map_err(|_| format!("Número inválido: '{part}'."))?;
                    if j == 0 || j > cards.len() {
                        return Err(format!("Carta fuera de rango: {j}."));
                    }
                    pool.toggle(&cards[j - 1].id);
                }
            }
        }
    }
    println!(
        "Cartas activas: {} de {}.",
        pool.ids.len(),
        cartas::todas().len()
    );
    Ok(pool)
}

fn run_game(game: GameState) -> Result<(), String> {
    // Introducción de la misión (sección [MISSION]) antes de entrar al tablero.
    if let Some(intro) = game.board.map.intro.clone() {
        println!("\n===== INTRODUCCIÓN DE LA MISIÓN =====\n");
        println!("{intro}\n");
        pause();
    }
    enable_raw_mode().map_err(|e| e.to_string())?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, cursor::Hide).map_err(|e| e.to_string())?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).map_err(|e| e.to_string())?;
    let mut app = App::new(game);
    let result = app.event_loop(&mut terminal);
    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen, cursor::Show);
    let _ = terminal.show_cursor();
    result
}

struct App {
    game: GameState,
    mode: Mode,
    status: String,
    quit: bool,
}

enum Mode {
    Normal,
    Attack {
        targets: Vec<EntityId>,
        index: usize,
    },
    SpellList {
        spells: Vec<(crate::game::CastKind, usize, String, String)>,
        index: usize,
    },
    SpellTarget {
        kind: crate::game::CastKind,
        spell: usize,
        targets: Vec<EntityId>,
        index: usize,
    },
    AbilityList {
        abilities: Vec<(usize, String, String)>,
        index: usize,
    },
    AbilityTarget {
        ability: usize,
        targets: Vec<EntityId>,
        index: usize,
    },
    Potion {
        potions: Vec<(usize, String)>,
        index: usize,
    },
    HolyWater {
        targets: Vec<EntityId>,
        index: usize,
    },
    Search {
        index: usize,
    },
    Jump,
    Disarm,
    OpenDoor,
    CutVines,
    Shop {
        item: usize,
        hero_pos: usize,
        merc_mode: bool,
    },
    Help,
    MissionChoice {
        options: Vec<String>,
        index: usize,
    },
    RewardPotion {
        index: usize,
    },
    GameOver,
}

fn search_options(game: &GameState) -> Vec<(String, Action)> {
    let mut out = vec![
        ("1) Buscar tesoro".to_string(), Action::SearchTreasure),
        (
            "2) Buscar puertas secretas".to_string(),
            Action::SearchSecretDoors,
        ),
        ("3) Buscar trampas".to_string(), Action::SearchTraps),
    ];
    let Some(hero) = game.current_hero() else {
        return out;
    };
    let room = game.board.map.room_id_at(hero.position.x, hero.position.y);
    if game.board.room_has_pool(room) && hero.vitality.body < hero.vitality.max_body {
        out.push((
            "4) Estanque: recuperar 1 PC (en vez de tesoro)".to_string(),
            Action::SearchTreasurePool,
        ));
    }
    if let Some(id) = game.current_hero_id()
        && game.board.hero_adjacent_to_sacred_pool(id)
    {
        out.push((
            "5) Beber del Estanque Sagrado".to_string(),
            Action::DrinkPool,
        ));
    }
    out
}

impl App {
    fn new(game: GameState) -> Self {
        let status = game
            .current_hero()
            .map(|h| format!("Turno de {}.", h.name()))
            .unwrap_or_else(|| "Partida iniciada.".into());
        Self {
            game,
            mode: Mode::Normal,
            status,
            quit: false,
        }
    }

    fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    ) -> Result<(), String> {
        loop {
            terminal
                .draw(|frame| self.draw(frame))
                .map_err(|e| e.to_string())?;
            if self.quit {
                return Ok(());
            }
            if event::poll(Duration::from_millis(80)).map_err(|e| e.to_string())?
                && let CrosstermEvent::Key(key) = event::read().map_err(|e| e.to_string())?
                && key.kind == KeyEventKind::Press
            {
                self.handle_key(key);
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if self.game.phase == Phase::Victory && self.game.pending_reward_potion_hero().is_some() {
            if !matches!(self.mode, Mode::RewardPotion { .. }) {
                self.mode = Mode::RewardPotion { index: 0 };
            }
        } else if self.game.is_finished() {
            self.mode = Mode::GameOver;
        } else if self.game.phase == Phase::Shop && !matches!(self.mode, Mode::Shop { .. }) {
            self.mode = Mode::Shop {
                item: 0,
                hero_pos: 0,
                merc_mode: false,
            };
        } else if self.game.phase == Phase::MissionChoice
            && !matches!(self.mode, Mode::MissionChoice { .. })
            && let Some(choice) = self.game.mission_choice.clone()
        {
            self.mode = Mode::MissionChoice {
                options: choice.options.into_iter().map(|o| o.label).collect(),
                index: 0,
            };
        }
        match &mut self.mode {
            Mode::Normal => self.handle_normal(key),
            Mode::Attack { targets, index } => {
                let count = targets.len();
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('h') => {
                        *index = index.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('l') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        let target = targets[*index];
                        let _ = count;
                        self.mode = Mode::Normal;
                        self.dispatch(Action::Attack(target));
                    }
                    _ => {}
                }
            }
            Mode::SpellList { spells, index } => {
                let count = spells.len();
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('h') => {
                        *index = index.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('l') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        let (kind, spell_index) = (spells[*index].0, spells[*index].1);
                        let targets = self.game.valid_cast_targets(kind, spell_index);
                        if targets.is_empty() {
                            self.status = "No hay objetivos válidos para ese lanzamiento.".into();
                            self.mode = Mode::Normal;
                        } else {
                            self.mode = Mode::SpellTarget {
                                kind,
                                spell: spell_index,
                                targets,
                                index: 0,
                            };
                        }
                    }
                    _ => {}
                }
            }
            Mode::SpellTarget {
                kind,
                spell,
                targets,
                index,
            } => {
                let count = targets.len();
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('h') => {
                        *index = index.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('l') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        let target = targets[*index];
                        let (kind, spell) = (*kind, *spell);
                        self.mode = Mode::Normal;
                        match kind {
                            crate::game::CastKind::Spell => {
                                self.dispatch(Action::Cast {
                                    spell,
                                    target: Some(target),
                                });
                            }
                            crate::game::CastKind::Scroll => {
                                self.dispatch(Action::CastScroll {
                                    scroll: spell,
                                    target: Some(target),
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
            Mode::AbilityList { abilities, index } => {
                let count = abilities.len();
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('h') => {
                        *index = index.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('l') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        let ability_index = abilities[*index].0;
                        let targets = self.game.valid_ability_targets(ability_index);
                        if targets.is_empty() {
                            self.status = "No hay objetivos válidos para esa habilidad.".into();
                            self.mode = Mode::Normal;
                        } else {
                            self.mode = Mode::AbilityTarget {
                                ability: ability_index,
                                targets,
                                index: 0,
                            };
                        }
                    }
                    _ => {}
                }
            }
            Mode::AbilityTarget {
                ability,
                targets,
                index,
            } => {
                let count = targets.len();
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('h') => {
                        *index = index.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('l') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        let target = targets[*index];
                        let spell = *ability;
                        self.mode = Mode::Normal;
                        self.dispatch(Action::Cast {
                            spell,
                            target: Some(target),
                        });
                    }
                    _ => {}
                }
            }
            Mode::Potion { potions, index } => {
                let count = potions.len();
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Char('k') => *index = index.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        let potion = potions[*index].0;
                        self.mode = Mode::Normal;
                        self.dispatch(Action::DrinkPotion { potion });
                    }
                    _ => {}
                }
            }
            Mode::HolyWater { targets, index } => {
                let count = targets.len();
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Char('k') => *index = index.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        let target = targets[*index];
                        self.mode = Mode::Normal;
                        self.dispatch(Action::UseHolyWater { target });
                    }
                    _ => {}
                }
            }
            Mode::Search { index } => {
                let options = search_options(&self.game);
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Up | KeyCode::Char('k') => *index = index.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if *index + 1 < options.len() {
                            *index += 1;
                        }
                    }
                    KeyCode::Char('1') if !options.is_empty() => {
                        self.mode = Mode::Normal;
                        self.dispatch(options[0].1.clone());
                    }
                    KeyCode::Char('2') if options.len() > 1 => {
                        self.mode = Mode::Normal;
                        self.dispatch(options[1].1.clone());
                    }
                    KeyCode::Char('3') if options.len() > 2 => {
                        self.mode = Mode::Normal;
                        self.dispatch(options[2].1.clone());
                    }
                    KeyCode::Char('4') if options.len() > 3 => {
                        self.mode = Mode::Normal;
                        self.dispatch(options[3].1.clone());
                    }
                    KeyCode::Char('5') if options.len() > 4 => {
                        self.mode = Mode::Normal;
                        self.dispatch(options[4].1.clone());
                    }
                    KeyCode::Enter if !options.is_empty() => {
                        let action = options
                            .get((*index).min(options.len() - 1))
                            .map(|(_, a)| a.clone())
                            .unwrap();
                        self.mode = Mode::Normal;
                        self.dispatch(action);
                    }
                    _ => {}
                }
            }
            Mode::MissionChoice { options, index } => {
                let count = options.len();
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => *index = index.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter if count > 0 => {
                        let choice = (*index).min(count - 1);
                        self.mode = Mode::Normal;
                        self.dispatch(Action::ResolveMissionChoice { choice });
                    }
                    KeyCode::Char(c) if c.is_ascii_digit() => {
                        let n = c.to_digit(10).unwrap_or(0) as usize;
                        if n >= 1 && n <= count {
                            self.mode = Mode::Normal;
                            self.dispatch(Action::ResolveMissionChoice { choice: n - 1 });
                        }
                    }
                    _ => {}
                }
            }
            Mode::Jump | Mode::Disarm | Mode::OpenDoor | Mode::CutVines => {
                if key.code == KeyCode::Esc {
                    self.mode = Mode::Normal;
                    return;
                }
                if let Some(dir) = direction_from_key(key.code) {
                    let mode = std::mem::replace(&mut self.mode, Mode::Normal);
                    let action = match mode {
                        Mode::Jump => Action::Jump(dir),
                        Mode::Disarm => Action::Disarm(dir),
                        Mode::OpenDoor => Action::OpenDoor(dir),
                        Mode::CutVines => Action::CutVines(dir),
                        _ => unreachable!(),
                    };
                    self.dispatch(action);
                }
            }
            Mode::Help => self.mode = Mode::Normal,
            Mode::Shop {
                item,
                hero_pos,
                merc_mode,
            } => {
                let (item, hero_pos, merc_mode) = (*item, *hero_pos, *merc_mode);
                self.handle_shop(key, item, hero_pos, merc_mode);
            }
            Mode::RewardPotion { index } => {
                let choices = self.game.reward_potion_choices_for();
                let count = choices.len();
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => *index = index.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if *index + 1 < count {
                            *index += 1;
                        }
                    }
                    KeyCode::Enter if count > 0 => {
                        let potion = choices[(*index).min(count - 1)].name.clone();
                        self.dispatch(Action::ChooseRewardPotion { potion });
                    }
                    KeyCode::Char(c) if c.is_ascii_digit() => {
                        let n = c.to_digit(10).unwrap_or(0) as usize;
                        if n >= 1 && n <= count {
                            let potion = choices[n - 1].name.clone();
                            self.dispatch(Action::ChooseRewardPotion { potion });
                        }
                    }
                    _ => {}
                }
            }
            Mode::GameOver => match key.code {
                KeyCode::Char('q') => self.quit = true,
                KeyCode::Char('r') => self.restart(),
                _ => {}
            },
        }
    }

    fn shop_heroes(&self) -> Vec<EntityId> {
        self.game.board.living_heroes()
    }

    fn handle_shop(&mut self, key: KeyEvent, item: usize, hero_pos: usize, merc_mode: bool) {
        let heroes = self.shop_heroes().len().max(1);
        let mut item = item;
        let mut hero_pos = hero_pos.min(heroes.saturating_sub(1));
        let mut merc_mode = merc_mode;
        let selected_hero = self.shop_heroes().get(hero_pos).copied();
        let offers = selected_hero
            .map(|hero| self.game.mercenary_offers_for(hero))
            .unwrap_or_default();
        let items = if merc_mode {
            offers.len()
        } else {
            self.game.shop_catalog().len()
        };
        match key.code {
            KeyCode::Char('m') | KeyCode::Char('M') => {
                merc_mode = !merc_mode;
                item = 0;
            }
            KeyCode::Up | KeyCode::Char('k') => item = item.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => {
                if item + 1 < items {
                    item += 1;
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                hero_pos = hero_pos.saturating_sub(1);
                item = 0;
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if hero_pos + 1 < heroes {
                    hero_pos += 1;
                    item = 0;
                }
            }
            KeyCode::Enter => {
                if merc_mode {
                    if let (Some(hero), Some(offer)) = (selected_hero, offers.get(item)) {
                        let events = self.game.hire_mercenary(hero, &offer.card_id);
                        if let Some(event) = events.last() {
                            self.status = event.text();
                        }
                    }
                } else if let Some(hero) = selected_hero
                    && let Some(shop_item) = self.game.shop_catalog().get(item)
                {
                    let events = self.game.buy_for(hero, &shop_item.id);
                    if let Some(event) = events.last() {
                        self.status = event.text();
                    }
                }
                let max_items = if merc_mode {
                    selected_hero
                        .map(|hero| self.game.mercenary_offers_for(hero).len())
                        .unwrap_or(0)
                } else {
                    self.game.shop_catalog().len()
                };
                let item = item.min(max_items.saturating_sub(1));
                self.mode = Mode::Shop {
                    item,
                    hero_pos,
                    merc_mode,
                };
                return;
            }
            KeyCode::Char('n') | KeyCode::Char('N') => {
                match self.game.next_mission() {
                    Ok(true) => {
                        if self.game.phase == Phase::MissionChoice {
                            if let Some(choice) = self.game.mission_choice.clone() {
                                self.status = "Elige el siguiente camino.".into();
                                self.mode = Mode::MissionChoice {
                                    options: choice.options.into_iter().map(|o| o.label).collect(),
                                    index: 0,
                                };
                            } else {
                                self.mode = Mode::Normal;
                            }
                        } else {
                            self.status = "Comienza la siguiente misión.".into();
                            self.mode = Mode::Normal;
                        }
                    }
                    Ok(false) => {
                        self.status = "No hay más misiones.".into();
                        self.mode = Mode::Shop {
                            item,
                            hero_pos,
                            merc_mode,
                        };
                    }
                    Err(err) => {
                        self.status = format!("No se pudo cargar la misión: {err}");
                        self.mode = Mode::Shop {
                            item,
                            hero_pos,
                            merc_mode,
                        };
                    }
                }
                return;
            }
            _ => {}
        }
        self.mode = Mode::Shop {
            item,
            hero_pos,
            merc_mode,
        };
    }

    fn handle_normal(&mut self, key: KeyEvent) {
        if self.game.board.has_pending_effect() {
            if matches!(key.code, KeyCode::Enter | KeyCode::Char(' ')) {
                self.dispatch(Action::ResolveEffectMessage);
            } else {
                self.status =
                    "Pulsa Enter para confirmar el mensaje del efecto y continuar.".into();
            }
            return;
        }
        if self.game.pending_card_info().is_some() {
            if matches!(key.code, KeyCode::Enter | KeyCode::Char(' ')) {
                self.dispatch(Action::ResolveCard);
            } else {
                self.status = "Pulsa Enter para confirmar la carta.".into();
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('?') => self.mode = Mode::Help,
            KeyCode::F(2) => {
                self.game.board.debug_reveal_all();
                self.game.board.update_visibility();
                self.status = "DEPURACIÓN: mapa revelado por completo (F2).".into();
            }
            KeyCode::F(5) => self.save_game(),
            KeyCode::F(9) => self.load_game(),
            KeyCode::Char('1') if self.game.turn.pending_move.is_some() => {
                self.dispatch(Action::RollMove { faces: Vec::new() })
            }
            KeyCode::Char('2') if self.game.turn.pending_move.is_some() => {
                self.dispatch(Action::TakeEight)
            }
            KeyCode::Char('+') | KeyCode::Char('=') if self.game.turn.pending_move.is_some() => {
                self.dispatch(Action::AdjustMove { delta: 1 })
            }
            KeyCode::Char('-') | KeyCode::Char('_') if self.game.turn.pending_move.is_some() => {
                self.dispatch(Action::AdjustMove { delta: -1 })
            }
            KeyCode::Up => self.dispatch(Action::Step(MoveDirection::North)),
            KeyCode::Down => self.dispatch(Action::Step(MoveDirection::South)),
            KeyCode::Right => self.dispatch(Action::Step(MoveDirection::East)),
            KeyCode::Left => self.dispatch(Action::Step(MoveDirection::West)),
            KeyCode::Char('a') => self.start_attack(),
            KeyCode::Char('c') => self.start_spells(),
            KeyCode::Char('h') => self.start_abilities(),
            KeyCode::Char('y') => {
                let retorno = self
                    .game
                    .current_hero()
                    .is_some_and(|h| h.artifacts.iter().any(|a| a == "retorno"));
                let raptor = self
                    .game
                    .current_hero()
                    .is_some_and(|h| h.artifacts.iter().any(|a| a == "brazalete_raptor"));
                if retorno {
                    self.dispatch(Action::UseRingOfReturn);
                } else if raptor {
                    self.dispatch(Action::SummonRaptor);
                } else if self.game.current_hero().is_some_and(|h| {
                    h.artifacts.iter().any(|a| a == "cuerno_guerra") && !h.war_horn_used
                }) {
                    self.dispatch(Action::UseWarHorn);
                } else {
                    self.status = "No llevas un artefacto activable.".into();
                }
            }
            KeyCode::Char('p') => self.start_potions(),
            KeyCode::Char('u') => self.start_holy_water(),
            KeyCode::Char('i') => self.use_smelling_salts(),
            KeyCode::Char('t') => self.dispatch(Action::PickUp),
            KeyCode::Char('k') => self.dispatch(Action::UseObjective),
            KeyCode::Char('s') => self.mode = Mode::Search { index: 0 },
            KeyCode::Char('d') => self.mode = Mode::Disarm,
            KeyCode::Char('x') => {
                let tangled = self.game.current_hero().is_some_and(|h| h.tangled);
                if tangled {
                    self.dispatch(Action::BreakFree);
                } else {
                    self.mode = Mode::CutVines;
                }
            }
            KeyCode::Char('j') => self.mode = Mode::Jump,
            KeyCode::Char('o') => self.mode = Mode::OpenDoor,
            KeyCode::Char(' ') | KeyCode::Enter => {
                self.dispatch(Action::EndTurn);
            }
            _ => {}
        }
    }

    fn save_game(&mut self) {
        match self.game.save_to("savegame.json") {
            Ok(()) => self.status = "Partida guardada en savegame.json.".into(),
            Err(err) => self.status = format!("No se pudo guardar: {err}"),
        }
    }

    fn load_game(&mut self) {
        match GameState::load_from("savegame.json") {
            Ok(game) => {
                self.game = game;
                self.mode = Mode::Normal;
                self.status = "Partida cargada.".into();
            }
            Err(err) => self.status = format!("No se pudo cargar: {err}"),
        }
    }

    fn start_attack(&mut self) {
        let targets = self.game.valid_attack_targets();
        if targets.is_empty() {
            self.status = "No hay ningún monstruo al alcance.".into();
            self.mode = Mode::Normal;
        } else {
            self.mode = Mode::Attack { targets, index: 0 };
        }
    }

    fn start_spells(&mut self) {
        if let Some(reason) = self.game.cast_block_reason() {
            self.status = reason;
            self.mode = Mode::Normal;
            return;
        }
        let spells = self.game.available_casts();
        if spells.is_empty() {
            self.status =
                "No te quedan hechizos ni pergaminos (c). Las habilidades van con h.".into();
            self.mode = Mode::Normal;
        } else {
            self.mode = Mode::SpellList { spells, index: 0 };
        }
    }

    fn start_abilities(&mut self) {
        if let Some(reason) = self.game.cast_block_reason() {
            self.status = reason;
            self.mode = Mode::Normal;
            return;
        }
        let abilities = self.game.available_abilities();
        if abilities.is_empty() {
            self.status =
                "Este héroe no tiene habilidades activas (h). Los hechizos van con c.".into();
            self.mode = Mode::Normal;
        } else {
            self.mode = Mode::AbilityList {
                abilities,
                index: 0,
            };
        }
    }

    fn start_potions(&mut self) {
        let Some(id) = self.game.current_hero_id() else {
            self.status = "No hay héroe activo.".into();
            return;
        };
        let potions: Vec<(usize, String)> = self
            .game
            .board
            .entity(id)
            .map(|hero| {
                hero.potions
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (i, p.name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if potions.is_empty() {
            self.status = "No tienes pociones.".into();
            self.mode = Mode::Normal;
        } else {
            self.mode = Mode::Potion { potions, index: 0 };
        }
    }

    fn use_smelling_salts(&mut self) {
        let Some(id) = self.game.current_hero_id() else {
            self.status = "No hay héroe activo.".into();
            return;
        };
        let Some(hero) = self.game.board.entity(id) else {
            return;
        };
        if hero.stimulant_salts == 0 {
            self.status = "No tienes Frasco de Sales Estimulantes.".into();
            return;
        }
        let ally = self
            .game
            .board
            .entities
            .iter()
            .find(|e| {
                e.is_hero()
                    && e.id != id
                    && e.is_alive()
                    && e.is_paralyzed_or_stunned()
                    && hero.position.is_orthogonal_adjacent(&e.position)
            })
            .map(|e| e.id);
        self.dispatch(Action::UseSalts { target: ally });
    }

    fn start_holy_water(&mut self) {
        let Some(id) = self.game.current_hero_id() else {
            self.status = "No hay héroe activo.".into();
            return;
        };
        let has = self.game.board.entity(id).is_some_and(|e| e.holy_water > 0);
        if !has {
            self.status = "No tienes Agua Bendita.".into();
            self.mode = Mode::Normal;
            return;
        }
        let Some(hero) = self.game.board.entity(id) else {
            return;
        };
        let here = hero.position;
        let targets: Vec<EntityId> = self
            .game
            .board
            .living_enemies()
            .into_iter()
            .filter(|enemy| {
                self.game.board.entity(*enemy).is_some_and(|e| {
                    matches!(
                        crate::entity::enemy::normalize_race(&e.identity.race).as_str(),
                        "skeleton" | "zombie" | "mummy"
                    ) && here.is_orthogonal_adjacent(&e.position)
                        && self.game.board.line_of_sight(here, e.position)
                })
            })
            .collect();
        if targets.is_empty() {
            self.status = "Ningún Muerto Viviente adyacente a la vista.".into();
            self.mode = Mode::Normal;
        } else {
            self.mode = Mode::HolyWater { targets, index: 0 };
        }
    }

    fn dispatch(&mut self, action: Action) {
        let events = self.game.apply(action);
        if let Some(event) = events.last() {
            self.status = event.text();
        }
        if self.game.phase == Phase::Victory && self.game.pending_reward_potion_hero().is_some() {
            self.mode = Mode::RewardPotion { index: 0 };
        } else if self.game.is_finished() {
            self.mode = Mode::GameOver;
        } else if self.game.phase == Phase::Shop {
            self.mode = Mode::Shop {
                item: 0,
                hero_pos: 0,
                merc_mode: false,
            };
        } else if self.game.phase == Phase::MissionChoice
            && let Some(choice) = self.game.mission_choice.clone()
        {
            self.mode = Mode::MissionChoice {
                options: choice.options.into_iter().map(|o| o.label).collect(),
                index: 0,
            };
        }
    }

    fn restart(&mut self) {
        match GameState::new() {
            Ok(game) => {
                self.game = game;
                self.mode = Mode::Normal;
                self.status = "Nueva partida.".into();
            }
            Err(err) => {
                self.status = format!("No se pudo reiniciar: {err}");
            }
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        let outer = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(8),
                Constraint::Length(8),
                Constraint::Length(3),
            ])
            .split(area);

        self.draw_header(frame, outer[0]);
        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(30), Constraint::Length(38)])
            .split(outer[1]);
        self.draw_map(frame, body[0]);
        self.draw_sidebar(frame, body[1]);
        self.draw_log(frame, outer[2]);
        self.draw_footer(frame, outer[3]);

        match &self.mode {
            Mode::Normal => {}
            Mode::Attack { targets, index } => {
                self.draw_target_modal(frame, area, "Atacar", targets, *index, "objetivo");
            }
            Mode::SpellList { spells, index } => {
                let mut lines = vec![
                    Line::styled(
                        "Hechizos y pergaminos (los pergaminos valen para no lanzadores)",
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Line::from(""),
                ];
                for (i, (_kind, _idx, name, desc)) in spells.iter().enumerate() {
                    let marker = if i == *index { "> " } else { "  " };
                    let style = if i == *index {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    let titulo = crate::game::cartas::titulo_o(name, name);
                    lines.push(Line::styled(format!("{marker}{titulo}"), style));
                    lines.push(Line::styled(
                        format!("    {desc}"),
                        Style::default().fg(Color::Gray),
                    ));
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Enter: elegir | Esc: cancelar",
                    Style::default().fg(Color::DarkGray),
                ));
                self.draw_modal(frame, area, "Lanzar hechizo", lines, 62, 60);
            }
            Mode::SpellTarget { targets, index, .. } => {
                self.draw_target_modal(
                    frame,
                    area,
                    "Objetivo del hechizo",
                    targets,
                    *index,
                    "objetivo",
                );
            }
            Mode::AbilityList { abilities, index } => {
                let mut lines = vec![
                    Line::styled(
                        "Habilidades (Hazañas 1/misión · Estilos 1 mente, reutilizables)",
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Line::from(""),
                ];
                for (i, (_idx, name, desc)) in abilities.iter().enumerate() {
                    let marker = if i == *index { "> " } else { "  " };
                    let style = if i == *index {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    lines.push(Line::styled(format!("{marker}{name}"), style));
                    lines.push(Line::styled(
                        format!("    {desc}"),
                        Style::default().fg(Color::Gray),
                    ));
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Enter: elegir | Esc: cancelar",
                    Style::default().fg(Color::DarkGray),
                ));
                self.draw_modal(frame, area, "Usar habilidad", lines, 62, 60);
            }
            Mode::AbilityTarget { targets, index, .. } => {
                self.draw_target_modal(
                    frame,
                    area,
                    "Objetivo de la habilidad",
                    targets,
                    *index,
                    "objetivo",
                );
            }
            Mode::Search { index } => {
                let options = search_options(&self.game);
                let mut lines = vec![
                    Line::styled(
                        "Elige una búsqueda (consume tu acción)",
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Line::from(""),
                ];
                for (i, (option, _)) in options.iter().enumerate() {
                    let marker = if i == *index { "> " } else { "  " };
                    let style = if i == *index {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    lines.push(Line::styled(format!("{marker}{option}"), style));
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Enter: elegir | Esc: cancelar",
                    Style::default().fg(Color::DarkGray),
                ));
                self.draw_modal(frame, area, "Buscar", lines, 50, 40);
            }
            Mode::Potion { potions, index } => {
                self.draw_potion_modal(frame, area, potions, *index);
            }
            Mode::HolyWater { targets, index } => {
                self.draw_target_modal(
                    frame,
                    area,
                    "Agua Bendita (mata no-muertos)",
                    targets,
                    *index,
                    "objetivo",
                );
            }
            Mode::Shop {
                item,
                hero_pos,
                merc_mode,
            } => {
                self.draw_shop(frame, area, *item, *hero_pos, *merc_mode);
            }
            Mode::Jump | Mode::Disarm | Mode::OpenDoor | Mode::CutVines => {
                let title = match self.mode {
                    Mode::Jump => "Saltar trampa",
                    Mode::Disarm => "Desactivar trampa",
                    Mode::OpenDoor => "Abrir puerta",
                    _ => "Cortar enredaderas",
                };
                let lines = vec![
                    Line::styled(title, Style::default().add_modifier(Modifier::BOLD)),
                    Line::from(""),
                    Line::styled(
                        "Elige una dirección con las flechas (o h/j/k/l).",
                        Style::default().fg(Color::Yellow),
                    ),
                    Line::styled("Esc: cancelar", Style::default().fg(Color::DarkGray)),
                ];
                self.draw_modal(frame, area, "Dirección", lines, 50, 30);
            }
            Mode::MissionChoice { options, index } => {
                let mut lines = vec![
                    Line::styled(
                        "Elige el siguiente camino de la campaña",
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Line::from(""),
                ];
                for (i, option) in options.iter().enumerate() {
                    let marker = if i == *index { "> " } else { "  " };
                    let style = if i == *index {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    lines.push(Line::styled(format!("{marker}{}) {option}", i + 1), style));
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Arriba/Abajo: elegir | Enter: confirmar | 1-9: elegir",
                    Style::default().fg(Color::DarkGray),
                ));
                self.draw_modal(frame, area, "Camino de campaña", lines, 64, 40);
            }
            Mode::Help => {
                let lines = vec![
                    Line::styled("CONTROLES", Style::default().add_modifier(Modifier::BOLD)),
                    Line::from(""),
                    Line::from("Flechas ........ mover una casilla"),
                    Line::from("a .............. atacar (elige objetivo)"),
                    Line::from("c .............. lanzar hechizo o pergamino"),
                    Line::from("h .............. usar habilidad (hazañas/estilos)"),
                    Line::from("1/2 ............ sin monstruos: tirar dados / mover 8"),
                    Line::from("p .............. beber poción (gratis)"),
                    Line::from("t .............. recoger botín (gratis)"),
                    Line::from("s .............. buscar (tesoro / puertas / trampas)"),
                    Line::from("1/2 ............ sin monstruos: tirar / mover 8 (+/- dados)"),
                    Line::from("u .............. agua bendita (mata no-muertos)"),
                    Line::from("d .............. desactivar trampa adyacente"),
                    Line::from("x .............. liberarse/cortar enredaderas"),
                    Line::from("j .............. saltar trampa adyacente"),
                    Line::from("o .............. abrir puerta adyacente (gratis)"),
                    Line::from("Espacio/Enter .. terminar turno"),
                    Line::from("F5 ............. guardar partida"),
                    Line::from("F9 ............. cargar partida"),
                    Line::from("? .............. esta ayuda"),
                    Line::from("q .............. salir"),
                    Line::from(""),
                    Line::styled(
                        "Pulsa cualquier tecla para volver.",
                        Style::default().fg(Color::DarkGray),
                    ),
                ];
                self.draw_modal(frame, area, "Ayuda", lines, 60, 70);
            }
            Mode::RewardPotion { index } => {
                let hero_id = self.game.pending_reward_potion_hero();
                let hero_name = hero_id
                    .and_then(|id| self.game.board.entity(id))
                    .map(|e| e.name().to_string())
                    .unwrap_or_else(|| "Héroe".into());
                let choices = self.game.reward_potion_choices_for();
                let mut lines = vec![
                    Line::styled(
                        format!("Conclusión C: elige una poción para {hero_name}"),
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Line::from(""),
                ];
                for (i, potion) in choices.iter().enumerate() {
                    let marker = if i == *index { "> " } else { "  " };
                    let style = if i == *index {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    lines.push(Line::styled(
                        format!(
                            "{marker}{}) {} — {}",
                            i + 1,
                            potion.name,
                            potion.effect_text()
                        ),
                        style,
                    ));
                }
                lines.push(Line::from(""));
                lines.push(Line::styled(
                    "Arriba/Abajo: elegir | Enter: confirmar | 1-9: elegir",
                    Style::default().fg(Color::DarkGray),
                ));
                self.draw_modal(frame, area, "Poción de premio", lines, 66, 40);
            }
            Mode::GameOver => {
                let (title, body, color) = match self.game.phase {
                    Phase::Victory => ("Victoria", "¡Habéis completado la campaña!", Color::Green),
                    Phase::Defeat => ("Derrota", "Todos los héroes han caído.", Color::Red),
                    _ => ("Fin", "La partida ha terminado.", Color::Yellow),
                };
                let lines = vec![
                    Line::styled(
                        body,
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
                    ),
                    Line::from(""),
                    Line::from("r) Nueva partida"),
                    Line::from("q) Salir"),
                ];
                self.draw_modal(frame, area, title, lines, 50, 30);
            }
        }
    }

    fn draw_header(&self, frame: &mut Frame, area: Rect) {
        let hero = self
            .game
            .current_hero()
            .map(|h| h.name().to_string())
            .unwrap_or_else(|| "-".into());
        let title = Line::from(vec![
            Span::styled(
                " HEROQUEST ",
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {}", self.game.mission_name()),
                Style::default().fg(Color::Gray),
            ),
        ]);
        let info = Line::from(vec![
            Span::styled(
                format!(" Ronda {} ", self.game.round),
                Style::default().fg(Color::Cyan),
            ),
            Span::styled("| ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                self.game.phase_text(),
                Style::default().fg(match self.game.phase {
                    Phase::HeroTurn => Color::LightGreen,
                    Phase::EnemyTurn => Color::LightRed,
                    Phase::Shop => Color::Yellow,
                    Phase::EventChoice => Color::Magenta,
                    Phase::MissionChoice => Color::Magenta,
                    Phase::Victory => Color::Green,
                    Phase::Defeat => Color::Red,
                }),
            ),
            Span::styled(" | Héroe activo: ", Style::default().fg(Color::DarkGray)),
            Span::styled(hero, Style::default().fg(Color::Yellow)),
        ]);
        let block = Block::default().borders(Borders::BOTTOM);
        frame.render_widget(Paragraph::new(vec![title, info]).block(block), area);
    }

    fn draw_map(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Mapa ")
            .style(Style::default().fg(Color::Gray));
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let map = &self.game.board.map;
        let mut lines = Vec::new();
        for y in 0..map.height as i32 {
            let mut spans = Vec::new();
            for x in 0..map.width as i32 {
                let (symbol, style) = self.cell_at(x, y);
                spans.push(Span::styled(format!("{symbol} "), style));
            }
            lines.push(Line::from(spans));
        }
        frame.render_widget(Paragraph::new(lines), inner);
    }

    fn cell_at(&self, x: i32, y: i32) -> (char, Style) {
        let map = &self.game.board.map;
        if !map.is_visible(x, y) {
            return (' ', Style::default().fg(Color::Black));
        }

        let active = self.game.current_hero_id();
        let mut hero_here: Option<&Entity> = None;
        let mut other_hero: Option<&Entity> = None;
        let mut enemy: Option<&Entity> = None;
        let mut ally: Option<&Entity> = None;
        let mut npc: Option<&Entity> = None;
        for entity in &self.game.board.entities {
            if entity.position.x != x || entity.position.y != y || !entity.is_alive() {
                continue;
            }
            match entity.entity_type {
                EntityType::Hero => {
                    if Some(entity.id) == active {
                        hero_here = Some(entity);
                    } else {
                        other_hero = Some(entity);
                    }
                }
                EntityType::Enemy => {
                    if entity.active {
                        enemy = Some(entity);
                    }
                }
                EntityType::Ally => {
                    ally = Some(entity);
                }
                EntityType::Npc => {
                    npc = Some(entity);
                }
            }
        }
        if let Some(hero) = hero_here {
            let mut style = Style::default()
                .fg(Color::LightGreen)
                .add_modifier(Modifier::BOLD);
            if hero.in_pit {
                style = style.fg(Color::Cyan).add_modifier(Modifier::DIM);
            }
            return ('@', style);
        }
        if let Some(hero) = other_hero {
            let mut style = Style::default().fg(Color::Cyan);
            if hero.in_pit {
                style = style.fg(Color::Blue);
            }
            return ('+', style);
        }
        if let Some(enemy) = enemy {
            return (enemy_symbol(enemy), enemy_style(enemy));
        }
        if let Some(ally) = ally {
            return (
                enemy_symbol(ally),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            );
        }
        if let Some(npc) = npc {
            let symbol = enemy_symbol(npc);
            let symbol = if symbol == '?' {
                npc.name()
                    .chars()
                    .next()
                    .map(|c| c.to_ascii_lowercase())
                    .unwrap_or('?')
            } else {
                symbol
            };
            return (
                symbol,
                Style::default()
                    .fg(Color::LightYellow)
                    .add_modifier(Modifier::BOLD),
            );
        }
        if let Some(furniture) = self.game.board.furniture_at(x, y) {
            let mut style = Style::default().fg(Color::Yellow);
            if furniture
                .trap
                .as_ref()
                .is_some_and(|t| t.active && t.discovered)
            {
                style = Style::default().fg(Color::Red).add_modifier(Modifier::BOLD);
            }
            return (furniture.symbol, style);
        }
        if self.game.board.loot_at(x, y).is_some() {
            return (
                '$',
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            );
        }

        match map.tile_at(x, y) {
            Some(Tile::Wall) => ('#', Style::default().fg(Color::DarkGray)),
            Some(Tile::Blocked) => ('X', Style::default().fg(Color::DarkGray)),
            Some(Tile::Floor) => ('·', Style::default().fg(Color::Gray)),
            Some(Tile::Stairs) => ('<', Style::default().fg(Color::Green)),
            Some(Tile::Door { open: false }) => ('D', Style::default().fg(Color::Yellow)),
            Some(Tile::Door { open: true }) => ('d', Style::default().fg(Color::DarkGray)),
            Some(Tile::SecretDoor { discovered, open }) => {
                if *discovered {
                    (
                        if *open { 's' } else { 'S' },
                        Style::default().fg(Color::Magenta),
                    )
                } else {
                    ('#', Style::default().fg(Color::DarkGray))
                }
            }
            Some(Tile::Trap {
                kind,
                discovered,
                active,
                identified,
                ..
            }) => {
                if *active && *discovered {
                    if *identified {
                        let symbol = match kind {
                            TrapType::Spear => '^',
                            TrapType::FallingBlock => 'B',
                            TrapType::SwingingAxe => 'x',
                            TrapType::PendulumTrigger => '=',
                            TrapType::PendulumArea => '&',
                            TrapType::Acid => '~',
                            TrapType::Pit => 'O',
                            TrapType::MovingBlock => '%',
                            TrapType::Vine => 'v',
                            TrapType::Stalactite => 't',
                            TrapType::WanderingMonster => 'w',
                            TrapType::Quicksand => 'q',
                            TrapType::Slide => 'l',
                        };
                        let color = if matches!(kind, TrapType::Acid) {
                            Color::Blue
                        } else {
                            Color::Red
                        };
                        (
                            symbol,
                            Style::default().fg(color).add_modifier(Modifier::BOLD),
                        )
                    } else {
                        // Marcada pero sin identificar: se sabrá cuál es al activarla.
                        (
                            '?',
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        )
                    }
                } else {
                    ('·', Style::default().fg(Color::Gray))
                }
            }
            Some(Tile::Pit {
                discovered,
                active,
                identified,
                ..
            }) => {
                if *active && *discovered {
                    if *identified {
                        (
                            'O',
                            Style::default()
                                .fg(Color::Blue)
                                .add_modifier(Modifier::BOLD),
                        )
                    } else {
                        (
                            '?',
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        )
                    }
                } else {
                    ('·', Style::default().fg(Color::Gray))
                }
            }
            None => (' ', Style::default()),
        }
    }

    fn draw_sidebar(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Héroes y objetivo ");
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let mut lines = Vec::new();
        if let Some(hero) = self.game.current_hero() {
            lines.push(Line::styled(
                hero.name().to_string(),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ));
            lines.push(Line::from(format!(
                "Cuerpo {}/{}   Mente {}/{}",
                hero.vitality.body,
                hero.vitality.max_body,
                hero.vitality.mind,
                hero.vitality.max_mind
            )));
            lines.push(Line::from(format!(
                "Ataque {}D   Defensa {}D",
                hero.attack_dice(),
                hero.defense_dice()
            )));
            lines.push(Line::from(format!(
                "Arma: {}",
                hero.weapon
                    .as_ref()
                    .map(|w| w.name.as_str())
                    .unwrap_or("sin arma")
            )));
            lines.push(Line::from(format!(
                "Movimiento {}/{}   Acción {} · Búsqueda {}",
                self.game.turn.movement_remaining,
                self.game.turn.movement_total,
                if self.game.turn.primary_taken {
                    "usada"
                } else {
                    "disponible"
                },
                if self.game.turn.search_taken {
                    "usada"
                } else {
                    "disponible"
                }
            )));
            lines.push(Line::from(format!(
                "Oro: {}   Pociones: {}   Agua Bendita: {}   Armadura +{}",
                hero.gold,
                hero.potions.len(),
                hero.holy_water,
                hero.armor_bonus()
            )));
            if hero.has_tools {
                lines.push(Line::from("Herramientas: sí"));
            }
            if hero.stimulant_salts > 0 {
                lines.push(Line::from(format!(
                    "Sales Estimulantes: {} (i usar)",
                    hero.stimulant_salts
                )));
            }
            if !hero.keys.is_empty() {
                lines.push(Line::styled(
                    format!("Llaves/objetos: {}", hero.keys.join(", ")),
                    Style::default().fg(Color::Yellow),
                ));
            }
            if hero.valour > 0 {
                lines.push(Line::styled(
                    format!("Valentía: +{} dados el próximo ataque", hero.valour),
                    Style::default().fg(Color::Magenta),
                ));
            }
            if hero.rock_skin {
                lines.push(Line::styled(
                    "Piel de Roca: +1 defensa hasta sufrir daño",
                    Style::default().fg(Color::Magenta),
                ));
            }
            if hero.feared {
                lines.push(Line::styled(
                    "Atemorizado: ataca con 1 dado",
                    Style::default().fg(Color::Red),
                ));
            }
            if hero.sleeping {
                lines.push(Line::styled(
                    "Dormido: no actúa hasta romper el hechizo",
                    Style::default().fg(Color::Blue),
                ));
            }
            if hero.dominated {
                lines.push(Line::styled(
                    "¡DOMINADO por Zargon!",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                ));
            }
            if hero.fog {
                lines.push(Line::styled(
                    "Niebla: invisible entre monstruos",
                    Style::default().fg(Color::Cyan),
                ));
            }
            if self.game.turn.must_leave {
                lines.push(Line::styled(
                    "¡ENTRE ESCOMBROS! Sal a una casilla libre.",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                ));
            }
            if hero.in_pit {
                lines.push(Line::styled(
                    "EN UN FOSO: -1 dado de ataque y defensa",
                    Style::default().fg(Color::Blue),
                ));
            }
            if self
                .game
                .board
                .loot_at(hero.position.x, hero.position.y)
                .is_some()
            {
                lines.push(Line::styled(
                    "Hay botín aquí: pulsa t para recogerlo.",
                    Style::default().fg(Color::Yellow),
                ));
            }
            for modifier in &hero.modifiers {
                lines.push(Line::styled(
                    format!("  + {}", modifier.label),
                    Style::default().fg(Color::Magenta),
                ));
            }
            let mut spells: Vec<(usize, &crate::entity::shared::Spell)> = Vec::new();
            let mut abilities: Vec<(usize, &crate::entity::shared::Spell)> = Vec::new();
            for (i, spell) in hero.spells.iter().enumerate() {
                if spell.element.is_ability() {
                    abilities.push((i, spell));
                } else {
                    spells.push((i, spell));
                }
            }
            if !spells.is_empty() {
                lines.push(Line::styled(
                    "Hechizos (c):",
                    Style::default().fg(Color::Magenta),
                ));
                for (i, spell) in &spells {
                    let used = hero.spell_used.get(*i).copied().unwrap_or(true);
                    let marker = if used { "x" } else { "·" };
                    let style = if used {
                        Style::default().fg(Color::DarkGray)
                    } else {
                        Style::default().fg(Color::LightMagenta)
                    };
                    lines.push(Line::styled(
                        format!("  [{marker}] {} ({})", spell.name, spell.element.name()),
                        style,
                    ));
                }
            }
            if !abilities.is_empty() {
                lines.push(Line::styled(
                    "Habilidades (h):",
                    Style::default().fg(Color::Yellow),
                ));
                for (i, spell) in &abilities {
                    let spent =
                        spell.mind_cost == 0 && hero.spell_used.get(*i).copied().unwrap_or(true);
                    let marker = if spent { "x" } else { "·" };
                    let style = if spent {
                        Style::default().fg(Color::DarkGray)
                    } else {
                        Style::default().fg(Color::LightYellow)
                    };
                    let cost = if spell.mind_cost > 0 {
                        format!(" [{} mente]", spell.mind_cost)
                    } else {
                        String::new()
                    };
                    lines.push(Line::styled(
                        format!(
                            "  [{marker}] {} ({}){cost}",
                            spell.name,
                            spell.element.name()
                        ),
                        style,
                    ));
                }
            }
            if !hero.scrolls.is_empty() {
                lines.push(Line::styled(
                    "Pergaminos (c):",
                    Style::default().fg(Color::Cyan),
                ));
                for name in &hero.scrolls {
                    lines.push(Line::styled(
                        format!("  [·] {name} (un uso)"),
                        Style::default().fg(Color::LightCyan),
                    ));
                }
            }
        } else {
            lines.push(Line::from("Sin héroe activo."));
        }

        lines.push(Line::from(""));
        lines.push(Line::styled(
            "Grupo",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ));
        for id in self.game.board.living_heroes() {
            if let Some(hero) = self.game.board.entity(id) {
                let marker = if Some(id) == self.game.current_hero_id() {
                    ">"
                } else {
                    " "
                };
                lines.push(Line::from(format!(
                    "{marker} {}  {}/{}",
                    hero.name(),
                    hero.vitality.body,
                    hero.vitality.max_body
                )));
            }
        }

        let visible = self
            .game
            .current_hero_id()
            .map(|hero| self.game.board.visible_enemies(hero));
        if let Some(enemies) = visible
            && !enemies.is_empty()
        {
            lines.push(Line::from(""));
            lines.push(Line::styled(
                "Monstruos visibles",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ));
            for id in enemies {
                if let Some(enemy) = self.game.board.entity(id) {
                    lines.push(Line::styled(
                        format!(
                            "  {} ({}/{}) At {}D Def {}D{}",
                            enemy.name(),
                            enemy.vitality.body,
                            enemy.vitality.max_body,
                            enemy.attack_dice(),
                            enemy.defense_dice(),
                            if enemy.in_pit { " [foso]" } else { "" }
                        ),
                        Style::default().fg(Color::LightRed),
                    ));
                }
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::styled(
            format!(
                "Mazo de tesoro: {} cartas — {}",
                self.game.deck.remaining(),
                self.game.mission_name()
            ),
            Style::default().fg(Color::DarkGray),
        ));
        if self.game.board.objective_met {
            lines.push(Line::styled(
                "Objetivo: vuelve a la Escalera.",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            lines.push(Line::styled(
                "Objetivo: elimina a todos los monstruos\ny vuelve a la Escalera.",
                Style::default().fg(Color::Gray),
            ));
        }
        if let Some(hero) = self.game.current_hero() {
            lines.push(Line::styled(
                format!("Posición: ({}, {})", hero.position.x, hero.position.y),
                Style::default().fg(Color::DarkGray),
            ));
        }

        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
    }

    fn draw_log(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default().borders(Borders::ALL).title(" Registro ");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let lines: Vec<Line> = self
            .game
            .log
            .iter()
            .rev()
            .take(7)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|entry| Line::styled(entry.text.clone(), tone_style(entry.tone)))
            .collect();
        if lines.is_empty() {
            frame.render_widget(
                Paragraph::new("La aventura comienza...").style(Style::default().fg(Color::Gray)),
                inner,
            );
        } else {
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
        }
    }

    fn draw_footer(&self, frame: &mut Frame, area: Rect) {
        let hints = match self.mode {
            Mode::Normal => {
                if self.game.turn.pending_move.is_some() {
                    "1: tirar dados | 2: mover 8 (sin enemigos) | +/-: dados | Espacio: terminar"
                } else {
                    "Flechas: mover | a: atacar | c: hechizo/pergamino | h: habilidad | p: poción | u: agua bendita | i: sales | t: botín | s: buscar | d/j/o | Espacio | F5/F9"
                }
            }
            Mode::Attack { .. } => "Arriba/Abajo: elegir | Enter: atacar | Esc: cancelar",
            Mode::SpellList { .. } => {
                "Arriba/Abajo: elegir hechizo | Enter: lanzar | Esc: cancelar"
            }
            Mode::SpellTarget { .. } => {
                "Arriba/Abajo: elegir objetivo | Enter: lanzar | Esc: cancelar"
            }
            Mode::AbilityList { .. } => {
                "Arriba/Abajo: elegir habilidad | Enter: usar | Esc: cancelar"
            }
            Mode::AbilityTarget { .. } => {
                "Arriba/Abajo: elegir objetivo | Enter: usar | Esc: cancelar"
            }
            Mode::Potion { .. } => "Arriba/Abajo: elegir | Enter: beber | Esc: cancelar",
            Mode::HolyWater { .. } => "Arriba/Abajo: elegir | Enter: arrojar | Esc: cancelar",
            Mode::Shop { merc_mode, .. } => {
                if merc_mode {
                    "Arriba/Abajo: mercenario | Izq/Der: héroe | Enter: contratar | M: tienda | n: siguiente misión"
                } else {
                    "Arriba/Abajo: artículo | Izq/Der: héroe | Enter: comprar | M: mercenarios | n: siguiente misión"
                }
            }
            Mode::Search { .. } => "1/2/3 o Enter: buscar | Esc: cancelar",
            Mode::Jump => "Flechas: saltar en esa dirección | Esc: cancelar",
            Mode::Disarm => "Flechas: desactivar en esa dirección | Esc: cancelar",
            Mode::OpenDoor => "Flechas: abrir puerta en esa dirección | Esc: cancelar",
            Mode::CutVines => "Flechas: cortar enredaderas en esa dirección | Esc: cancelar",
            Mode::Help => "Pulsa cualquier tecla para volver",
            Mode::MissionChoice { .. } => {
                "Arriba/Abajo: elegir camino | Enter: confirmar | 1-9: elegir"
            }
            Mode::RewardPotion { .. } => {
                "Arriba/Abajo: elegir poción | Enter: confirmar | 1-9: elegir"
            }
            Mode::GameOver => "r: nueva partida | q: salir",
        };
        let lines = vec![
            Line::styled(self.status.clone(), Style::default().fg(Color::LightYellow)),
            Line::styled(hints, Style::default().fg(Color::DarkGray)),
        ];
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
    }

    fn draw_shop(
        &self,
        frame: &mut Frame,
        area: Rect,
        item: usize,
        hero_pos: usize,
        merc_mode: bool,
    ) {
        let heroes = self.game.board.living_heroes();
        let catalog = self.game.shop_catalog();
        let mut lines = vec![
            Line::styled(
                format!(
                    "Armería y Alquimista — {} (n: siguiente misión)",
                    self.game.mission_name()
                ),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Line::from(""),
        ];
        for (i, id) in heroes.iter().enumerate() {
            if let Some(hero) = self.game.board.entity(*id) {
                let marker = if i == hero_pos { "> " } else { "  " };
                let style = if i == hero_pos {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                lines.push(Line::styled(
                    format!(
                        "{marker}{}) {} — {} oro, {} pociones",
                        i + 1,
                        hero.name(),
                        hero.gold,
                        hero.potions.len()
                    ),
                    style,
                ));
            }
        }
        lines.push(Line::from(""));
        if merc_mode {
            lines.push(Line::styled(
                "Mercenarios contratables para la próxima misión",
                Style::default()
                    .fg(Color::LightCyan)
                    .add_modifier(Modifier::BOLD),
            ));
            let offers = heroes
                .get(hero_pos)
                .map(|hero| self.game.mercenary_offers_for(*hero))
                .unwrap_or_default();
            if offers.is_empty() {
                lines.push(Line::styled(
                    "  (No hay mercenarios disponibles en esta campaña.)",
                    Style::default().fg(Color::DarkGray),
                ));
            }
            for (i, offer) in offers.iter().enumerate() {
                let marker = if i == item { "> " } else { "  " };
                let style = if i == item {
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                let suffix = if offer.hired {
                    " [CONTRATADO]"
                } else if offer.discount {
                    " [mitad por Cuerno]"
                } else if offer.survivor {
                    " [superviviente]"
                } else {
                    ""
                };
                lines.push(Line::styled(
                    format!(
                        "{marker}{} — {} oro{suffix}: {}",
                        offer.name, offer.price, offer.description
                    ),
                    style,
                ));
            }
            lines.push(Line::from(""));
            lines.push(Line::styled(
                "Arriba/Abajo: mercenario | Izq/Der: héroe | Enter: contratar | M: tienda | n: siguiente misión",
                Style::default().fg(Color::DarkGray),
            ));
        } else {
            for (i, shop_item) in catalog.iter().enumerate() {
                let marker = if i == item { "> " } else { "  " };
                let style = if i == item {
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                let titulo = crate::game::cartas::titulo_o(&shop_item.name, &shop_item.name);
                let descripcion = if shop_item.id == "potion_heal" {
                    shop_item.description.to_string()
                } else {
                    crate::game::cartas::texto_o(&shop_item.name, &shop_item.description)
                        .to_string()
                };
                lines.push(Line::styled(
                    format!("{marker}{titulo} — {} oro: {descripcion}", shop_item.price),
                    style,
                ));
            }
            lines.push(Line::from(""));
            lines.push(Line::styled(
                "Arriba/Abajo: artículo | Izq/Der: héroe | Enter: comprar | M: mercenarios | n: siguiente misión",
                Style::default().fg(Color::DarkGray),
            ));
        }
        self.draw_modal(frame, area, "Tienda", lines, 80, 85);
    }

    fn draw_potion_modal(
        &self,
        frame: &mut Frame,
        area: Rect,
        potions: &[(usize, String)],
        index: usize,
    ) {
        let mut lines = vec![
            Line::styled(
                "Beber poción (gratis, no consume acción)",
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Line::from(""),
        ];
        for (i, (idx, name)) in potions.iter().enumerate() {
            let marker = if i == index { "> " } else { "  " };
            let style = if i == index {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let titulo = crate::game::cartas::titulo_o(name, name);
            let descripcion = self
                .game
                .current_hero()
                .and_then(|h| h.potions.get(*idx))
                .map(|p| {
                    let efecto = p.effect_text();
                    crate::game::cartas::texto_o(&p.name, &efecto).to_string()
                })
                .unwrap_or_else(|| crate::game::cartas::texto_o(name, "").to_string());
            lines.push(Line::styled(format!("{marker}{titulo}"), style));
            if !descripcion.is_empty() {
                lines.push(Line::styled(
                    format!("    {descripcion}"),
                    Style::default().fg(Color::Gray),
                ));
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::styled(
            "Enter: beber | Esc: cancelar",
            Style::default().fg(Color::DarkGray),
        ));
        self.draw_modal(frame, area, "Pociones", lines, 55, 45);
    }

    fn draw_target_modal(
        &self,
        frame: &mut Frame,
        area: Rect,
        title: &str,
        targets: &[EntityId],
        index: usize,
        noun: &str,
    ) {
        let mut lines = vec![
            Line::styled(
                format!("Elige {noun}:"),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Line::from(""),
        ];
        for (i, id) in targets.iter().enumerate() {
            let name = self
                .game
                .board
                .entity(*id)
                .map(|e| {
                    format!(
                        "{}  ({}/{})",
                        e.name(),
                        e.vitality.body,
                        e.vitality.max_body
                    )
                })
                .unwrap_or_else(|| "???".into());
            let marker = if i == index { "> " } else { "  " };
            let style = if i == index {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            lines.push(Line::styled(format!("{marker}{name}"), style));
        }
        lines.push(Line::from(""));
        lines.push(Line::styled(
            "Enter: confirmar | Esc: cancelar",
            Style::default().fg(Color::DarkGray),
        ));
        self.draw_modal(frame, area, title, lines, 55, 45);
    }

    fn draw_modal(
        &self,
        frame: &mut Frame,
        area: Rect,
        title: &str,
        lines: Vec<Line>,
        width_percent: u16,
        height_percent: u16,
    ) {
        let popup = centered_rect(width_percent, height_percent, area);
        frame.render_widget(Clear, popup);
        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!(" {title} "))
            .style(Style::default().bg(Color::Black).fg(Color::White));
        let inner = block.inner(popup);
        frame.render_widget(block, popup);
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .style(Style::default().bg(Color::Black)),
            inner,
        );
    }
}

fn direction_from_key(code: KeyCode) -> Option<MoveDirection> {
    match code {
        KeyCode::Up | KeyCode::Char('k') => Some(MoveDirection::North),
        KeyCode::Down | KeyCode::Char('j') => Some(MoveDirection::South),
        KeyCode::Right | KeyCode::Char('l') => Some(MoveDirection::East),
        KeyCode::Left | KeyCode::Char('h') => Some(MoveDirection::West),
        _ => None,
    }
}

fn enemy_symbol(enemy: &Entity) -> char {
    let key = crate::entity::enemy::normalize_race(&enemy.identity.race);
    match key.as_str() {
        "goblin" | "goblinboomerang" | "goblinpot" | "goblinarcher" => 'g',
        "orc" | "orcarcher" => 'o',
        "skeleton" | "skeletonarcher" => 's',
        "zombie" => 'z',
        "mummy" => 'm',
        "chaoswarrior" | "terrorwarrior" => 'c',
        "chaossorcerer" => 'C',
        "gargoyle" => 'G',
        "polarwarbear" => 'B',
        "ogrewarrior" | "ogrewarriorhard" | "ogrechampion" | "ogrechampionhard"
        | "ogrecommander" | "ogrecommanderhard" | "ogrelord" | "ogrelordhard" | "ogremercenary" => {
            'O'
        }
        _ => '?',
    }
}

fn enemy_style(enemy: &Entity) -> Style {
    let key = crate::entity::enemy::normalize_race(&enemy.identity.race);
    match key.as_str() {
        "gargoyle" | "polarwarbear" | "chaossorcerer" | "ogrelord" | "ogrelordhard" => {
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD)
        }
        "ogrewarrior" | "ogrewarriorhard" | "ogrechampion" | "ogrechampionhard"
        | "ogrecommander" | "ogrecommanderhard" | "ogremercenary" => Style::default()
            .fg(Color::LightRed)
            .add_modifier(Modifier::BOLD),
        _ => Style::default().fg(Color::LightRed),
    }
}

fn tone_style(tone: EventTone) -> Style {
    match tone {
        EventTone::Info => Style::default().fg(Color::Gray),
        EventTone::Good => Style::default().fg(Color::Green),
        EventTone::Bad => Style::default().fg(Color::Red),
        EventTone::Combat => Style::default().fg(Color::Yellow),
        EventTone::Magic => Style::default().fg(Color::Magenta),
        EventTone::System => Style::default().fg(Color::Cyan),
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1]);
    horizontal[1]
}
