use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackType {
    Melee,
    Ranged,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Weapon {
    pub name: String,
    pub attack_dice: u8,
    /// Permite atacar en diagonal (solo cuerpo a cuerpo).
    pub allows_diagonal: bool,
    pub attack_type: AttackType,
    /// Alcance en casillas para armas a distancia.
    pub range: u32,
    /// Distancia mínima (la Ballesta no dispara a adyacente: 2).
    pub min_range: u32,
    /// Arma arrojadiza: se pierde tras un ataque a distancia.
    pub thrown_lost: bool,
    /// Arma contundente: impacta con escudos y puede aturdir.
    #[serde(default)]
    pub blunt: bool,
    /// Flechas/usos restantes de armas limitadas (Arco Élfico: 4).
    #[serde(default)]
    pub shots: u8,
}

impl Weapon {
    pub fn new(
        name: impl Into<String>,
        attack_dice: u8,
        allows_diagonal: bool,
        attack_type: AttackType,
        range: u32,
    ) -> Self {
        Self {
            name: name.into(),
            attack_dice,
            allows_diagonal,
            attack_type,
            range,
            min_range: 1,
            thrown_lost: false,
            blunt: false,
            shots: 0,
        }
    }

    pub fn blunt(mut self) -> Self {
        self.blunt = true;
        self
    }

    pub fn no_adjacent(mut self) -> Self {
        self.min_range = 2;
        self
    }

    pub fn throwable(mut self) -> Self {
        self.attack_type = AttackType::Ranged;
        self.range = 6;
        self.thrown_lost = true;
        self
    }

    pub fn with_shots(mut self, shots: u8) -> Self {
        self.shots = shots;
        self
    }

    pub fn is_ranged(&self) -> bool {
        matches!(self.attack_type, AttackType::Ranged)
    }

    /// ¿Arma metálica? (para Oxidación; el Bastón es de madera).
    pub fn is_metal(&self) -> bool {
        !matches!(self.name.as_str(), "Bastón" | "Staff")
    }

    /// ¿Arma de madera? (Madera Torcida: báculos, arcos y ballestas).
    pub fn is_wooden(&self) -> bool {
        let name = self.name.to_lowercase();
        name.contains("bastón")
            || name.contains("baston")
            || name.contains("báculo")
            || name.contains("baculo")
            || name.contains("arco")
            || name.contains("ballesta")
    }
}

pub fn dagger() -> Weapon {
    // La daga puede lanzarse a lo visible, pero se pierde.
    Weapon::new("Daga", 1, false, AttackType::Ranged, 6).throwable()
}

/// Daga Mágica Arrojadiza: al lanzarse causa siempre 1 de daño y el monstruo
/// no se defiende; se pierde al usarla.
pub fn magic_throwing_dagger() -> Weapon {
    Weapon::new("Daga Mágica Arrojadiza", 1, false, AttackType::Ranged, 6).throwable()
}

pub fn dwarven_axe() -> Weapon {
    // El Hacha Enana puede lanzarse a lo visible, pero se pierde.
    Weapon::new("Hacha Enana", 2, false, AttackType::Ranged, 6).throwable()
}

pub fn short_sword() -> Weapon {
    Weapon::new("Espada Corta", 2, false, AttackType::Melee, 1)
}

pub fn broad_sword() -> Weapon {
    Weapon::new("Espada Ancha", 3, false, AttackType::Melee, 1)
}

pub fn long_sword() -> Weapon {
    Weapon::new("Espada Larga", 3, true, AttackType::Melee, 1)
}

pub fn small_axe() -> Weapon {
    Weapon::new("Hacha Pequeña", 2, false, AttackType::Melee, 1)
}

pub fn battle_axe() -> Weapon {
    // 4 dados; no se puede combinar con Escudo; no Mago.
    Weapon::new("Hacha de Batalla", 4, false, AttackType::Melee, 1)
}

pub fn rapier() -> Weapon {
    // Estoque: 2 dados y diagonal; no Mago.
    Weapon::new("Estoque", 2, true, AttackType::Melee, 1)
}

pub fn wand() -> Weapon {
    // Varita: 3 dados a distancia; solo la Bruja.
    Weapon::new("Varita", 3, false, AttackType::Ranged, 99)
}

pub fn staff() -> Weapon {
    Weapon::new("Bastón", 1, true, AttackType::Melee, 1)
}

/// Martillo de Guerra: 3 dados de combate y contundente. No lo puede usar el Mago.
pub fn war_hammer() -> Weapon {
    Weapon::new("Martillo de Guerra", 3, false, AttackType::Melee, 1).blunt()
}

pub fn bow() -> Weapon {
    Weapon::new("Arco", 2, false, AttackType::Ranged, 6)
}

/// Arco Élfico de la Elfa Exploradora (Ranger): 2 dados a distancia y la
/// línea de tiro no queda obstruida por aliados.
pub fn arco_elfico() -> Weapon {
    Weapon::new("Arco Élfico", 2, false, AttackType::Ranged, 6)
}

/// Lanza de Guerra de la Amazona: 3 dados de combate y ataque en diagonal.
pub fn lanza_de_guerra() -> Weapon {
    Weapon::new("Lanza de Guerra", 3, true, AttackType::Melee, 1)
}

pub fn crossbow() -> Weapon {
    Weapon::new("Ballesta", 3, false, AttackType::Ranged, 6).no_adjacent()
}

/// Artefacto de la misión 11: espada corta que ataca dos veces a los orcos.
pub fn azote_de_orcos() -> Weapon {
    Weapon::new("Azote de Orcos", 2, false, AttackType::Melee, 1)
}

/// Báculo Mágico (misión 12): se aproxima al Bastón del catálogo.
pub fn baculo_magico() -> Weapon {
    Weapon::new("Báculo Mágico", 1, false, AttackType::Melee, 1)
}

/// Filo del Espíritu (misión 13): 3 dados; 4 contra muertos vivientes.
pub fn filo_del_espiritu() -> Weapon {
    Weapon::new("Filo del Espíritu", 3, false, AttackType::Melee, 1)
}

/// Espada Larga de la Fortuna (Base): 3 dados, diagonal; 1/misión repetir
/// 1 Dado de Ataque.
pub fn espada_larga_fortuna() -> Weapon {
    Weapon::new("Espada Larga de la Fortuna", 3, true, AttackType::Melee, 1)
}

/// Filo del Fantasma (Base): daga de 1 dado; 1/misión ignora defensa.
pub fn filo_del_fantasma() -> Weapon {
    Weapon::new("Filo del Fantasma", 1, false, AttackType::Melee, 1)
}

/// Hoja Fantasma (TSQT): igual que Filo del Fantasma.
pub fn hoja_fantasma() -> Weapon {
    Weapon::new("Hoja Fantasma", 1, false, AttackType::Melee, 1)
}

/// Bastón del Mago (Base): solo Mago, 2 dados y diagonal.
pub fn baston_del_mago() -> Weapon {
    Weapon::new("Bastón del Mago", 2, true, AttackType::Melee, 1)
}

/// Arco Élfico de la Venganza (Espejo): solo Elfa, 4 flechas; mata salvo
/// Escudo Negro en 1 dado de combate.
pub fn arco_elfico_venganza() -> Weapon {
    Weapon::new(
        "Arco Élfico de la Venganza",
        1,
        false,
        AttackType::Ranged,
        99,
    )
    .with_shots(4)
}

/// Lanza de Dragón (Mythic): 3 dados, 5 contra Dragones, diagonal; no Mago.
pub fn lanza_de_dragon() -> Weapon {
    Weapon::new("Lanza de Dragón", 3, true, AttackType::Melee, 1)
}

/// Espada Larga de Hueso (Horda del Ogro): idéntica a la Espada Larga, pero
/// las armas de hueso no tienen valor en oro. Se conserva el nombre de carta.
pub fn espada_larga_hueso() -> Weapon {
    Weapon::new("Espada Larga de Hueso", 3, true, AttackType::Melee, 1)
}

/// Hacha de Batalla de Hielo (Tierras del Norte): mismo perfil que el Hacha
/// de Batalla del catálogo base (4 dados, no combina con Escudo, no Mago).
pub fn hacha_batalla_hielo() -> Weapon {
    Weapon::new("Hacha de Batalla de Hielo", 4, false, AttackType::Melee, 1)
}

/// Varita de la Bruja de La Profecía de Telor: 2 dados a distancia (la del
/// catálogo Mythic tiene 3 dados).
pub fn varita_telor() -> Weapon {
    Weapon::new("Varita", 2, false, AttackType::Ranged, 99)
}

/// Lanza de la Reina de Hielo (Horror Congelado Extra): 2 dados en diagonal,
/// 3 contra un Oso de Guerra Polar; no Mago.
pub fn lanza_reina_hielo() -> Weapon {
    Weapon::new("Lanza de la Reina de Hielo", 2, true, AttackType::Melee, 1)
}

/// ¿Puede una clase empuñar un arma según las restricciones de su carta?
pub fn class_weapon_allowed(class: &str, weapon_name: &str) -> bool {
    let class = crate::entity::hero::normalize_class(class);
    let lower = weapon_name.trim().to_lowercase();
    match class.as_str() {
        "Rogue" => matches!(
            lower.as_str(),
            "daga"
                | "daga mágica arrojadiza"
                | "daga magica arrojadiza"
                | "ballesta"
                | "espada corta"
        ),
        "Monk" => matches!(
            lower.as_str(),
            "daga"
                | "daga mágica arrojadiza"
                | "daga magica arrojadiza"
                | "ballesta"
                | "hacha de mano"
                | "hacha pequeña"
                | "espada corta"
                | "bastón"
                | "baston"
        ),
        "WarriorPriest" => {
            by_name(weapon_name).is_some_and(|w| {
                w.blunt
                    || matches!(
                        w.name.as_str(),
                        "Bastón" | "Báculo Mágico" | "Báculo Ancestral"
                    )
            }) || lower.contains("martillo")
                || lower.contains("maza")
                || lower.contains("bast")
                || lower.contains("bácul")
                || lower.contains("bacul")
        }
        _ => true,
    }
}

/// Restricciones de clase/raza para empuñar armas concretas.
pub fn deny_reason(entity: &crate::entity::Entity, weapon_name: &str) -> Option<String> {
    let name = entity.name();
    let is_mage = matches!(entity.identity.class.as_str(), "Mage" | "Warlock");
    if is_mage
        && matches!(
            weapon_name.trim(),
            "Espada Corta"
                | "Espada Ancha"
                | "Espada Larga"
                | "Hacha Enana"
                | "Hacha de Batalla"
                | "Estoque"
                | "Ballesta"
                | "Filo del Espíritu"
                | "Azote de Orcos"
        )
    {
        return Some(format!("{name} no puede usar {weapon_name}."));
    }
    let special = match weapon_name.trim() {
        "Bastón del Mago" if !is_mage => Some(format!(
            "{name} no puede usar el Bastón del Mago: solo el Mago."
        )),
        "Arco Élfico de la Venganza" if !entity.is_elf() => Some(format!(
            "{name} no puede usar el Arco Élfico de la Venganza: solo una elfa."
        )),
        "Arco Élfico"
            if crate::entity::hero::normalize_class(&entity.identity.class) != "Ranger" =>
        {
            Some(format!(
                "{name} no puede usar el Arco Élfico: solo la Elfa Exploradora."
            ))
        }
        "Espada Larga de la Fortuna"
        | "Lanza de Dragón"
        | "Azote de Orcos"
        | "Lanza de la Reina de Hielo"
            if is_mage =>
        {
            Some(format!("{name} no puede usar {weapon_name}."))
        }
        _ => None,
    };
    if special.is_some() {
        return special;
    }
    if class_weapon_allowed(&entity.identity.class, weapon_name) {
        return None;
    }
    match crate::entity::hero::normalize_class(&entity.identity.class).as_str() {
        "Rogue" => Some(format!(
            "{name} solo puede usar dagas, ballesta o espada corta."
        )),
        "Monk" => Some(format!(
            "{name} solo puede empuñar dagas, ballestas, hachas de mano, espadas cortas o bastones."
        )),
        "WarriorPriest" => Some(format!("{name} solo puede usar armas contundentes.")),
        _ => None,
    }
}

/// ¿Es esta arma un Artefacto (no un arma de equipo normal)? Los ataques con
/// artefactos aciertan a los monstruos etéreos con calaveras, no con escudos
/// negros.
pub fn is_artifact_weapon(name: &str) -> bool {
    matches!(
        name.trim().to_lowercase().as_str(),
        "espada larga de la fortuna"
            | "azote de orcos"
            | "filo del fantasma"
            | "filo del espíritu"
            | "bastón del mago"
            | "baston del mago"
            | "lanza de dragón"
            | "lanza de dragon"
            | "arco élfico de la venganza"
            | "arco elfico de la venganza"
            | "hoja fantasma"
            | "daga mágica arrojadiza"
            | "daga magica arrojadiza"
            | "báculo ancestral"
            | "baculo ancestral"
    )
}

/// Busca un arma por nombre (acepta nombres del mapa en inglés o español).
pub fn by_name(name: &str) -> Option<Weapon> {
    match name.trim().to_lowercase().as_str() {
        "dagger" | "daga" => Some(dagger()),
        "short_sword" | "short sword" | "espada corta" => Some(short_sword()),
        "broad_sword" | "broad sword" | "espada ancha" => Some(broad_sword()),
        "long_sword" | "long sword" | "espada larga" => Some(long_sword()),
        "small_axe" | "small axe" | "hacha" | "hacha pequeña" => Some(small_axe()),
        "dwarven_axe" | "hacha enana" => Some(dwarven_axe()),
        "battle_axe" | "hacha de batalla" => Some(battle_axe()),
        "rapier" | "estoque" => Some(rapier()),
        "wand" | "varita" => Some(wand()),
        "staff" | "baston" | "bastón" => Some(staff()),
        "martillo" | "martillo de guerra" | "maza" | "hammer" | "mace" | "warhammer"
        | "war_hammer" => Some(war_hammer()),
        "bow" | "arco" => Some(bow()),
        "arco élfico" | "arco elfico" | "arco_elfico" | "elf bow" | "elfbow"
        | "arco de la elfa" => Some(arco_elfico()),
        "lanza de guerra" | "lanza_de_guerra" | "war spear" | "lanza guerra" => {
            Some(lanza_de_guerra())
        }
        "crossbow" | "ballesta" => Some(crossbow()),
        "azote" | "azote de orcos" | "orc's bane" | "orcs bane" => Some(azote_de_orcos()),
        "báculo mágico" | "baculo magico" | "báculo" | "baculo" => Some(baculo_magico()),
        "filo del espíritu" | "filo del espiritu" | "spirit blade" => Some(filo_del_espiritu()),
        // Armas de expansión aproximadas al catálogo base.
        "espada larga de la fortuna" => Some(espada_larga_fortuna()),
        "daga mágica arrojadiza" | "daga magica arrojadiza" => Some(magic_throwing_dagger()),
        "varita de celeridad" => Some(wand()),
        "hacha de batalla de hielo" => Some(hacha_batalla_hielo()),
        "filo del fantasma" => Some(filo_del_fantasma()),
        "báculo ancestral" | "baculo ancestral" => Some(staff()),
        "hoja fantasma" => Some(hoja_fantasma()),
        "bastón del mago" | "baston del mago" => Some(baston_del_mago()),
        "arco élfico de la venganza" | "arco elfico de la venganza" => {
            Some(arco_elfico_venganza())
        }
        "lanza de dragón" | "lanza de dragon" => Some(lanza_de_dragon()),
        "lanza de la reina de hielo" => Some(lanza_reina_hielo()),
        "espada larga de hueso" => Some(espada_larga_hueso()),
        _ => None,
    }
}
