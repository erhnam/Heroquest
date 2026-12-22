use serde::{Deserialize, Serialize};

/// Habilidades base de una criatura. Las expansiones y las cartas pueden
/// añadir modificadores temporales o permanentes por encima de estos valores.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Abilities {
    /// Ataques extra por turno (un oso polar de guerra, un objeto mágico...).
    pub extra_attacks: u8,
    /// Bonus plano a los dados de ataque.
    pub attack_bonus: i8,
    /// Bonus plano a los dados de defensa.
    pub defense_bonus: i8,
    /// Bonus de movimiento (solo monstruos; los héroes usan dados).
    pub movement_bonus: i8,
    /// Puede abrir puertas (los héroes sí; los monstruos no por defecto).
    pub can_open_doors: bool,
    /// Puede atacar en diagonal sin importar el arma.
    pub can_attack_diagonal: bool,
    /// Activa trampas al pisarlas (héroes sí; monstruos no por defecto).
    pub triggers_traps: bool,
    /// Puede atravesar fosos sin caer (los monstruos siempre saltan).
    pub can_cross_pits: bool,
    /// Puede atravesar casillas ocupadas por monstruos (Pícaro).
    pub can_pass_through_monsters: bool,
    /// Ataque a distancia natural (arqueros, criaturas con proyectiles).
    pub ranged: bool,
    pub range: u32,
    /// Inmune a hechizos de daño.
    pub magic_resistant: bool,
    /// Inmune solo a los hechizos de fuego (Balur).
    #[serde(default)]
    pub fire_immune: bool,
    /// Delthrak: Ágil (ignora muebles/héroes/terreno al moverse y puede
    /// partir su movimiento alrededor de la acción).
    #[serde(default)]
    pub agile: bool,
    /// Delthrak: Estratega Astuto (mueve antes y después de actuar; +1 dado
    /// si el objetivo está junto a otro monstruo).
    #[serde(default)]
    pub cunning_strategist: bool,
    /// Delthrak: Venenoso (paraliza a un héroe herido).
    #[serde(default)]
    pub poisonous: bool,
    /// Delthrak: Engendrar (invoca Engendros al final del turno del héroe).
    #[serde(default)]
    pub spawner: bool,
    /// Delthrak: Raíces Apresadoras (detiene el movimiento adyacente).
    #[serde(default)]
    pub grasping_roots: bool,
    /// Delthrak: Monstruo grande (2 casillas / alcance en las 10 vecinas).
    #[serde(default)]
    pub large: bool,
    /// Delthrak: Contrahechizo (cancela un hechizo de Héroe una vez).
    #[serde(default)]
    pub counter_spell: bool,
    /// Vuelo dracónico: puede atravesar fosos, trampas, muebles y figuras.
    #[serde(default)]
    pub dragon_flight: bool,
    /// Delthrak: Invocar Orcos invoca la misma cantidad de Goblins (Gruulob).
    #[serde(default)]
    pub summon_goblins: bool,
    /// Delthrak: inmune a hechizos que hagan dormir o perder el turno.
    #[serde(default)]
    pub sleep_immune: bool,
    /// Delthrak: ataque de barrido (Vástago Putrefacto): golpea a todos los
    /// héroes adyacentes y diagonales.
    #[serde(default)]
    pub sweep: bool,
    /// Delthrak: Trampa de Silencio (Tejemuerte): Canalizar el Terror al final
    /// del turno de un Héroe en su línea de visión, sin gastar acción.
    #[serde(default)]
    pub silencing_snare: bool,
    /// Delthrak: Aliento de Creación (Gólem Corazón de Forja), una vez/misión.
    #[serde(default)]
    pub forge_breath: bool,
    /// Delthrak: Engendro (ficha pequeña): no bloquea la línea de visión.
    #[serde(default)]
    pub small: bool,
    /// No actúa hasta que él o un compañero del mismo nombre sea atacado.
    #[serde(default)]
    pub wake_on_hit: bool,
    /// Ataca la mente de un Héroe en su misma sala/pasillo y línea de visión
    /// (Borokk, Hechicero del Terror de la Torre de Kellar).
    #[serde(default)]
    pub mind_attack: bool,
    /// Cambiaformas (Torre de Kellar M9): al morir adopta otra forma; solo
    /// desaparece si la nueva carta coincide con su forma actual.
    #[serde(default)]
    pub shapeshifter: bool,
    /// Gruzbella (La Horda del Ogro): Romper (termina un hechizo activo),
    /// Resistir (ignora el daño de un ataque) y Desviar (redirige un ataque
    /// a un Héroe cercano). Cada una una vez por misión.
    #[serde(default)]
    pub break_magic: bool,
    #[serde(default)]
    pub resist_damage: bool,
    #[serde(default)]
    pub divert_attack: bool,
    /// Etéreo (Espectros y Apariciones del Terror): puede moverse a través
    /// de héroes, paredes y objetos sólidos, pero debe terminar en un espacio
    /// libre y descubierto. Los Héroes le aciertan con escudos negros en vez
    /// de calaveras salvo con artefactos o hechizos.
    #[serde(default)]
    pub ethereal: bool,
}

impl Abilities {
    pub fn hero() -> Self {
        Self {
            extra_attacks: 0,
            attack_bonus: 0,
            defense_bonus: 0,
            movement_bonus: 0,
            can_open_doors: true,
            can_attack_diagonal: false,
            triggers_traps: true,
            can_cross_pits: false,
            can_pass_through_monsters: false,
            ranged: false,
            range: 1,
            magic_resistant: false,
            fire_immune: false,
            agile: false,
            cunning_strategist: false,
            poisonous: false,
            spawner: false,
            grasping_roots: false,
            large: false,
            counter_spell: false,
            dragon_flight: false,
            summon_goblins: false,
            sleep_immune: false,
            sweep: false,
            silencing_snare: false,
            forge_breath: false,
            small: false,
            wake_on_hit: false,
            mind_attack: false,
            shapeshifter: false,
            break_magic: false,
            resist_damage: false,
            divert_attack: false,
            ethereal: false,
        }
    }

    pub fn monster() -> Self {
        Self {
            extra_attacks: 0,
            attack_bonus: 0,
            defense_bonus: 0,
            movement_bonus: 0,
            can_open_doors: false,
            can_attack_diagonal: false,
            triggers_traps: false,
            can_cross_pits: true,
            can_pass_through_monsters: false,
            ranged: false,
            range: 1,
            magic_resistant: false,
            fire_immune: false,
            agile: false,
            cunning_strategist: false,
            poisonous: false,
            spawner: false,
            grasping_roots: false,
            large: false,
            counter_spell: false,
            dragon_flight: false,
            summon_goblins: false,
            sleep_immune: false,
            sweep: false,
            silencing_snare: false,
            forge_breath: false,
            small: false,
            wake_on_hit: false,
            mind_attack: false,
            shapeshifter: false,
            break_magic: false,
            resist_damage: false,
            divert_attack: false,
            ethereal: false,
        }
    }
}

impl Default for Abilities {
    fn default() -> Self {
        Self::monster()
    }
}
