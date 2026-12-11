use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellElement {
    Fire,
    Water,
    Earth,
    Air,
    /// Encanto (Bardo).
    Charm,
    /// Naturaleza (Druida).
    Nature,
    /// Oscuridad (Bruja).
    Dark,
    /// Hazaña (Caballero): habilidades de 1 uso por misión.
    Deed,
    /// Magia élfica (Elfo): grupo propio de 8 hechizos.
    Elven,
    /// Estilos del Monje (cuestan Puntos Mentales, no son de un solo uso).
    Style,
    /// Plegarias del Sacerdote Guerrero (elige 3 por misión).
    Prayer,
}

impl SpellElement {
    /// ¿Es una habilidad de héroe (Hazaña del Caballero o Estilo del Monje)?
    /// Las habilidades van con tecla propia, separadas de los hechizos.
    pub fn is_ability(self) -> bool {
        matches!(self, SpellElement::Style | SpellElement::Deed)
    }

    pub fn name(self) -> &'static str {
        match self {
            SpellElement::Fire => "Fuego",
            SpellElement::Water => "Agua",
            SpellElement::Earth => "Tierra",
            SpellElement::Air => "Aire",
            SpellElement::Charm => "Encanto",
            SpellElement::Nature => "Naturaleza",
            SpellElement::Dark => "Oscuridad",
            SpellElement::Style => "Estilo",
            SpellElement::Deed => "Hazaña",
            SpellElement::Elven => "Élfico",
            SpellElement::Prayer => "Plegaria",
        }
    }
}

impl fmt::Display for SpellElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Efectos heroicos. Textos de carta en docs/fuentes/sistema-base.md §4 y §7.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellEffect {
    /// Fuego de la Ira: 1 daño salvo 5-6 en 1 rojo.
    WrathFire,
    /// Bola de Fuego: 2 daños; cada 5-6 en 2 rojos reduce 1.
    Fireball,
    /// Valentía / Cuento Inspirador: +N dados el próximo ataque.
    Valour(u8),
    /// Genio: ataca a un monstruo visible con 5 dados de combate.
    Genie,
    /// Tempestad heroica: el monstruo pierde su siguiente turno.
    Stun,
    /// Ráfaga: el héroe tira el doble de dados al moverse.
    Gale,
    /// Niebla: se mueve entre monstruos sin ser visto.
    Mist,
    /// Dormir / Canción de Cuna: duerme al monstruo (sin mover/atacar/defender).
    Sleep,
    /// Alas Oscuras: anula el próximo daño sufrido.
    DarkWings,
    /// Parada con Escudo: cancela el próximo daño a un aliado adyacente.
    ShieldParry,
    /// Reto del Caballero: el próximo errante va a por él.
    KnightChallenge,
    /// Desaparecer (Elfo): invisible y doble movimiento.
    Vanish,
    /// Detener el Tiempo (Elfo): el héroe repite turno.
    TimeStop,
    /// Fuego Hipnótico (Elfo): mind-dados; con blanco, hipnotiza.
    HypnoticFire,
    /// Madera Torcida (Elfo): destruye arma de madera (ataque a 1).
    WarpWood,
    /// Regresión (Elfo): -1 ataque y defensa hasta fin de misión.
    Regression,
    /// Sueño Profundo (Elfo): duerme; despierta con daño o 6 por mente.
    DeepSleep,
    /// Imagen Doble (Elfo): la copia absorbe el próximo ataque.
    MirrorImage,
    /// Contraataque de Aire: el próximo ataque recibido se responde con 3 dados.
    CounterAir,
    /// Senda Aérea: teletransporte junto a un enemigo visible +1 ataque.
    WindPath,
    /// Golpe Sísmico: ataca a todos los adyacentes con 3 dados.
    Seismic,
    /// Piel de Piedra de Estilo: +1 defensa hasta el próximo turno.
    StoneSkin,
    /// Puños de Fuego: +2 ataque si ataca sin armas.
    FireFists,
    /// Patada Voladora: muévete junto a un enemigo y atácalo +1 (avanza si lo derrotas).
    FlyingKick,
    /// Manos Curativas: cura 2 a un héroe adyacente (no a ti mismo).
    HealingHands,
    /// Agua Milagrosa / Cura / Fuerza Vital: cura 4.
    HealMajor,
    /// Canción Curativa: el lanzador y los héroes visibles recuperan 2.
    HealingSong,
    /// Piel de Roca: +1 defensa hasta sufrir daño.
    RockSkin,
    /// A Través de la Roca: atraviesa paredes en su siguiente movimiento.
    PassWalls,
    /// Forma Demoníaca (Bruja): +1 ataque e ignora fosos hasta sufrir daño.
    DemonForm,
    /// Miedo de Bruja: el monstruo ataca con 1 dado.
    Cower,
    /// Cambio de Forma (Druida): +1 ataque/defensa adyacente hasta sufrir daño.
    BearForm,
    /// Hada: revela todas las trampas y puertas secretas visibles.
    FairyReveal,
    /// Imposición de manos: cura 4 a ti o a un héroe adyacente ortogonal.
    PrayerHeal,
    /// Furia de Sigmar: +1 dado al próximo ataque (+1 extra contra no-muertos).
    PrayerFury,
    /// Restauración Divina: los héroes de la sala recuperan 1 Cuerpo o Mente.
    PrayerRestore,
    /// Luz purificadora: 3 daños a un enemigo visible; los no-muertos no defienden.
    PrayerLight,
    /// Rectitud de Sigmar: +1 defensa a los héroes de la sala mientras haya enemigos.
    PrayerRighteousness,
    /// Justicia de Sigmar: +1 ataque a los héroes de la sala mientras haya enemigos.
    PrayerJustice,
    /// Oración: recupera un uso de otra plegaria (sin enemigos a la vista).
    PrayerOration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spell {
    pub name: String,
    pub description: String,
    pub element: SpellElement,
    pub effect: SpellEffect,
    /// Solo contra no-muertos-vivientes (Dormir).
    pub not_undead: bool,
    /// Coste en Puntos Mentales por uso (Estilos del Monje; 0 = un solo uso).
    pub mind_cost: u8,
}

impl Spell {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        element: SpellElement,
        effect: SpellEffect,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            element,
            effect,
            not_undead: false,
            mind_cost: 0,
        }
    }

    pub fn not_undead(mut self) -> Self {
        self.not_undead = true;
        self
    }

    pub fn mind_cost(mut self, cost: u8) -> Self {
        self.mind_cost = cost;
        self
    }
}

pub fn catalog() -> Vec<Spell> {
    vec![
        // Fuego
        Spell::new(
            "Fuego de la Ira",
            "1 Punto de Daño a un monstruo, salvo 5-6 en 1 Dado Rojo.",
            SpellElement::Fire,
            SpellEffect::WrathFire,
        ),
        Spell::new(
            "Valentía",
            "+2 Dados el próximo ataque. Se rompe si no hay monstruos a la vista.",
            SpellElement::Fire,
            SpellEffect::Valour(2),
        ),
        Spell::new(
            "Bola de Fuego",
            "2 Puntos de Daño; cada 5-6 en 2 Dados Rojos reduce 1.",
            SpellElement::Fire,
            SpellEffect::Fireball,
        ),
        // Aire
        Spell::new(
            "Tempestad",
            "El monstruo objetivo pierde su siguiente turno.",
            SpellElement::Air,
            SpellEffect::Stun,
        ),
        Spell::new(
            "Ráfaga",
            "El héroe tira el doble de Dados la próxima vez que se mueva.",
            SpellElement::Air,
            SpellEffect::Gale,
        ),
        Spell::new(
            "Genio",
            "Ataca a un monstruo visible con 5 Dados de Combate.",
            SpellElement::Air,
            SpellEffect::Genie,
        ),
        // Agua
        Spell::new(
            "Agua Milagrosa",
            "Cura hasta 4 Puntos Corporales sin pasar del máximo.",
            SpellElement::Water,
            SpellEffect::HealMajor,
        ),
        Spell::new(
            "Niebla",
            "El héroe se mueve sin ser visto a través de monstruos.",
            SpellElement::Water,
            SpellEffect::Mist,
        ),
        Spell::new(
            "Dormir",
            "Duerme al monstruo (no actúa ni se defiende). No vale contra Momias, Zombis o Esqueletos.",
            SpellElement::Water,
            SpellEffect::Sleep,
        )
        .not_undead(),
        // Tierra
        Spell::new(
            "Piel de Roca",
            "+1 defensa hasta sufrir 1 Punto de Daño Corporal.",
            SpellElement::Earth,
            SpellEffect::RockSkin,
        ),
        Spell::new(
            "Cura Corporal",
            "Restaura hasta 4 Puntos Corporales.",
            SpellElement::Earth,
            SpellEffect::HealMajor,
        ),
        Spell::new(
            "A Través de la Roca",
            "Atraviesa paredes en su siguiente movimiento.",
            SpellElement::Earth,
            SpellEffect::PassWalls,
        ),
        // Encanto (Bardo)
        Spell::new(
            "Cuento Inspirador",
            "Un aliado tira +1 Dado en su próximo ataque.",
            SpellElement::Charm,
            SpellEffect::Valour(1),
        ),
        Spell::new(
            "Canción de Cuna",
            "Duerme a un monstruo. No vale contra Momias, Zombis o Esqueletos.",
            SpellElement::Charm,
            SpellEffect::Sleep,
        )
        .not_undead(),
        Spell::new(
            "Canción Curativa",
            "Tú y los héroes visibles recuperáis 2 Puntos Corporales.",
            SpellElement::Charm,
            SpellEffect::HealingSong,
        ),
        // Oscuridad (Bruja)
        Spell::new(
            "Forma Demoníaca",
            "+1 ataque e ignora fosos hasta sufrir daño.",
            SpellElement::Dark,
            SpellEffect::DemonForm,
        ),
        Spell::new(
            "Miedo",
            "El monstruo ataca con 1 Dado de Combate.",
            SpellElement::Dark,
            SpellEffect::Cower,
        ),
        Spell::new(
            "Alas Oscuras",
            "Anula el próximo daño sufrido (el teletransporte se resuelve como movimiento libre).",
            SpellElement::Dark,
            SpellEffect::DarkWings,
        ),
        // Naturaleza (Druida)
        Spell::new(
            "Cambio de Forma",
            "+1 ataque y defensa adyacente hasta sufrir daño.",
            SpellElement::Nature,
            SpellEffect::BearForm,
        ),
        Spell::new(
            "Fuerza Vital",
            "Cura hasta 4 Puntos Corporales.",
            SpellElement::Nature,
            SpellEffect::HealMajor,
        ),
        Spell::new(
            "Hada",
            "Revela trampas y puertas secretas visibles.",
            SpellElement::Nature,
            SpellEffect::FairyReveal,
        ),
        // Estilos del Monje (1 Punto Mental por uso; textos en
        // docs/fuentes/nuevos-heroes-delthrak.md §3.3).
        Spell::new(
            "Contraataque de Aire",
            "Interrumpe un ataque visible: responde con 3 dados.",
            SpellElement::Style,
            SpellEffect::CounterAir,
        )
        .mind_cost(1),
        Spell::new(
            "Senda Aérea",
            "Aparece junto a un enemigo visible y atácalo con +1 dado.",
            SpellElement::Style,
            SpellEffect::WindPath,
        )
        .mind_cost(1),
        Spell::new(
            "Golpe Sísmico",
            "Ataca a todos los enemigos adyacentes con 3 dados.",
            SpellElement::Style,
            SpellEffect::Seismic,
        )
        .mind_cost(1),
        Spell::new(
            "Piel de Piedra",
            "+1 defensa hasta el comienzo de tu próximo turno.",
            SpellElement::Style,
            SpellEffect::StoneSkin,
        )
        .mind_cost(1),
        Spell::new(
            "Puños de Fuego",
            "+2 dados al atacar sin armas.",
            SpellElement::Style,
            SpellEffect::FireFists,
        )
        .mind_cost(1),
        Spell::new(
            "Patada Voladora",
            "Muévete junto a un enemigo visible, atácalo +1; si lo derrotas ocupa su casilla.",
            SpellElement::Style,
            SpellEffect::FlyingKick,
        )
        .mind_cost(1),
        Spell::new(
            "Manos Curativas",
            "Un héroe adyacente (no tú) recupera 2 Puntos Corporales.",
            SpellElement::Style,
            SpellEffect::HealingHands,
        )
        .mind_cost(1),
        // Hazañas del Caballero (1 uso por misión; textos en
        // docs/fuentes/expansiones-07-11.md §09.2).
        Spell::new(
            "Parada con Escudo",
            "Cancela el próximo daño a un aliado adyacente. Requiere escudo.",
            SpellElement::Deed,
            SpellEffect::ShieldParry,
        ),
        Spell::new(
            "Reto del Caballero",
            "El próximo errante aparece junto a ti y te ataca.",
            SpellElement::Deed,
            SpellEffect::KnightChallenge,
        ),
        // Hechizos élficos del Elfo (grupo propio de 8; textos en
        // docs/fuentes/expansiones-07-11.md §08.1.4).
        Spell::new(
            "Desaparecer",
            "Invisible y doble movimiento hasta tu próximo turno.",
            SpellElement::Elven,
            SpellEffect::Vanish,
        ),
        Spell::new(
            "Detener el Tiempo",
            "Juegas dos turnos seguidos (1/misión).",
            SpellElement::Elven,
            SpellEffect::TimeStop,
        ),
        Spell::new(
            "Frenar",
            "El monstruo pierde su siguiente turno.",
            SpellElement::Elven,
            SpellEffect::Stun,
        ),
        Spell::new(
            "Fuego Hipnótico",
            "1 dado por mente del objetivo; con blanco, hipnotizado.",
            SpellElement::Elven,
            SpellEffect::HypnoticFire,
        ),
        Spell::new(
            "Madera Torcida",
            "Destruye un arma de madera (ataque a 1).",
            SpellElement::Elven,
            SpellEffect::WarpWood,
        ),
        Spell::new(
            "Regresión",
            "-1 ataque y defensa al objetivo hasta fin de misión.",
            SpellElement::Elven,
            SpellEffect::Regression,
        ),
        Spell::new(
            "Sueño Profundo",
            "Duerme; despierta con daño o 6 por mente.",
            SpellElement::Elven,
            SpellEffect::DeepSleep,
        )
        .not_undead(),
        Spell::new(
            "Imagen Doble",
            "Crea una copia que absorbe el próximo ataque que te alcance.",
            SpellElement::Elven,
            SpellEffect::MirrorImage,
        ),
        // Plegarias del Sacerdote Guerrero (elige 3 al empezar cada misión).
        Spell::new(
            "Imposición de manos",
            "Cura hasta 4 Puntos de Cuerpo a ti o a un héroe adyacente ortogonal.",
            SpellElement::Prayer,
            SpellEffect::PrayerHeal,
        ),
        Spell::new(
            "Furia de Sigmar",
            "Tu próximo ataque gana +1 dado (+2 contra no-muertos) y puedes atacar este mismo turno.",
            SpellElement::Prayer,
            SpellEffect::PrayerFury,
        ),
        Spell::new(
            "Restauración Divina",
            "Todos los héroes de tu habitación o pasillo recuperan 1 Cuerpo o 1 Mente.",
            SpellElement::Prayer,
            SpellEffect::PrayerRestore,
        ),
        Spell::new(
            "Luz purificadora",
            "3 puntos de daño a un enemigo visible; los no-muertos no pueden defenderse.",
            SpellElement::Prayer,
            SpellEffect::PrayerLight,
        ),
        Spell::new(
            "Rectitud de Sigmar",
            "+1 dado de defensa a los héroes de tu habitación o pasillo mientras veas enemigos.",
            SpellElement::Prayer,
            SpellEffect::PrayerRighteousness,
        ),
        Spell::new(
            "Justicia de Sigmar",
            "+1 dado de ataque a los héroes de tu habitación o pasillo mientras veas enemigos.",
            SpellElement::Prayer,
            SpellEffect::PrayerJustice,
        ),
        Spell::new(
            "Oración",
            "Sin enemigos a la vista, recupera un uso de otra plegaria. Una vez por misión.",
            SpellElement::Prayer,
            SpellEffect::PrayerOration,
        ),
    ]
}

pub fn by_name(name: &str) -> Option<Spell> {
    let needle = name.trim().to_lowercase();
    catalog()
        .into_iter()
        .find(|spell| spell.name.to_lowercase() == needle)
}

pub fn by_element(element: SpellElement) -> Vec<Spell> {
    catalog()
        .into_iter()
        .filter(|spell| spell.element == element)
        .collect()
}
