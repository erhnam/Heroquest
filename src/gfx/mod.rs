pub mod assets;
pub mod audio;
pub mod dice_tray;
pub mod editor;
pub mod fx;
pub mod input;
pub mod item_icons;
pub mod map;
pub mod menu;
pub mod modals;
pub mod panels;
pub mod settings;
pub mod state;
pub mod theme;
pub mod toolbar;
pub mod ui;

use std::collections::VecDeque;

use crate::game::profile::{self, ProfileData};
use crate::game::{Event, GameState, Phase};
use macroquad::prelude::*;

use state::{Modal, UiState};

#[derive(Clone)]
enum Starter {
    /// Campaña arbitraria: la lista de misiones viaja con el perfil/partida.
    Missions {
        missions: Vec<String>,
        from: usize,
        card_pool: crate::game::CardPool,
    },
    Mission {
        path: String,
        card_pool: crate::game::CardPool,
    },
}

struct GameScreen {
    game: GameState,
    ui: UiState,
    starter: Starter,
    classes: Vec<String>,
    events: bool,
    /// Perfil de grupo al que se autoguarda la partida (si es una campaña).
    profile_path: Option<String>,
    profile_name: Option<String>,
    /// Estado del editor al que volver tras una prueba de misión (F6).
    return_editor: Option<Box<editor::EditorState>>,
}

impl GameScreen {
    fn start_with_heroes(
        starter: Starter,
        classes: &[String],
        events: bool,
    ) -> Result<Self, String> {
        let game = match &starter {
            Starter::Missions {
                missions,
                from,
                card_pool,
            } => GameState::from_missions_with_pool(
                missions.clone(),
                *from,
                classes,
                card_pool.clone(),
            )?,
            Starter::Mission { path, card_pool } => {
                GameState::single_mission_with_heroes_and_pool(path, classes, card_pool.clone())?
            }
        };
        let mut game = game;
        game.set_dungeon_events(events);
        // La UI espera a que el jugador vea sus tiradas antes de mover a Zargon.
        game.set_defer_enemy_phase(true);
        let mut ui = UiState::default();
        apply_settings(&mut ui);
        let mut settings = settings::load();
        if !settings.tutorial_seen {
            ui.tutorial_pending = true;
            settings.tutorial_seen = true;
            settings::save(&settings);
        }
        if let Some(intro) = game.board.map.intro.clone() {
            ui.notices.push_back(intro);
            ui.modal = Modal::Notice;
            ui.modal_guard_until = get_time() + 0.20;
        }
        // Efectos de `[EFFECT]` disparados al iniciar la misión (mensajes
        // configurables incluidos): se muestran como avisos modales tras la
        // introducción.
        let start_events = game.events.clone();
        panels::push_notices(&mut ui, &game, &start_events);
        ui.last_mission = Some(game.mission_index);
        ui.status = format!(
            "Turno de {}. Clic en enemigo: ver ficha. A y clic: atacar. Arrastra al héroe para mover.",
            game.current_hero()
                .map(|h| h.name().to_string())
                .unwrap_or_default()
        );
        // Las campañas crean un perfil de grupo; las misiones sueltas no.
        let is_campaign = !matches!(starter, Starter::Mission { .. });
        let (profile_path, profile_name) = if is_campaign {
            let name = profile::next_group_name();
            match profile::save_profile(&game, &name) {
                Ok(path) => (Some(path), Some(name)),
                Err(err) => {
                    eprintln!("No se pudo crear el perfil de grupo: {err}");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };
        Ok(Self {
            game,
            ui,
            starter,
            classes: classes.to_vec(),
            events,
            profile_path,
            profile_name,
            return_editor: None,
        })
    }

    fn restart(&self) -> Result<Self, String> {
        let mut fresh = Self::start_with_heroes(self.starter.clone(), &self.classes, self.events)?;
        // Al reiniciar (F2 o derrota) se conserva el mismo perfil: si la
        // construcción creó uno nuevo, se descarta ese archivo.
        if let Some(new_path) = fresh.profile_path.clone()
            && Some(&new_path) != self.profile_path.as_ref()
        {
            let _ = profile::delete_profile(&new_path);
        }
        fresh.profile_path = self.profile_path.clone();
        fresh.profile_name = self.profile_name.clone();
        fresh.return_editor = self.return_editor.clone();
        fresh.autosave();
        Ok(fresh)
    }

    fn autosave(&self) {
        if let (Some(path), Some(name)) = (&self.profile_path, &self.profile_name)
            && let Err(err) = profile::write_profile_at(path, name, &self.game)
        {
            eprintln!("No se pudo guardar el perfil: {err}");
        }
    }

    fn from_profile(data: ProfileData, game: GameState) -> Self {
        let classes: Vec<String> = game
            .board
            .living_heroes()
            .iter()
            .filter_map(|id| game.board.entity(*id))
            .map(|e| e.identity.class.clone())
            .collect();
        let starter = starter_from_game(&game);
        let events = game.dungeon.enabled;
        let mut ui = UiState::default();
        apply_settings(&mut ui);
        ui.last_mission = Some(game.mission_index);
        ui.status = format!(
            "Grupo {} recuperado en la misión {}/{}.",
            data.name,
            game.mission_index + 1,
            game.missions.len().max(1)
        );
        Self {
            game,
            ui,
            starter,
            classes,
            events,
            profile_path: Some(data.path),
            profile_name: Some(data.name),
            return_editor: None,
        }
    }
}

#[allow(clippy::large_enum_variant)]
enum Screen {
    Menu(menu::StartMenu),
    Profiles(menu::ProfilePicker),
    Campaigns(menu::CampaignPicker),
    Missions(menu::MissionBrowser),
    CardPool {
        path: String,
        picker: menu::CardPoolPicker,
    },
    Heroes {
        starter: Starter,
        picker: menu::HeroPicker,
    },
    Game(GameScreen),
    Editor(editor::EditorState),
}

fn apply_settings(ui: &mut UiState) {
    let settings = settings::load();
    ui.enemy_anim_dur = if settings.fast_zargon { 0.10 } else { 0.28 };
    ui.high_contrast = settings.high_contrast;
    ui.font_scale = settings.font_scale.clamp(0.8, 1.6);
    ui.colorblind = settings.colorblind;
    ui.reduce_motion = settings.reduce_motion;
    ui.control_scheme = settings.control_scheme;
    ui.volume = settings.volume.clamp(0.0, 1.0);
    ui.muted = settings.muted;
    ui.music = settings.music;
    ui.intangible_furniture = settings.intangible_furniture;
    audio::set_volume(ui.volume);
    audio::set_muted(ui.muted);
    audio::set_music_enabled(ui.music);
    menu::set_font_scale(ui.font_scale);
    theme::set_active(ui.high_contrast, ui.colorblind);
}

fn fresh_menu() -> menu::StartMenu {
    menu::StartMenu {
        index: 0,
        has_save: std::path::Path::new("savegame.json").exists(),
        has_profiles: !profile::list_profiles().is_empty(),
        fullscreen: false,
    }
}

/// Carga las fuentes del proyecto como fuente por defecto de Macroquad.
/// DejaVu cubre tildes, eñes, flechas y símbolos de interfaz.
fn install_fonts() {
    if let Ok(body) = macroquad::text::load_ttf_font_from_bytes(include_bytes!(
        "../../assets/fonts/DejaVuSans.ttf"
    )) {
        macroquad::text::set_default_font(body);
    }
    if let Ok(display) = macroquad::text::load_ttf_font_from_bytes(include_bytes!(
        "../../assets/fonts/DejaVuSerif-Bold.ttf"
    )) {
        menu::set_display_font(display);
    }
}

/// Bucle principal con menú, juego y editor. El motor no se toca: solo se
/// lee el estado y se emiten `Action`s.
pub async fn run() {
    install_fonts();
    // Pantalla de carga breve mientras Macroquad decodifica los PNG.
    let pal = theme::CLASSIC;
    clear_background(pal.void);
    let (sw, sh) = (screen_width(), screen_height());
    draw_rectangle(sw * 0.5 - 190.0, sh * 0.5 - 70.0, 380.0, 140.0, pal.panel);
    draw_rectangle_lines(
        sw * 0.5 - 190.0,
        sh * 0.5 - 70.0,
        380.0,
        140.0,
        2.0,
        pal.gold,
    );
    let loading = "HEROQUEST";
    let lw = measure_text(loading, None, 42, 1.0).width;
    draw_text(
        loading,
        sw * 0.5 - lw / 2.0,
        sh * 0.5 - 8.0,
        42.0,
        pal.gold_hi,
    );
    let sub = "Preparando la mazmorra…";
    let sw2 = measure_text(sub, None, 20, 1.0).width;
    draw_text(
        sub,
        sw * 0.5 - sw2 / 2.0,
        sh * 0.5 + 32.0,
        20.0,
        pal.parchment,
    );
    next_frame().await;
    let assets = assets::Assets::load().await;
    audio::init().await;
    let initial = settings::load();
    audio::set_volume(initial.volume);
    audio::set_muted(initial.muted);
    audio::set_music_enabled(initial.music);
    menu::set_font_scale(initial.font_scale.clamp(0.8, 1.6));
    theme::set_active(initial.high_contrast, initial.colorblind);
    let missing = assets.missing();
    if !missing.is_empty() {
        eprintln!("PNG no encontrados (fallback a letras): {missing:?}");
    }
    if std::env::var_os("ROLEGAME_ASSET_STATS").is_some() {
        eprintln!("Assets: {:?}", assets.stats());
    }
    // Arranca maximizado (ventana que ocupa la pantalla), sin pantalla completa.
    let (sw, sh) = macroquad::miniquad::window::screen_size();
    macroquad::window::request_new_screen_size((sw - 40.0).max(800.0), (sh - 90.0).max(600.0));
    let mut screen = Screen::Menu(fresh_menu());
    let mut fullscreen = false;
    loop {
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
            if let Screen::Menu(m) = &mut screen {
                m.fullscreen = fullscreen;
            }
        }
        let custom_cursor = matches!(
            &screen,
            Screen::Game(game)
                if game.ui.mode == state::InputMode::Attack
                    && game.game.phase == Phase::HeroTurn
                    && game.ui.modal == Modal::None
        );
        macroquad::input::show_mouse(!custom_cursor);
        ui::begin_frame(get_time(), 0.0, false);
        clear_background(theme::active().bg);
        let transition: Option<Screen> = match &mut screen {
            Screen::Menu(m) => start_frame(m, &assets),
            Screen::Profiles(p) => profiles_frame(p, &assets),
            Screen::Campaigns(p) => campaigns_frame(p, &assets),
            Screen::Missions(b) => missions_frame(b, &assets),
            Screen::CardPool { path, picker } => card_pool_frame(path, picker, &assets),
            Screen::Heroes { starter, picker } => heroes_frame(starter, picker, &assets),
            Screen::Game(game) => game_frame(game, &assets),
            Screen::Editor(ed) => editor_frame(ed, &assets),
        };
        if let Some(next) = transition {
            screen = next;
        }
        // Carga perezosa fuera del dibujo: el render solo encola rutas.
        assets.preload_pending();
        next_frame().await
    }
}

fn campaign_label(starter: &Starter) -> String {
    match starter {
        Starter::Missions { missions, from, .. } => {
            let key =
                profile::campaign_key_from_path(missions.first().map(String::as_str).unwrap_or(""));
            format!(
                "{} · desde la misión {}",
                profile::campaign_label(&key),
                from + 1
            )
        }
        Starter::Mission { path, .. } => {
            format!("Misión suelta · {}", menu::map_title(path))
        }
    }
}

fn heroes_screen(starter: Starter) -> Screen {
    Screen::Heroes {
        starter,
        picker: menu::HeroPicker {
            selected: vec![0, 1, 2, 3],
            cursor: 0,
            events_enabled: false,
        },
    }
}

/// Menú principal: transición según lo elegido.
fn start_frame(m: &mut menu::StartMenu, assets: &assets::Assets) -> Option<Screen> {
    use menu::StartChoice;
    match menu::draw_start(m, assets)? {
        StartChoice::Quit => std::process::exit(0),
        StartChoice::Profiles => Some(Screen::Profiles(menu::ProfilePicker {
            index: 0,
            confirm: None,
            rename: None,
        })),
        StartChoice::Campaigns => Some(Screen::Campaigns(menu::CampaignPicker {
            index: 0,
            scroll: 0,
            dragging_scroll: false,
            for_missions: false,
        })),
        StartChoice::Missions => Some(Screen::Campaigns(menu::CampaignPicker {
            index: 0,
            scroll: 0,
            dragging_scroll: false,
            for_missions: true,
        })),
        StartChoice::Load => match GameState::load_from("savegame.json") {
            Ok(mut game) => {
                game.set_defer_enemy_phase(true);
                let mut ui = UiState::default();
                apply_settings(&mut ui);
                ui.status = "Partida cargada.".to_string();
                let classes: Vec<String> = game
                    .board
                    .living_heroes()
                    .iter()
                    .filter_map(|id| game.board.entity(*id))
                    .map(|e| e.identity.class.clone())
                    .collect();
                let starter = starter_from_game(&game);
                let events = game.dungeon.enabled;
                Some(Screen::Game(GameScreen {
                    game,
                    ui,
                    starter,
                    classes,
                    events,
                    profile_path: None,
                    profile_name: None,
                    return_editor: None,
                }))
            }
            Err(err) => {
                eprintln!("No se pudo cargar: {err}");
                None
            }
        },
        StartChoice::Editor => Some(Screen::Editor(editor::EditorState::new_editor())),
    }
}

/// Cualquier partida cargada (perfil, guardado o expansión futura) conserva
/// su propia lista de misiones; no depende de constantes por campaña.
fn starter_from_game(game: &GameState) -> Starter {
    Starter::Missions {
        missions: game.missions.clone(),
        from: game.mission_index,
        card_pool: game.card_pool.clone(),
    }
}

fn profiles_frame(p: &mut menu::ProfilePicker, assets: &assets::Assets) -> Option<Screen> {
    use menu::ProfileChoice;
    match menu::draw_profiles(p, assets)? {
        ProfileChoice::Continue(path) => match profile::load_profile(&path) {
            Ok((data, game)) => {
                let mut data = data;
                data.path = path;
                Some(Screen::Game(GameScreen::from_profile(data, game)))
            }
            Err(err) => {
                eprintln!("No se pudo cargar el grupo: {err}");
                None
            }
        },
        ProfileChoice::Delete(path) => {
            if let Err(err) = profile::delete_profile(&path) {
                eprintln!("No se pudo borrar el grupo: {err}");
            }
            p.confirm = None;
            p.index = 0;
            None
        }
        ProfileChoice::NewGroup => Some(Screen::Campaigns(menu::CampaignPicker {
            index: 0,
            scroll: 0,
            dragging_scroll: false,
            for_missions: false,
        })),
        ProfileChoice::Back => Some(Screen::Menu(fresh_menu())),
    }
}

fn campaigns_frame(p: &mut menu::CampaignPicker, assets: &assets::Assets) -> Option<Screen> {
    use menu::CampaignChoice;
    let for_missions = p.for_missions;
    let origin = if for_missions {
        menu::MissionOrigin::Standalone
    } else {
        menu::MissionOrigin::NewGame
    };
    match menu::draw_campaigns(p, assets)? {
        CampaignChoice::Pick(campaign) => Some(Screen::Missions(menu::MissionBrowser {
            index: 0,
            scroll: 0,
            dragging_scroll: false,
            entries: Vec::new(),
            campaign: Some(campaign),
            origin,
        })),
        CampaignChoice::Back => Some(Screen::Menu(fresh_menu())),
    }
}

fn missions_frame(b: &mut menu::MissionBrowser, assets: &assets::Assets) -> Option<Screen> {
    use menu::{MissionChoice, MissionOrigin};
    let origin = b.origin;
    match menu::draw_missions(b, assets)? {
        MissionChoice::Cards(path) => Some(Screen::CardPool {
            picker: menu::CardPoolPicker::new(&path),
            path,
        }),
        MissionChoice::Pick(path) => {
            let starter = match (origin, &b.campaign) {
                (MissionOrigin::Standalone, _) | (_, None) => Starter::Mission {
                    card_pool: crate::game::CardPool::for_mission_path(&path),
                    path,
                },
                (_, Some(key)) => {
                    let missions = menu::campaign_missions(key);
                    let from = missions.iter().position(|p| *p == path).unwrap_or(0);
                    Starter::Missions {
                        missions,
                        from,
                        card_pool: crate::game::CardPool::for_campaign(key),
                    }
                }
            };
            Some(heroes_screen(starter))
        }
        MissionChoice::Back => match origin {
            MissionOrigin::Standalone => Some(Screen::Campaigns(menu::CampaignPicker {
                index: 0,
                scroll: 0,
                dragging_scroll: false,
                for_missions: true,
            })),
            MissionOrigin::NewGame => Some(Screen::Campaigns(menu::CampaignPicker {
                index: 0,
                scroll: 0,
                dragging_scroll: false,
                for_missions: false,
            })),
            MissionOrigin::InGame => Some(Screen::Menu(fresh_menu())),
        },
    }
}

fn card_pool_frame(
    path: &str,
    picker: &mut menu::CardPoolPicker,
    assets: &assets::Assets,
) -> Option<Screen> {
    use menu::CardPoolChoice;
    match menu::draw_card_pool(picker, assets)? {
        CardPoolChoice::Start(card_pool) => Some(heroes_screen(Starter::Mission {
            path: path.to_string(),
            card_pool,
        })),
        CardPoolChoice::Back => Some(Screen::Menu(fresh_menu())),
    }
}

fn heroes_frame(
    starter: &Starter,
    picker: &mut menu::HeroPicker,
    assets: &assets::Assets,
) -> Option<Screen> {
    use menu::HeroChoice;
    match menu::draw_heroes(picker, &campaign_label(starter), assets)? {
        HeroChoice::Back => Some(Screen::Menu(fresh_menu())),
        HeroChoice::Start(classes) => {
            match GameScreen::start_with_heroes(starter.clone(), &classes, picker.events_enabled) {
                Ok(game) => Some(Screen::Game(game)),
                Err(err) => {
                    eprintln!("No se pudo empezar: {err}");
                    None
                }
            }
        }
    }
}

/// Foto mínima de una entidad para la cabecera visual de enfrentamiento.
fn duel_side_for(entity: &crate::entity::Entity) -> state::DuelSide {
    let icon = if entity.is_hero() {
        assets::hero_icon(&entity.identity.class)
    } else {
        assets::monster_icon(&crate::entity::enemy::normalize_race(&entity.identity.race))
    };
    state::DuelSide {
        name: entity.name().to_string(),
        icon,
        body: entity.vitality.body,
        max_body: entity.vitality.max_body,
        dice: 0,
        is_hero: entity.is_hero(),
        pos: (entity.position.x, entity.position.y),
    }
}

/// Completa un lado del enfrentamiento con los datos capturados antes de
/// resolver la acción; si faltan (tests/eventos antiguos), usa el nombre.
fn duel_side_lookup(
    sides: Option<&std::collections::HashMap<crate::entity::EntityId, state::DuelSide>>,
    id: crate::entity::EntityId,
    fallback_name: &str,
    dice: u8,
) -> state::DuelSide {
    let mut side = sides
        .and_then(|m| m.get(&id))
        .cloned()
        .unwrap_or(state::DuelSide {
            name: fallback_name.to_string(),
            icon: None,
            body: 0,
            max_body: 0,
            dice,
            is_hero: false,
            pos: (-1, -1),
        });
    if side.name.is_empty() {
        side.name = fallback_name.to_string();
    }
    side.dice = dice;
    side
}

/// Convierte los eventos con tirada en lanzamientos para la bandeja: el
/// jugador pulsa ¡TIRAR! y ve caer las caras reales antes del registro.
fn dice_rolls_for(
    events: &[Event],
    sides: Option<&std::collections::HashMap<crate::entity::EntityId, state::DuelSide>>,
    sides_after: Option<&std::collections::HashMap<crate::entity::EntityId, state::DuelSide>>,
) -> VecDeque<state::DiceRoll> {
    use state::{DiceFaceView, DiceRoll};
    let mut rolls = VecDeque::new();
    let mut moves = 0usize;
    let rolled_spells: std::collections::HashSet<&str> = events
        .iter()
        .filter_map(|e| match e {
            Event::SpellRoll { spell, .. } => Some(spell.as_str()),
            _ => None,
        })
        .collect();
    for event in events {
        if matches!(event, Event::MonsterMoved { .. }) {
            moves += 1;
        }
        match event {
            Event::TurnStarted {
                name,
                movement,
                move_faces,
                ..
            } => {
                if !move_faces.is_empty() {
                    let faces: Vec<DiceFaceView> =
                        move_faces.iter().map(|d| DiceFaceView::Red(*d)).collect();
                    rolls.push_back(DiceRoll {
                        after_steps: moves,
                        title: format!("Movimiento de {name} ({} dados)", move_faces.len()),
                        faces,
                        faces2: Vec::new(),
                        faces2_slots: 0,
                        result: format!("Mueves {movement}."),
                        duel: None,
                    });
                }
            }
            Event::PotionDrunk {
                name,
                potion,
                text,
                roll: Some(roll),
                ..
            } => {
                let titulo = crate::game::cartas::titulo_o(potion, potion);
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: format!("{name} bebe {titulo}"),
                    faces: vec![DiceFaceView::Red(*roll)],
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: text.clone(),
                    duel: None,
                });
            }
            Event::AttackResolved {
                attacker,
                attacker_name,
                defender,
                defender_name,
                attack_dice,
                attack_hits,
                attack_faces,
                defense_dice,
                defense_blocks,
                defense_faces,
                defender_is_hero: _,
                damage,
                killed,
                blunt,
                stunned,
                ..
            } => {
                let attack_faces: Vec<DiceFaceView> = attack_faces
                    .iter()
                    .map(|f| DiceFaceView::Combat(*f))
                    .collect();
                let defense_faces: Vec<DiceFaceView> = defense_faces
                    .iter()
                    .map(|f| DiceFaceView::Combat(*f))
                    .collect();
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: format!(
                        "Enfrentamiento: {attacker_name} ({attack_dice}) vs {defender_name} ({defense_dice})"
                    ),
                    faces: attack_faces,
                    faces2: defense_faces,
                    faces2_slots: *defense_dice as usize,
                    result: {
                        let hits = if *blunt { "impactos" } else { "calaveras" };
                        let mut text = format!(
                            "{attack_hits} {hits} · {defense_blocks} bloqueos. Daño: {damage}."
                        );
                        if *stunned {
                            text.push_str(" ¡Aturdido!");
                        }
                        if *killed {
                            text.push_str(&format!(" ¡{defender_name} eliminado!"));
                        }
                        text
                    },
                    duel: Some(state::DuelInfo {
                        attacker: duel_side_lookup(sides, *attacker, attacker_name, *attack_dice),
                        defender: duel_side_lookup(sides, *defender, defender_name, *defense_dice),
                        damage: *damage,
                        killed: *killed,
                        attacker_role: "Ataque",
                        defender_role: "Defensa",
                    }),
                });
            }
            Event::TrapTriggered {
                name,
                kind,
                damage,
                dodged,
                faces,
                ..
            } => {
                if !faces.is_empty() {
                    let faces: Vec<DiceFaceView> =
                        faces.iter().map(|f| DiceFaceView::Combat(*f)).collect();
                    rolls.push_back(DiceRoll {
                        after_steps: moves,
                        title: format!(
                            "¡Trampa de {}! ({name})",
                            crate::game::event::trap_name(*kind)
                        ),
                        faces,
                        faces2: Vec::new(),
                        faces2_slots: 0,
                        result: if *dodged {
                            "¡Esquivada!".into()
                        } else {
                            format!("{damage} de daño.")
                        },
                        duel: None,
                    });
                }
            }
            Event::TrapDisarmed { name, face, .. } => {
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: format!("{name} desactiva la trampa"),
                    faces: vec![DiceFaceView::Combat(*face)],
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: "¡Desactivada!".into(),
                    duel: None,
                });
            }
            Event::TrapDisarmFailed {
                name, face, damage, ..
            } => {
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: format!("{name} falla al desactivar"),
                    faces: vec![DiceFaceView::Combat(*face)],
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: format!("La trampa se dispara: {damage} de daño."),
                    duel: None,
                });
            }
            Event::DungeonEventCheck {
                roll,
                threshold,
                drawn,
                ..
            } => {
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: "Dado de eventos de Zargon".to_string(),
                    faces: vec![DiceFaceView::Red(*roll)],
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: if *drawn {
                        format!("{roll} (umbral {threshold}): ¡se roba carta!")
                    } else {
                        format!("{roll} (umbral {threshold}): no ocurre nada.")
                    },
                    duel: None,
                });
            }
            Event::DungeonRedRoll {
                title,
                faces,
                result,
            } => {
                let faces: Vec<DiceFaceView> =
                    faces.iter().map(|d| DiceFaceView::Red(*d)).collect();
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: title.clone(),
                    faces,
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: result.clone(),
                    duel: None,
                });
            }
            Event::JumpRoll {
                name,
                faces,
                success,
                ..
            } => {
                let faces: Vec<DiceFaceView> =
                    faces.iter().map(|f| DiceFaceView::Combat(*f)).collect();
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: format!("Salto de {name}"),
                    faces,
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: if *success {
                        "¡Salta la trampa!".into()
                    } else {
                        "Falla el salto: cae en la trampa.".into()
                    },
                    duel: None,
                });
            }
            Event::SpellCast {
                caster,
                caster_name,
                spell,
                target_name,
                target_pos,
                text,
            } => {
                // Los hechizos con tirada ya tienen su propia bandeja; el
                // resto de hechizos/pergaminos dirigidos se muestran también
                // como enfrentamiento con su objetivo.
                if !rolled_spells.contains(spell.as_str())
                    && let (Some(tname), Some(tpos)) = (target_name.as_deref(), target_pos)
                {
                    let target = sides.and_then(|m| {
                        m.iter()
                            .find(|(_, s)| s.pos == (tpos.x, tpos.y) && s.name == tname)
                            .map(|(id, s)| (*id, s.clone()))
                    });
                    if let Some((target_id, mut defender)) = target
                        && target_id != *caster
                    {
                        defender.dice = 0;
                        let attacker = duel_side_lookup(sides, *caster, caster_name, 0);
                        let (damage, killed) = match sides_after {
                            Some(after) => match after.get(&target_id) {
                                Some(post) => {
                                    (defender.body.saturating_sub(post.body), post.body == 0)
                                }
                                None => (defender.body.max(1), true),
                            },
                            None => (0, false),
                        };
                        rolls.push_back(DiceRoll {
                            after_steps: moves,
                            title: format!("{spell} ({caster_name})"),
                            faces: Vec::new(),
                            faces2: Vec::new(),
                            faces2_slots: 0,
                            result: text.clone(),
                            duel: Some(state::DuelInfo {
                                attacker,
                                defender,
                                damage,
                                killed,
                                attacker_role: "Lanzador",
                                defender_role: "Objetivo",
                            }),
                        });
                    }
                }
            }
            Event::SpellRoll {
                caster_name,
                spell,
                faces,
                result,
                caster,
                target,
                target_name,
                damage,
                killed,
            } => {
                let dice_count = faces.len() as u8;
                let faces: Vec<DiceFaceView> =
                    faces.iter().map(|d| DiceFaceView::Red(*d)).collect();
                let duel = match (caster, target) {
                    (Some(caster_id), Some(target_id)) => Some(state::DuelInfo {
                        attacker: duel_side_lookup(sides, *caster_id, caster_name, 0),
                        defender: duel_side_lookup(
                            sides,
                            *target_id,
                            target_name.as_deref().unwrap_or("Objetivo"),
                            dice_count,
                        ),
                        damage: *damage,
                        killed: *killed,
                        attacker_role: "Lanzador",
                        defender_role: "Resistencia",
                    }),
                    _ => None,
                };
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: format!("{spell} ({caster_name})"),
                    faces,
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: result.clone(),
                    duel,
                });
            }
            Event::DungeonDiceRoll {
                title,
                faces,
                result,
            } => {
                let faces: Vec<DiceFaceView> =
                    faces.iter().map(|f| DiceFaceView::Combat(*f)).collect();
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: title.clone(),
                    faces,
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: result.clone(),
                    duel: None,
                });
            }
            Event::ExitRoll {
                faces,
                total,
                success,
            } => {
                let faces: Vec<DiceFaceView> =
                    faces.iter().map(|d| DiceFaceView::Red(*d)).collect();
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: "Salida de la escalera mágica (2 dados rojos)".to_string(),
                    faces,
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result: if *success {
                        format!("{total}: ¡salís de la misión!")
                    } else {
                        format!("{total}: hace falta 2 o 12.")
                    },
                    duel: None,
                });
            }
            Event::TeleportRoll {
                name,
                faces,
                total,
                to,
            } => {
                let faces: Vec<DiceFaceView> =
                    faces.iter().map(|d| DiceFaceView::Red(*d)).collect();
                let result = match to {
                    Some(pos) => {
                        format!("{total}: puerta mágica a ({},{})", pos.x, pos.y)
                    }
                    None => format!("{total}: no hay casilla con ese número"),
                };
                rolls.push_back(DiceRoll {
                    after_steps: moves,
                    title: format!("Puerta mágica de {name} (2 dados rojos)"),
                    faces,
                    faces2: Vec::new(),
                    faces2_slots: 0,
                    result,
                    duel: None,
                });
            }
            _ => {}
        }
    }
    rolls
}

/// Abre el modal que toque solo cuando no hay animaciones ni dados pendientes.
pub(super) fn open_ready_modal(game: &GameState, ui: &mut UiState) {
    if ui.modal != Modal::None
        || !ui.dice_queue.is_empty()
        || !ui.spell_fx.is_empty()
        || ui.enemy_busy()
        || ui.hero_busy()
    {
        return;
    }
    if matches!(game.phase, Phase::Shop) {
        ui.modal = Modal::Shop {
            item: 0,
            hero_pos: 0,
            filter: crate::gfx::state::ShopFilter::All,
            selling: false,
        };
    } else if matches!(game.phase, Phase::Victory | Phase::Defeat) {
        ui.modal = if game.pending_reward_potion_hero().is_some() {
            Modal::RewardPotion
        } else {
            Modal::GameOver
        };
    } else if game.pending_card_info().is_some() {
        ui.modal = Modal::Card;
        // Evita que un Enter/clic que venía de cerrar la tirada anterior
        // descarte la carta en el mismo frame en que aparece.
        ui.modal_guard_until = macroquad::time::get_time() + 0.20;
    } else if !ui.notices.is_empty() {
        ui.modal = Modal::Notice;
        ui.modal_guard_until = macroquad::time::get_time() + 0.20;
    } else if matches!(game.phase, Phase::EventChoice) {
        ui.modal = Modal::EventChoice;
        ui.modal_index = 0;
    } else if matches!(game.phase, Phase::MissionChoice) {
        ui.modal = Modal::MissionChoice;
        ui.modal_index = 0;
    }
}

/// Resuelve una acción (o la fase de Zargon aplazada) y reparte los eventos
/// entre la bandeja de dados, el registro y las animaciones enemigas.
fn resolve_batch(game: &mut GameState, ui: &mut UiState, action: Option<crate::Action>) -> bool {
    // Foto de los enemigos vivos antes de resolver: los que mueran se
    // mantienen dibujados hasta que el jugador vea su tirada.
    let before: Vec<_> = game
        .board
        .entities
        .iter()
        .filter(|e| e.is_enemy() && e.is_alive())
        .map(|e| {
            (
                e.id,
                e.position.x,
                e.position.y,
                e.identity.race.clone(),
                e.identity.class.clone(),
                e.name().to_string(),
            )
        })
        .collect();
    // Retratos y vida antes de resolver: si el defensor muere en el ataque
    // queremos seguir mostrando su icono con su barra y la X roja.
    let duel_sides: std::collections::HashMap<crate::entity::EntityId, state::DuelSide> = game
        .board
        .entities
        .iter()
        .map(|e| (e.id, duel_side_for(e)))
        .collect();
    // Las búsquedas siempre deben responder con un modal, también cuando
    // se bloquean (monstruos en la habitación, acción ya usada, etc.).
    let is_search = action.as_ref().is_some_and(|action| {
        matches!(
            action,
            crate::game::Action::SearchTreasure
                | crate::game::Action::SearchSecretDoors
                | crate::game::Action::SearchTraps
        )
    });
    let resolving_card = action
        .as_ref()
        .is_some_and(|a| matches!(a, crate::Action::ResolveCard));
    let visual_map_before = game.board.map.clone();
    let step_hero_before = match &action {
        Some(crate::Action::Step(_)) => game.current_hero().map(|h| (h.id, h.position)),
        _ => None,
    };
    let events = match action {
        Some(action) => game.apply(action),
        None => game.run_pending_enemy_phase(),
    };
    // Una evasión de trampa que deja al héroe en su casilla (Exploradora /
    // Amazona) no debe consumir los pasos restantes de un arrastre: el
    // siguiente Step volvería a intentar entrar en la misma casilla.
    let stop_queued_steps = step_hero_before.is_some_and(|(id, pos)| {
        game.board.entity(id).is_some_and(|e| e.position == pos)
            && events
                .iter()
                .any(|e| matches!(e, Event::TrapTriggered { dodged: true, .. }))
    });
    audio::play_events(&events);
    // El haz de hechizo se crea ya, antes de la bandeja de dados y de la fase
    // de Zargon, para que se vea llegar antes de que el objetivo desaparezca.
    panels::push_spell_fx(ui, game, &events);
    if is_search {
        for event in &events {
            if let Event::Blocked { reason, .. } = event
                && !ui.notices.contains(reason)
            {
                ui.notices.push_back(reason.clone());
            }
        }
    }
    if events
        .iter()
        .any(|e| matches!(e, Event::MonsterTurnStarted | Event::MonsterMoved { .. }))
    {
        // Cada lote de Zargon puede traer los pasos de un solo monstruo:
        // reiniciar aquí evita que una tirada se adelante a su movimiento.
        ui.enemy_steps_done = 0;
    }
    for event in &events {
        if let Event::MonsterMoved {
            enemy, from, to, ..
        } = event
        {
            ui.enemy_queue.push_back(state::EnemyStep {
                id: *enemy,
                from: (from.x, from.y),
                to: (to.x, to.y),
            });
        }
    }
    // Pasos de héroes: se animan en cola para que un arrastre largo se vea
    // casilla a casilla en vez de saltar de golpe al destino final.
    for event in &events {
        if let Event::Moved { hero, from, to, .. } = event {
            ui.hero_queue.push_back(state::EnemyStep {
                id: *hero,
                from: (from.x, from.y),
                to: (to.x, to.y),
            });
        }
    }
    let duel_sides_after: std::collections::HashMap<crate::entity::EntityId, state::DuelSide> =
        game.board
            .entities
            .iter()
            .map(|e| (e.id, duel_side_for(e)))
            .collect();
    let mut rolls = dice_rolls_for(&events, Some(&duel_sides), Some(&duel_sides_after));
    // Un enemigo muerto por un hechizo también debe seguir dibujado mientras
    // el haz llega, aunque la tirada no se muestre.
    let spell_targets: Vec<&str> = events
        .iter()
        .filter_map(|e| match e {
            Event::SpellCast { target_name, .. } => target_name.as_deref(),
            _ => None,
        })
        .collect();
    for (id, x, y, race, class, name) in before {
        let still = game.board.entity(id).is_some_and(|e| e.is_alive());
        let killed_by_spell = spell_targets.iter().any(|target| *target == name);
        if !still && (!rolls.is_empty() || killed_by_spell) {
            ui.dead_ghosts.push((id, x, y, race, class));
        }
    }
    if rolls.is_empty() {
        if let Some(event) = events.last() {
            ui.status = panels::clean(&event.text());
        }
        panels::push_log(ui, &events);
        let enemy_spell_cast = events.iter().any(|e| {
            matches!(e, Event::SpellCast { caster, .. }
                if game.board.entity(*caster).is_some_and(|c| c.is_enemy()))
        });
        if !resolving_card || enemy_spell_cast {
            panels::push_notices(ui, game, &events);
        }
        panels::push_events(ui, game, &events);
    } else {
        ui.dice_history.extend(rolls.iter().cloned());
        if ui.dice_history.len() > 24 {
            let excess = ui.dice_history.len() - 24;
            ui.dice_history.drain(0..excess);
        }
        ui.dice_queue.append(&mut rolls);
        ui.pending_map = Some(visual_map_before);
        ui.pending_commit_silent = resolving_card;
        ui.pending_commit.extend(events);
    }
    if ui.dice_queue.is_empty() {
        open_ready_modal(game, ui);
    }
    stop_queued_steps
}

/// Placa superior del objetivo, sin solaparse con el indicador de zoom.
fn draw_objective_plate(game: &GameState, ui_state: &UiState) {
    let pal = theme::palette(ui_state.high_contrast, ui_state.colorblind);
    let side_panel = if ui_state.debug_revealed { 340.0 } else { 10.0 };
    // Mismo ancho que `map::draw_map_view_pill`; si no cabe, ocupa todo el ancho útil.
    let zoom_x = screen_width() - side_panel - 248.0 - 8.0;
    let right = if zoom_x >= 120.0 {
        zoom_x - 8.0
    } else {
        screen_width() - side_panel - 8.0
    };
    let max_w = (right - 10.0).max(120.0);
    let base = 14u16;
    let px = menu::scaled(base as f32);
    let text = format!("Objetivo: {}", game.objective_text());
    let fitted = menu::ellipsis(&text, (max_w - 24.0).max(40.0), base);
    let tw = measure_text(&fitted, None, px.round() as u16, 1.0).width;
    let w = (tw + 24.0).min(max_w);
    let h = (px + 12.0).max(26.0);
    let rect = Rect::new(10.0, toolbar::TOP_H + 4.0, w, h);
    ui::beveled_panel(rect, pal.panel, pal.bronze, false);
    draw_rectangle(rect.x + 1.0, rect.y + 1.0, 3.0, rect.h - 2.0, pal.gold);
    let d = measure_text(&fitted, None, px.round() as u16, 1.0);
    draw_text(
        &fitted,
        rect.x + 13.0,
        rect.y + rect.h * 0.5 + d.height * 0.5 - px * 0.16,
        px,
        pal.gold_hi,
    );
}

/// Avisos breves no bloqueantes en la esquina inferior izquierda, con
/// entrada/salida suave (sin desplazar ni bloquear clics del tablero).
fn draw_toasts(ui: &UiState) {
    if ui.toasts.is_empty() || ui.modal != Modal::None {
        return;
    }
    let pal = theme::palette(ui.high_contrast, ui.colorblind);
    let now = get_time();
    let reduce = ui.reduce_motion;
    let max_w = (screen_width() * 0.42).clamp(240.0, 520.0);
    let mut y = screen_height() - 98.0;
    for toast in ui.toasts.iter().rev() {
        let lines = menu::wrap_all(&toast.text, max_w - 28.0, 15);
        let shown: Vec<String> = lines.into_iter().take(3).collect();
        let h = shown.len() as f32 * 20.0 + 14.0;
        let (fade, slide) = if reduce {
            (1.0, 0.0)
        } else {
            let in_k = ((now - toast.born_at) / 0.16).clamp(0.0, 1.0) as f32;
            let out_k = ((toast.until - now) / 0.22).clamp(0.0, 1.0) as f32;
            let k = in_k.min(out_k);
            (k, (1.0 - in_k) * -18.0)
        };
        y -= h;
        if y < toolbar::TOP_H + 40.0 {
            break;
        }
        if fade <= 0.001 {
            y -= 6.0;
            continue;
        }
        let r = Rect::new(10.0 + slide, y, max_w, h);
        ui::beveled_panel(
            r,
            theme::with_alpha(pal.panel, fade),
            theme::with_alpha(if toast.danger { pal.danger } else { pal.bronze }, fade),
            false,
        );
        draw_rectangle(
            r.x + 1.0,
            r.y + 1.0,
            3.0,
            r.h - 2.0,
            theme::with_alpha(if toast.danger { pal.danger } else { pal.gold }, fade),
        );
        for (i, line) in shown.iter().enumerate() {
            menu::text(
                line,
                r.x + 14.0,
                r.y + 20.0 + i as f32 * 20.0,
                15.0,
                theme::with_alpha(pal.text, fade),
            );
        }
        y -= 6.0;
    }
}

/// Banda inferior con el mensaje de estado, con hasta dos líneas y elipsis.
/// Al cambiar el texto hace un crossfade breve (estático con reduce_motion).
fn draw_status_plate(ui_state: &UiState) {
    if ui_state.status.trim().is_empty() {
        return;
    }
    let pal = theme::palette(ui_state.high_contrast, ui_state.colorblind);
    let side_panel = if ui_state.debug_revealed { 340.0 } else { 10.0 };
    let max_w = (screen_width() - side_panel - 20.0).max(140.0);
    let base = 14u16;
    let px = menu::scaled(base as f32);
    let line_h = px + 5.0;
    let inner_max = (max_w - 28.0).max(40.0);
    let lines = menu::wrap_all(&ui_state.status, inner_max, base);
    let mut shown: Vec<String> = lines.iter().take(2).cloned().collect();
    if lines.len() > 2
        && let Some(last) = shown.last_mut()
    {
        let rest = lines[2..].join(" ");
        *last = menu::ellipsis(&format!("{last} {rest}"), inner_max, base);
    }
    for line in &mut shown {
        *line = menu::ellipsis(line, inner_max, base);
    }
    if shown.is_empty() {
        return;
    }
    let max_line_w = shown
        .iter()
        .map(|l| measure_text(l, None, px.round() as u16, 1.0).width)
        .fold(0.0, f32::max);
    let w = (max_line_w.min(inner_max) + 28.0).min(max_w);
    let h = shown.len() as f32 * line_h + 12.0;
    let y = (screen_height() - h - 8.0).max(toolbar::TOP_H + 8.0);
    let rect = Rect::new(10.0, y, w, h);
    ui::beveled_panel(rect, pal.panel, pal.bronze, false);
    draw_rectangle(rect.x + 1.0, rect.y + 1.0, 3.0, rect.h - 2.0, pal.gold);
    // Crossfade del texto anterior si acaba de cambiar.
    let k = if ui_state.reduce_motion {
        1.0
    } else {
        state::anim_progress(get_time(), ui_state.status_changed_at, 0.14)
    };
    if k < 1.0 && !ui_state.status_prev.trim().is_empty() {
        let prev_lines = menu::wrap_all(&ui_state.status_prev, inner_max, base);
        let prev_shown: Vec<String> = prev_lines.into_iter().take(2).collect();
        for (i, line) in prev_shown.iter().enumerate() {
            let line = menu::ellipsis(line, inner_max, base);
            let d = measure_text(&line, None, px.round() as u16, 1.0);
            let cy = rect.y + 6.0 + line_h * (i as f32 + 0.5);
            draw_text(
                &line,
                rect.x + 14.0,
                cy + d.height * 0.5 - px * 0.16,
                px,
                theme::with_alpha(pal.text_muted, 1.0 - k),
            );
        }
    }
    for (i, line) in shown.iter().enumerate() {
        let d = measure_text(line, None, px.round() as u16, 1.0);
        let cy = rect.y + 6.0 + line_h * (i as f32 + 0.5);
        draw_text(
            line,
            rect.x + 14.0,
            cy + d.height * 0.5 - px * 0.16,
            px,
            theme::with_alpha(pal.text, k),
        );
    }
}

/// Un frame de partida. Devuelve la pantalla siguiente si hay transición.
fn game_frame(screen: &mut GameScreen, assets: &assets::Assets) -> Option<Screen> {
    if let Some(exit) = screen.ui.pending_exit.take() {
        match exit {
            state::PendingExit::Quit => std::process::exit(0),
            state::PendingExit::Menu => {
                return Some(match screen.return_editor.take() {
                    Some(ed) => Screen::Editor(*ed),
                    None => Screen::Menu(fresh_menu()),
                });
            }
            state::PendingExit::Missions => {
                let campaign = match &screen.starter {
                    Starter::Missions { missions, .. } => Some(profile::campaign_key_from_path(
                        missions.first().map(String::as_str).unwrap_or(""),
                    )),
                    Starter::Mission { .. } => None,
                };
                return Some(Screen::Missions(menu::MissionBrowser {
                    index: 0,
                    scroll: 0,
                    dragging_scroll: false,
                    entries: Vec::new(),
                    campaign,
                    origin: menu::MissionOrigin::InGame,
                }));
            }
        }
    }
    theme::set_active(screen.ui.high_contrast, screen.ui.colorblind);
    screen.ui.tick_toasts();
    // F2: interruptor de depuración. Al revelar recarga la misión del disco
    // (para ver cambios del mapa sin salir); al pulsar de nuevo, oculta.
    if is_key_pressed(KeyCode::F2) {
        if screen.ui.debug_revealed {
            for row in screen.game.board.map.visible.iter_mut() {
                row.fill(false);
            }
            for (i, a) in screen.game.board.map.active_rooms.iter_mut().enumerate() {
                *a = i == 0;
            }
            for e in screen.game.board.entities.iter_mut() {
                if e.is_enemy() {
                    e.active = false;
                }
            }
            screen.game.board.update_visibility();
            screen.ui.debug_revealed = false;
            screen.ui.debug_coords = false;
            screen.ui.clear_visual_memory();
            screen.ui.status =
                "Depuración desactivada: el panel vuelve a mostrar solo objetivo y controles."
                    .to_string();
        } else {
            if let Ok(fresh) = screen.restart() {
                screen.game = fresh.game;
            }
            screen.ui.close_modal();
            screen.ui.dice_queue.clear();
            screen.ui.pending_commit.clear();
            screen.ui.pending_commit_silent = false;
            screen.ui.pending_map = None;
            screen.ui.dead_ghosts.clear();
            screen.ui.enemy_queue.clear();
            screen.ui.enemy_anim = None;
            screen.ui.hero_queue.clear();
            screen.ui.hero_anim = None;
            screen.ui.pending.clear();
            screen.ui.move_tray = None;
            screen.ui.notices.clear();
            screen.ui.effect_notice_text = None;
            screen.game.board.debug_reveal_all();
            screen.game.board.update_visibility();
            screen.ui.clear_visual_memory();
            screen.ui.debug_revealed = true;
            screen.ui.debug_coords = true;
            screen.ui.status =
                "DEPURACIÓN: misión recargada y mapa revelado (F2 de nuevo oculta).".to_string();
        }
        return None;
    }

    if screen.ui.want_missions {
        screen.ui.want_missions = false;
        let campaign = match &screen.starter {
            Starter::Missions { missions, .. } => Some(profile::campaign_key_from_path(
                missions.first().map(String::as_str).unwrap_or(""),
            )),
            Starter::Mission { .. } => None,
        };
        return Some(Screen::Missions(menu::MissionBrowser {
            index: 0,
            scroll: 0,
            dragging_scroll: false,
            entries: Vec::new(),
            campaign,
            origin: menu::MissionOrigin::InGame,
        }));
    }
    let mut dirty = false;
    let game = &mut screen.game;
    let ui = &mut screen.ui;
    game.board.intangible_furniture = ui.intangible_furniture;
    // Carta de evento pendiente de decisión (tras terminar animaciones/dados).
    open_ready_modal(game, ui);
    // Al empezar la misión, el Elfo y el Sacerdote Guerrero eligen magia.
    if ui.modal == Modal::None
        && matches!(game.phase, Phase::HeroTurn)
        && ui.pending.is_empty()
        && ui.notices.is_empty()
    {
        if game.needs_elf_choice().is_some() {
            ui.modal = Modal::ElfChoice;
            ui.modal_index = 0;
        } else if game.needs_mage_choice().is_some() {
            ui.modal = Modal::MageChoice;
            ui.mage_selection.clear();
            ui.modal_index = 0;
        } else if let Some(hero) = game.needs_prayer_choice() {
            ui.modal = Modal::PrayerChoice;
            ui.prayer_hero = Some(hero);
            ui.prayer_selection.clear();
            ui.modal_index = 0;
        } else if ui.tutorial_pending && ui.notices.is_empty() && ui.pending.is_empty() {
            ui.tutorial_pending = false;
            ui.modal = Modal::Tutorial { step: 0 };
            ui.modal_guard_until = get_time() + 0.20;
        }
    }
    // Nueva misión (campaña): presenta su introducción antes de jugar.
    if ui.last_mission != Some(game.mission_index) {
        ui.last_mission = Some(game.mission_index);
        dirty = true;
        ui.undo_stack.clear();
        ui.journal_notes.clear();
        ui.hints_revealed = 0;
        ui.journal_tab = 0;
        ui.map_zoom = 1.0;
        ui.map_pan = (0.0, 0.0);
        ui.map_pan_drag_last = None;
        ui.clear_visual_memory();
        if let Some(intro) = game.board.map.intro.clone() {
            ui.notices.push_back(intro);
            ui.modal = Modal::Notice;
            ui.modal_guard_until = get_time() + 0.20;
            ui.status = "Lee la introducción de la misión.".to_string();
        }
        // Mensajes de efectos `inicio` de la misión recién cargada.
        let start_events = game.events.clone();
        panels::push_notices(ui, game, &start_events);
    }
    map::update_camera(ui, game);
    let side_panel = if ui.debug_revealed { 340.0 } else { 10.0 };
    let layout = map::layout_for_view(
        game.board.map.width,
        game.board.map.height,
        side_panel,
        ui.map_zoom,
        ui.map_pan,
    );

    if matches!(game.phase, Phase::Victory | Phase::Defeat) {
        if game.phase == Phase::Victory && game.pending_reward_potion_hero().is_some() {
            if ui.modal == Modal::None {
                ui.modal = Modal::RewardPotion;
                ui.modal_index = 0;
            }
        } else {
            if !matches!(ui.modal, Modal::ConfirmExit { .. }) {
                ui.modal = Modal::GameOver;
            }
            if is_key_pressed(KeyCode::R) || ui.pending_restart {
                ui.pending_restart = false;
                if let Ok(fresh) = screen.restart() {
                    *screen = fresh;
                }
                return None;
            }
            if is_key_pressed(KeyCode::Q) && ui.modal == Modal::GameOver {
                return Some(match screen.return_editor.take() {
                    Some(ed) => Screen::Editor(*ed),
                    None => Screen::Menu(fresh_menu()),
                });
            }
        }
    }
    if ui.want_menu {
        ui.want_menu = false;
        return Some(match screen.return_editor.take() {
            Some(ed) => Screen::Editor(*ed),
            None => Screen::Menu(fresh_menu()),
        });
    }
    if is_key_pressed(KeyCode::F9) {
        match GameState::load_from("savegame.json") {
            Ok(mut loaded) => {
                loaded.set_defer_enemy_phase(true);
                screen.game = loaded;
                screen.ui.close_modal();
                screen.ui.enemy_queue.clear();
                screen.ui.enemy_anim = None;
                screen.ui.hero_queue.clear();
                screen.ui.hero_anim = None;
                screen.ui.undo_stack.clear();
                screen.ui.journal_notes.clear();
                screen.ui.hints_revealed = 0;
                screen.ui.journal_tab = 0;
                screen.ui.effect_notice_text = None;
                screen.ui.map_zoom = 1.0;
                screen.ui.map_pan = (0.0, 0.0);
                screen.ui.map_pan_drag_last = None;
                screen.ui.clear_visual_memory();
                screen.ui.status = "Partida cargada.".to_string();
            }
            Err(err) => screen.ui.status = format!("No se pudo cargar: {err}"),
        }
        return None;
    }

    // 1. Input → como mucho una Action por frame. Mientras hay dados por
    // ver, el input queda bloqueado en la bandeja.
    let mut pending = Vec::new();
    if ui.modal != Modal::Dice
        && ui.dice_queue.is_empty()
        && !ui.enemy_busy()
        && !ui.hero_busy()
        && !game.has_pending_enemy_phase()
    {
        if let Some(action) = input::poll(ui, game, &layout) {
            pending.push(action);
        }
        while let Some(action) = ui.pending.pop_front() {
            pending.push(action);
        }
    }

    // Deshacer la última acción del jugador mediante una instantánea.
    if ui.want_undo {
        ui.want_undo = false;
        if let Some(entry) = ui.undo_stack.pop() {
            match GameState::from_save_data(entry.data) {
                Ok(mut restored) => {
                    restored.set_defer_enemy_phase(true);
                    *game = restored;
                    ui.log_view = entry.log_view;
                    ui.close_modal();
                    ui.dice_queue.clear();
                    ui.pending_commit.clear();
                    ui.pending_commit_silent = false;
                    ui.pending_map = None;
                    ui.dead_ghosts.clear();
                    ui.enemy_queue.clear();
                    ui.enemy_anim = None;
                    ui.hero_queue.clear();
                    ui.hero_anim = None;
                    ui.pending.clear();
                    ui.move_tray = None;
                    ui.notices.clear();
                    ui.effect_notice_text = None;
                    ui.spell_fx.clear();
                    ui.pending_drag.clear();
                    ui.drag_path.clear();
                    ui.inspect = None;
                    ui.map_zoom = 1.0;
                    ui.map_pan = (0.0, 0.0);
                    ui.map_pan_drag_last = None;
                    game.board.intangible_furniture = ui.intangible_furniture;
                    ui.last_mission = Some(game.mission_index);
                    ui.clear_visual_memory();
                    ui.status = "Acción deshecha.".to_string();
                    dirty = true;
                }
                Err(err) => ui.status = format!("No se pudo deshacer: {err}"),
            }
        } else {
            ui.status = "No hay nada que deshacer.".to_string();
        }
    }

    // 2. Motor puro. Los eventos con tiradas van a la bandeja de dados y su
    // registro/flash se difiere hasta verlos caer. Los pasos enemigos se
    // encolan para animarlos uno por vez.
    let mut stop_steps = false;
    for action in pending {
        if stop_steps && matches!(action, crate::Action::Step(_)) {
            continue;
        }
        if matches!(game.phase, Phase::HeroTurn)
            && let Ok(data) = game.snapshot()
        {
            ui.undo_stack.push(state::UndoEntry {
                data,
                log_view: ui.log_view.clone(),
            });
            if ui.undo_stack.len() > 20 {
                ui.undo_stack.remove(0);
            }
        }
        if resolve_batch(game, ui, Some(action)) {
            stop_steps = true;
        }
        dirty = true;
    }

    // 3. Fase de Zargon aplazada: el motor no mueve ni ataca con monstruos
    // hasta que el jugador ha cerrado todas las tiradas de su turno. Así no
    // se recibe daño mientras aún se está viendo el resultado del ataque.
    if game.has_pending_enemy_phase()
        && ui.modal == Modal::None
        && ui.dice_queue.is_empty()
        && ui.spell_fx.is_empty()
        && !ui.enemy_busy()
        && !ui.hero_busy()
    {
        resolve_batch(game, ui, None);
        dirty = true;
    }

    // 4. Al gastar el mínimo gratis, ofrecer la tirada para seguir moviendo.
    // Sin esto el jugador podía quedarse parado sin saber que aún puede tirar.
    let pending_free_roll = game.turn.pending_move.is_some()
        && game.turn.movement_remaining == 0
        && !game.turn.turn_over
        && (game.turn.pending_move != Some(2) || game.board.has_visible_enemies());
    if matches!(game.phase, Phase::HeroTurn)
        && game.active_hero.is_some()
        && pending_free_roll
        && ui.modal == Modal::None
        && ui.dice_queue.is_empty()
        && ui.notices.is_empty()
        && !ui.enemy_busy()
        && !ui.hero_busy()
        && !game.has_pending_enemy_phase()
    {
        toolbar::request_move_roll(game, ui);
    }

    // La bandeja se abre cuando los monstruos ya se han colocado (sus
    // ataques se resuelven tras el desplazamiento).
    if ui.modal != Modal::Dice
        && get_time() >= ui.dice_gate_until
        && ui
            .dice_queue
            .front()
            .is_some_and(|r| r.after_steps <= ui.enemy_steps_done)
    {
        ui.modal = Modal::Dice;
    }
    ui.tick_anims(get_frame_time());
    ui.tick_hero(get_time());
    ui.tick_enemy(get_time());
    open_ready_modal(game, ui);
    // Los enemigos caídos por un hechizo siguen visibles hasta que el haz
    // termina; luego desaparecen.
    if ui.dice_queue.is_empty()
        && ui.spell_fx.is_empty()
        && ui.modal == Modal::None
        && !ui.enemy_busy()
    {
        ui.dead_ghosts.clear();
    }
    ui.snap_to_hero(game);
    ui.sync_ui_animations(game, get_time(), get_frame_time());
    ui::begin_frame(get_time(), ui.modal_opened_at, ui.reduce_motion);
    map::draw(game, ui, &layout, assets);
    toolbar::draw(game, ui, assets);
    toolbar::draw_hero_bar(game, ui, assets);
    // Objetivo siempre visible, sin abrir el panel de depuración.
    draw_objective_plate(game, ui);
    panels::draw(game, ui);
    draw_status_plate(ui);
    modals::draw(game, ui, assets);
    draw_toasts(ui);
    let attack_pointer = ui.mode == state::InputMode::Attack
        && game.phase == Phase::HeroTurn
        && ui.modal == Modal::None;
    macroquad::input::show_mouse(!attack_pointer);
    if attack_pointer {
        map::draw_attack_pointer(ui, assets);
    }
    if dirty {
        screen.autosave();
    }
    None
}

/// Un frame del editor de misiones.
fn editor_frame(ed: &mut editor::EditorState, assets: &assets::Assets) -> Option<Screen> {
    use editor::{EditorOutcome, draw_editor, handle_editor};
    draw_editor(ed, assets);
    let outcome = handle_editor(ed);
    match outcome {
        EditorOutcome::Continue => None,
        EditorOutcome::Exit => Some(Screen::Menu(fresh_menu())),
        EditorOutcome::Play(path) => Some(Screen::CardPool {
            picker: menu::CardPoolPicker::new(&path),
            path,
        }),
        EditorOutcome::Playtest(path) => {
            let starter = Starter::Mission {
                path: path.clone(),
                card_pool: crate::game::CardPool::for_mission_path(&path),
            };
            match GameScreen::start_with_heroes(starter, &[], false) {
                Ok(mut screen) => {
                    screen.return_editor = Some(Box::new(ed.clone()));
                    screen.ui.status =
                        format!("Prueba de misión · F10 vuelve al editor ({}).", path);
                    Some(Screen::Game(screen))
                }
                Err(err) => {
                    ed.status = format!("No se pudo probar: {err}");
                    None
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::{DiceFace, ScriptedDice};
    use crate::entity::EntityId;
    use crate::game::{Action, Event, GameState};
    use crate::map::{Map, Tile};

    fn attack_event(
        attack_hits: u8,
        attack_faces: Vec<DiceFace>,
        defense_faces: Vec<DiceFace>,
    ) -> Event {
        Event::AttackResolved {
            attacker: EntityId(1),
            attacker_name: "Bárbaro".to_string(),
            defender: EntityId(2),
            defender_name: "Goblin".to_string(),
            attack_dice: attack_faces.len() as u8,
            attack_hits,
            attack_faces,
            defense_dice: 1,
            defense_blocks: 0,
            defense_faces,
            defender_is_hero: false,
            damage: 0,
            killed: false,
            blunt: false,
            stunned: false,
        }
    }

    #[test]
    fn attack_roll_keeps_defense_row_slots_on_a_miss() {
        let event = attack_event(
            0,
            vec![
                DiceFace::WhiteShield,
                DiceFace::WhiteShield,
                DiceFace::WhiteShield,
            ],
            Vec::new(),
        );
        let rolls = dice_rolls_for(&[event], None, None);
        let roll = &rolls[0];
        assert_eq!(roll.faces.len(), 3);
        assert!(
            roll.faces2.is_empty(),
            "la defensa no se tira si el ataque falla"
        );
        assert_eq!(
            roll.faces2_slots, 1,
            "la fila de defensa debe ocupar su hueco aunque no se tire para no delatar el resultado"
        );
    }

    #[test]
    fn attack_roll_shows_rolled_defense_when_attack_hits() {
        let event = attack_event(
            1,
            vec![
                DiceFace::Skull,
                DiceFace::WhiteShield,
                DiceFace::WhiteShield,
            ],
            vec![DiceFace::BlackShield],
        );
        let rolls = dice_rolls_for(&[event], None, None);
        let roll = &rolls[0];
        assert_eq!(roll.faces.len(), 3);
        assert_eq!(roll.faces2.len(), 1);
        assert_eq!(roll.faces2_slots, 1);
    }

    #[test]
    fn potion_red_die_roll_builds_visual_tray() {
        let event = Event::PotionDrunk {
            hero: EntityId(1),
            name: "Sacerdote Guerrero".to_string(),
            potion: "Poción de curación".to_string(),
            text: "restaura 4 Puntos Corporales (dado rojo: 4)".to_string(),
            roll: Some(4),
        };
        let rolls = dice_rolls_for(&[event], None, None);
        assert_eq!(rolls.len(), 1);
        assert!(rolls[0].title.contains("Sacerdote Guerrero"));
        assert_eq!(rolls[0].faces.len(), 1);
        assert!(matches!(rolls[0].faces[0], state::DiceFaceView::Red(4)));
        assert!(rolls[0].result.contains("dado rojo: 4"));
    }

    #[test]
    fn attack_roll_builds_visual_duel_with_icons_health_and_damage() {
        let event = Event::AttackResolved {
            attacker: EntityId(1),
            attacker_name: "Bárbaro".to_string(),
            defender: EntityId(2),
            defender_name: "Esqueleto".to_string(),
            attack_dice: 3,
            attack_hits: 2,
            attack_faces: vec![DiceFace::Skull, DiceFace::Skull, DiceFace::WhiteShield],
            defense_dice: 1,
            defense_blocks: 0,
            defense_faces: vec![DiceFace::BlackShield],
            defender_is_hero: false,
            damage: 2,
            killed: true,
            blunt: false,
            stunned: false,
        };
        let mut sides = std::collections::HashMap::new();
        sides.insert(
            EntityId(1),
            state::DuelSide {
                name: "Bárbaro".into(),
                icon: assets::hero_icon("Barbarian"),
                body: 5,
                max_body: 5,
                dice: 0,
                is_hero: true,
                pos: (1, 1),
            },
        );
        sides.insert(
            EntityId(2),
            state::DuelSide {
                name: "Esqueleto".into(),
                icon: assets::monster_icon("skeleton"),
                body: 1,
                max_body: 1,
                dice: 0,
                is_hero: false,
                pos: (2, 1),
            },
        );
        let rolls = dice_rolls_for(&[event], Some(&sides), Some(&sides));
        let duel = rolls[0].duel.as_ref().expect("cabecera de enfrentamiento");
        assert_eq!(duel.attacker.name, "Bárbaro");
        assert_eq!(duel.attacker.dice, 3);
        assert_eq!(duel.attacker.icon, Some("images/Heroes/Barbarian.png"));
        assert_eq!((duel.attacker.body, duel.attacker.max_body), (5, 5));
        assert_eq!(duel.defender.name, "Esqueleto");
        assert_eq!(duel.defender.dice, 1);
        assert_eq!(duel.defender.icon, Some("images/Monsters/Skeleton.png"));
        assert_eq!((duel.defender.body, duel.defender.max_body), (1, 1));
        assert_eq!(duel.damage, 2);
        assert!(duel.killed);
    }

    #[test]
    fn spell_roll_builds_visual_duel_for_caster_and_target() {
        let event = Event::SpellRoll {
            caster_name: "Hechicero del Caos".to_string(),
            spell: "Bola en Llamas".to_string(),
            faces: vec![4, 6],
            result: "1 reducción(es): 1 de daño".to_string(),
            caster: Some(EntityId(1)),
            target: Some(EntityId(2)),
            target_name: Some("Bárbaro".to_string()),
            damage: 1,
            killed: true,
        };
        let mut sides = std::collections::HashMap::new();
        sides.insert(
            EntityId(1),
            state::DuelSide {
                name: "Hechicero del Caos".into(),
                icon: assets::monster_icon("chaossorcerer"),
                body: 4,
                max_body: 4,
                dice: 0,
                is_hero: false,
                pos: (1, 1),
            },
        );
        sides.insert(
            EntityId(2),
            state::DuelSide {
                name: "Bárbaro".into(),
                icon: assets::hero_icon("Barbarian"),
                body: 3,
                max_body: 5,
                dice: 0,
                is_hero: true,
                pos: (2, 1),
            },
        );
        let rolls = dice_rolls_for(&[event], Some(&sides), Some(&sides));
        let roll = &rolls[0];
        assert_eq!(roll.title, "Bola en Llamas (Hechicero del Caos)");
        assert_eq!(roll.faces.len(), 2);
        let duel = roll.duel.as_ref().expect("hechizo como enfrentamiento");
        assert_eq!(duel.attacker.name, "Hechicero del Caos");
        assert_eq!(duel.attacker.icon, assets::monster_icon("chaossorcerer"));
        assert_eq!(duel.attacker_role, "Lanzador");
        assert_eq!(duel.defender.name, "Bárbaro");
        assert_eq!(duel.defender.icon, assets::hero_icon("Barbarian"));
        assert_eq!(duel.defender_role, "Resistencia");
        assert_eq!(duel.defender.dice, 2);
        assert_eq!((duel.defender.body, duel.defender.max_body), (3, 5));
        assert_eq!(duel.damage, 1);
        assert!(duel.killed);
    }

    #[test]
    fn spell_cast_without_roll_shows_confrontation_with_effect_text() {
        let event = Event::SpellCast {
            caster: EntityId(1),
            caster_name: "Maga".to_string(),
            spell: "Dormir".to_string(),
            target_name: Some("Goblin".to_string()),
            target_pos: Some(crate::entity::Position::new(2, 1)),
            text: "duerme profundamente".to_string(),
        };
        let mut sides = std::collections::HashMap::new();
        sides.insert(
            EntityId(1),
            state::DuelSide {
                name: "Maga".into(),
                icon: assets::hero_icon("Mage"),
                body: 4,
                max_body: 4,
                dice: 0,
                is_hero: true,
                pos: (1, 1),
            },
        );
        sides.insert(
            EntityId(2),
            state::DuelSide {
                name: "Goblin".into(),
                icon: assets::monster_icon("goblin"),
                body: 1,
                max_body: 1,
                dice: 0,
                is_hero: false,
                pos: (2, 1),
            },
        );
        let rolls = dice_rolls_for(&[event], Some(&sides), Some(&sides));
        let roll = &rolls[0];
        assert!(roll.faces.is_empty(), "el hechizo no tiene tirada");
        assert_eq!(roll.result, "duerme profundamente");
        let duel = roll.duel.as_ref().expect("enfrentamiento del hechizo");
        assert_eq!(duel.attacker.name, "Maga");
        assert_eq!(duel.attacker_role, "Lanzador");
        assert_eq!(duel.defender.name, "Goblin");
        assert_eq!(duel.defender_role, "Objetivo");
        assert_eq!(duel.damage, 0);
        assert!(!duel.killed);

        // Un objetivo que pierde toda su vida aparece como eliminado.
        let mut after = sides.clone();
        after.get_mut(&EntityId(2)).unwrap().body = 0;
        let rolls = dice_rolls_for(
            &[Event::SpellCast {
                caster: EntityId(1),
                caster_name: "Maga".to_string(),
                spell: "Rayo Mortífero".to_string(),
                target_name: Some("Goblin".to_string()),
                target_pos: Some(crate::entity::Position::new(2, 1)),
                text: "1 de daño".to_string(),
            }],
            Some(&sides),
            Some(&after),
        );
        let duel = rolls[0].duel.as_ref().unwrap();
        assert_eq!(duel.damage, 1);
        assert!(duel.killed);
    }

    #[test]
    fn failed_jump_hides_trap_reveal_until_dice_modal_closes() {
        let map = Map::parse(
            "[TILES]\n\
             #####\n\
             #1P1#\n\
             #####\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword",
        )
        .unwrap();
        let mut game =
            GameState::with_dice(map, Box::new(ScriptedDice::new(vec![DiceFace::Skull])));
        game.turn = crate::turn::HeroTurnState {
            movement_total: 6,
            movement_remaining: 6,
            moved: false,
            action_taken: false,
            primary_taken: false,
            search_taken: false,
            turn_over: false,
            must_leave: false,
            door_crossed: false,
            allow_split_move: false,
            pending_move: None,
        };
        if let Some(Tile::Pit {
            discovered,
            identified,
            ..
        }) = game.board.map.tile_at_mut(2, 1)
        {
            *discovered = true;
            *identified = false;
        }
        let mut ui = UiState::default();
        resolve_batch(
            &mut game,
            &mut ui,
            Some(Action::Jump(crate::Direction::East)),
        );
        assert!(!ui.dice_queue.is_empty());
        assert!(
            matches!(
                ui.pending_map.as_ref().and_then(|m| m.tile_at(2, 1)),
                Some(Tile::Pit {
                    identified: false,
                    ..
                })
            ),
            "la trampa no debe delatarse antes de ver la tirada"
        );
        assert!(
            matches!(
                game.board.map.tile_at(2, 1),
                Some(Tile::Pit {
                    identified: true,
                    ..
                })
            ),
            "el estado real sí se actualiza para continuar la partida"
        );
        ui.close_modal();
        assert!(ui.pending_map.is_none());
    }

    #[test]
    fn effect_message_becomes_modal_notice_when_trigger_fires() {
        let map = Map::parse(
            "[TILES]\n\
             #######\n\
             #11111#\n\
             #######\n\
             [ENTITIES]\n\
             Hero, 1, 1, 1, Human, Barbarian, broad_sword\n\
             [EFFECT]\n\
             id = aviso\n\
             trigger = inicio\n\
             accion = mensaje:¡Cuidado con la trampa del pasillo!",
        )
        .unwrap();
        let game = GameState::with_dice(map, Box::new(ScriptedDice::new(Vec::new())));
        assert!(game.events.iter().any(|event| matches!(
            event,
            Event::EffectMessage(text) if text == "¡Cuidado con la trampa del pasillo!"
        )));
        let mut ui = UiState::default();
        let events = game.events.clone();
        panels::push_notices(&mut ui, &game, &events);
        assert_eq!(
            ui.notices.front().map(String::as_str),
            Some("¡Cuidado con la trampa del pasillo!"),
            "el mensaje del efecto debe quedar encolado como aviso modal"
        );
        assert_eq!(
            ui.effect_notice_text.as_deref(),
            Some("¡Cuidado con la trampa del pasillo!"),
            "la UI recuerda qué aviso reanuda el efecto al pulsar OK"
        );
        assert!(game.board.has_pending_effect());
    }
}
