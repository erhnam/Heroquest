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
    /// Hechizos que solo aparecen en pergaminos de expansión.
    Scroll,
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
            SpellElement::Scroll => "Pergamino",
        }
    }
}

/// Estilos Elementales del Monje (HQ21).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MonkStyle {
    Air,
    Earth,
    Water,
    Fire,
}

impl MonkStyle {
    pub const ALL: [MonkStyle; 4] = [
        MonkStyle::Air,
        MonkStyle::Earth,
        MonkStyle::Water,
        MonkStyle::Fire,
    ];

    pub fn index(self) -> usize {
        match self {
            MonkStyle::Air => 0,
            MonkStyle::Earth => 1,
            MonkStyle::Water => 2,
            MonkStyle::Fire => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MonkStyle::Air => "Aire",
            MonkStyle::Earth => "Tierra",
            MonkStyle::Water => "Agua",
            MonkStyle::Fire => "Fuego",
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
    /// Frenar (Elfo): movimiento a 1 casilla y -1 ataque/defensa mientras
    /// el monstruo siga en la línea de visión del lanzador.
    Slow,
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
    /// Desaparecer (Elfo): invisible; se mueve sin ser visto si saca 8 o
    /// menos en sus dados rojos y falla con 9-12.
    Vanish,
    /// Detener el Tiempo (Elfo): el héroe objetivo juega otro turno.
    TimeStop,
    /// Fuego Hipnótico (Elfo): toda figura de la sala/pasillo tira 1 Dado
    /// Rojo; si supera su Mente queda paralizada 3 turnos.
    HypnoticFire,
    /// Madera Torcida (Elfo): inutiliza un arma de madera (ataque a 1).
    WarpWood,
    /// Regresión (Elfo): el Héroe objetivo repite su turno por completo.
    Regression,
    /// Sueño Profundo (Elfo): duerme hasta el siguiente turno de Zargon.
    DeepSleep,
    /// Imagen Doble (Elfo): con 1-3 en 1 Dado Rojo la imagen recibe el ataque.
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
    /// Restauración Divina: cada héroe de la sala o sección de pasillo recupera 1 Cuerpo o 1 Mente.
    PrayerRestore,
    /// Luz purificadora: reparte 3 daños entre enemigos visibles; los no-muertos no defienden.
    PrayerLight,
    /// Rectitud de Sigmar: +1 defensa a los héroes de la sala mientras haya enemigos.
    PrayerRighteousness,
    /// Justicia de Sigmar: +1 ataque a los héroes de la sala mientras haya enemigos.
    PrayerJustice,
    /// Oración: recupera un uso de otra plegaria (sin enemigos a la vista).
    PrayerOration,
    /// Monje — Ojo de la Tormenta (Aire): ataque sin arma a todos los enemigos
    /// adyacentes, incluidos los diagonales.
    MonkStormEye,
    /// Monje — Dragón Volador (Aire): éxito automático al saltar una trampa.
    MonkDragonFlight,
    /// Monje — Hablar con la Piedra (Tierra): buscar puertas secretas y
    /// trampas con una misma acción.
    MonkSpeakStone,
    /// Monje — Fuerza de Montaña (Tierra): +2 dados de Ataque adicionales en
    /// un ataque sin arma.
    MonkMountainStrength,
    /// Monje — Torrente Giratorio (Agua): cancela el próximo Daño sufrido.
    MonkWhirlpool,
    /// Monje — Marejada (Agua): reparte el movimiento antes y después de la
    /// acción.
    MonkTide,
    /// Monje — Espíritu Ardiente (Fuego): rayo recto o diagonal de 2 puntos
    /// de Daño a cada enemigo hasta pared o puerta cerrada.
    MonkBlazingSpirit,
    /// Monje — Toque de Infierno Infinito (Fuego): 1 daño adyacente y 2 más
    /// al final del siguiente turno del objetivo.
    MonkInfernalTouch,
    /// Escalofrío (pergamino de El Horror Congelado): 1 daño corporal a un
    /// monstruo adyacente ortogonal, sin defensa.
    Frostbite,
    /// Tormenta de Hielo (pergamino): área 2x2, 3 dados de Combate sin defensa.
    IceStorm,
    /// Puente de Hielo (pergamino): puente permanente sobre fosos/trampas.
    IceBridge,
    /// Recuperación Psíquica (pergamino): restaura todos los PM del objetivo.
    PsychicRecovery,
    /// Patinar (pergamino): +6 al movimiento y atraviesa Héroes/Monstruos.
    Skate,
    /// Calidez (pergamino): restaura hasta 3 PC al objetivo.
    Calidez,
    /// Rayo Mortífero (pergamino): 2 daños en línea recta hasta pared/puerta.
    LightningLine,
    /// Elfa Exploradora — Ataque Múltiple: 3 ataques a un mismo enemigo;
    /// solo se defiende del primero.
    RangerVolley,
    /// Elfa Exploradora — Ataque Múltiple (3 objetivos): un ataque a cada uno
    /// de 3 enemigos distintos en línea de visión.
    RangerVolleyMulti,
    /// Elfa Exploradora — Golpe Letal: el próximo ataque cuerpo a cuerpo
    /// inflige 2 Puntos de Cuerpo sin que puedan pararlo.
    RangerLethal,
}

impl SpellEffect {
    /// Estilo elemental del que depende esta técnica del Monje.
    pub fn monk_style(self) -> Option<MonkStyle> {
        match self {
            SpellEffect::MonkStormEye | SpellEffect::MonkDragonFlight => Some(MonkStyle::Air),
            SpellEffect::MonkSpeakStone | SpellEffect::MonkMountainStrength => {
                Some(MonkStyle::Earth)
            }
            SpellEffect::MonkWhirlpool | SpellEffect::MonkTide => Some(MonkStyle::Water),
            SpellEffect::MonkBlazingSpirit | SpellEffect::MonkInfernalTouch => {
                Some(MonkStyle::Fire)
            }
            _ => None,
        }
    }

    /// Técnicas que se activan automáticamente en su disparador y no desde el
    /// menú de habilidades como acción.
    pub fn monk_automatic(self) -> bool {
        matches!(
            self,
            SpellEffect::MonkDragonFlight
                | SpellEffect::MonkMountainStrength
                | SpellEffect::MonkWhirlpool
        )
    }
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

impl Spell {
    pub fn monk_style(&self) -> Option<MonkStyle> {
        if self.element == SpellElement::Style {
            self.effect.monk_style()
        } else {
            None
        }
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
            "La próxima vez que el Héroe ataque podrá tirar 2 Dados extra. Se rompe cuando no hay Monstruos en su Línea de Visión.",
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
            "Abre cualquier Puerta del Tablero o ataca a un Monstruo visible con 5 Dados de Combate.",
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
            "El Héroe objetivo puede atravesar paredes en su siguiente movimiento.",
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
            "Lanza este Hechizo en el turno de un Monstruo después de sufrir daño: reduce ese daño a cero y muévete a cualquier casilla desocupada que puedas ver.",
            SpellElement::Dark,
            SpellEffect::DarkWings,
        ),
        // Naturaleza (Druida)
        Spell::new(
            "Cambio de Forma",
            "+1 defensa y +1 ataque contra Monstruos adyacentes hasta sufrir daño. Se recupera al volver a los PC máximos.",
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
            "Restaura hasta 2 Puntos Corporales a un Héroe o revela trampas y puertas secretas visibles.",
            SpellElement::Nature,
            SpellEffect::FairyReveal,
        ),
        // Estilos Elementales del Monje (HQ21): 4 estilos x 2 técnicas.
        Spell::new(
            "Ojo de la Tormenta",
            "Como una Acción, realiza un Ataque sin Arma contra todos los Enemigos Adyacentes. Esta técnica te permite Atacar en Diagonal. Tras utilizarse, el Estilo Elemental de Aire se agota.",
            SpellElement::Style,
            SpellEffect::MonkStormEye,
        ),
        Spell::new(
            "Dragón Volador",
            "Tienes éxito automático cuando intentes Saltar por encima de una Trampa. Tras utilizarse, el Estilo Elemental de Aire se agota.",
            SpellElement::Style,
            SpellEffect::MonkDragonFlight,
        ),
        Spell::new(
            "Hablar con la Piedra",
            "Busca Puertas Secretas y Trampas con una misma acción. Tras utilizarse, el Estilo Elemental de Tierra se agota.",
            SpellElement::Style,
            SpellEffect::MonkSpeakStone,
        ),
        Spell::new(
            "Fuerza de Montaña",
            "Tira 2 Dados de Ataque adicionales en un Ataque sin Arma. Tras utilizarse, el Estilo Elemental de Tierra se agota.",
            SpellElement::Style,
            SpellEffect::MonkMountainStrength,
        ),
        Spell::new(
            "Torrente Giratorio",
            "Activa esta Técnica cuando sufras Daño para cancelar dicho Daño, aunque sea durante el Turno de un Monstruo. Tras utilizarse, el Estilo Elemental de Agua se agota.",
            SpellElement::Style,
            SpellEffect::MonkWhirlpool,
        ),
        Spell::new(
            "Marejada",
            "Activa esta Técnica en tu Turno para repartir tu tirada total de Movimiento entre antes y después de realizar tu Acción. Tras utilizarse, el Estilo Elemental de Agua se agota.",
            SpellElement::Style,
            SpellEffect::MonkTide,
        ),
        Spell::new(
            "Espíritu Ardiente",
            "Como una Acción, emite un brillante rayo de energía desde el centro de tu alma. Este rayo puede ir Recto o en Diagonal y continúa hasta encontrarse con una Pared o una Puerta cerrada. Cada Enemigo impactado por el rayo sufre un Daño de 2 Puntos Corporales. Tras utilizarse, el Estilo Elemental de Fuego se agota. Los Estilos Elementales de Aire, Agua y Tierra deben estar agotados antes de activar el Estilo Elemental de Fuego.",
            SpellElement::Style,
            SpellEffect::MonkBlazingSpirit,
        ),
        Spell::new(
            "Toque de Infierno Infinito",
            "Como una Acción, inflige un Daño de 1 Punto Corporal a un Enemigo Adyacente. El objetivo sufrirá un Daño adicional de 2 Puntos Corporales al final de su siguiente turno. Tras utilizarse, el Estilo Elemental de Fuego se agota. Los Estilos Elementales de Aire, Agua y Tierra deben estar agotados antes de activar el Estilo Elemental de Fuego.",
            SpellElement::Style,
            SpellEffect::MonkInfernalTouch,
        ),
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
        // Habilidades de la Elfa Exploradora (Ranger), 1 uso por misión.
        Spell::new(
            "Ataque Múltiple",
            "Ataca 3 veces a un mismo adversario; solo se defiende del primer ataque. Una vez por misión.",
            SpellElement::Deed,
            SpellEffect::RangerVolley,
        ),
        Spell::new(
            "Ataque Múltiple (3 objetivos)",
            "Ataca una vez a cada uno de 3 objetivos diferentes en línea de visión. Una vez por misión.",
            SpellElement::Deed,
            SpellEffect::RangerVolleyMulti,
        ),
        Spell::new(
            "Golpe Letal",
            "Tu próximo ataque cuerpo a cuerpo inflige 2 Puntos de Cuerpo sin que pueda ser parado. Una vez por misión.",
            SpellElement::Deed,
            SpellEffect::RangerLethal,
        ),
        // Hechizos élficos del Elfo (grupo propio de 8; textos en
        // docs/fuentes/expansiones-07-11.md §08.1.4).
        Spell::new(
            "Desaparecer",
            "El Héroe objetivo se mueve sin ser visto si saca 8 o menos en sus Dados Rojos de Movimiento; con 9-12 el efecto termina. Solo puede moverse y abrir puertas.",
            SpellElement::Elven,
            SpellEffect::Vanish,
        ),
        Spell::new(
            "Detener el Tiempo",
            "El Héroe objetivo juega otro turno inmediatamente después de su turno normal.",
            SpellElement::Elven,
            SpellEffect::TimeStop,
        ),
        Spell::new(
            "Frenar",
            "Reduce el movimiento de un Monstruo a 1 casilla y le quita 1 dado al atacar o defender mientras siga en tu Línea de Visión.",
            SpellElement::Elven,
            SpellEffect::Slow,
        ),
        Spell::new(
            "Fuego Hipnótico",
            "Toda figura de la sala o pasillo (salvo el lanzador) tira 1 Dado Rojo; si supera su Mente queda paralizada 3 turnos.",
            SpellElement::Elven,
            SpellEffect::HypnoticFire,
        ),
        Spell::new(
            "Madera Torcida",
            "Inutiliza un arma de madera (báculo, arco o ballesta): el Monstruo queda con Ataque 1.",
            SpellElement::Elven,
            SpellEffect::WarpWood,
        ),
        Spell::new(
            "Regresión",
            "El Héroe objetivo puede volver a jugar su turno por completo. Lanzarlo no cuenta como tu acción.",
            SpellElement::Elven,
            SpellEffect::Regression,
        ),
        Spell::new(
            "Sueño Profundo",
            "Duerme a un Monstruo de 1 a 3 Puntos Mentales hasta el siguiente turno de Zargon; no puede defenderse mientras duerme.",
            SpellElement::Elven,
            SpellEffect::DeepSleep,
        ),
        Spell::new(
            "Imagen Doble",
            "Crea una imagen del Héroe objetivo; si un ataque tiene éxito, tira 1 Dado Rojo y con 1-3 la imagen sufre el ataque. Se rompe cuando el Héroe no ve Monstruos.",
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
            "Todos los héroes de tu habitación o sección de pasillo (incluido tú) recuperan 1 Cuerpo o 1 Mente a elección de cada uno.",
            SpellElement::Prayer,
            SpellEffect::PrayerRestore,
        ),
        Spell::new(
            "Luz purificadora",
            "Reparte 3 puntos de daño entre uno o más enemigos visibles; se defienden normalmente salvo los no-muertos, que reciben el daño directamente.",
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
        // Pergaminos de expansión (El Horror Congelado / La Cripta).
        Spell::new(
            "Escalofrío",
            "Causa 1 Punto de Daño Corporal a un Monstruo adyacente ortogonal; no puede defenderse.",
            SpellElement::Scroll,
            SpellEffect::Frostbite,
        ),
        Spell::new(
            "Tormenta de Hielo",
            "Ventisca 2x2: ataca con 3 Dados de Combate sin defensa a todos los Héroes y Monstruos del área (no en pasillos).",
            SpellElement::Scroll,
            SpellEffect::IceStorm,
        ),
        Spell::new(
            "Puente de Hielo",
            "Crea un puente permanente de Hielo Mágico sobre fosos, trampas, abismos, grietas o casillas heladas.",
            SpellElement::Scroll,
            SpellEffect::IceBridge,
        ),
        Spell::new(
            "Recuperación Psíquica",
            "Restaura todos los Puntos Mentales del Héroe objetivo.",
            SpellElement::Scroll,
            SpellEffect::PsychicRecovery,
        ),
        Spell::new(
            "Patinar",
            "Añade 6 al movimiento y permite atravesar Héroes y Monstruos durante este turno.",
            SpellElement::Scroll,
            SpellEffect::Skate,
        ),
        Spell::new(
            "Calidez",
            "Restaura hasta 3 Puntos Corporales al Héroe objetivo.",
            SpellElement::Scroll,
            SpellEffect::Calidez,
        ),
        Spell::new(
            "Rayo Mortífero",
            "Línea horizontal, vertical o diagonal: 2 Puntos de Daño a todos los Héroes o Monstruos hasta una pared o puerta cerrada.",
            SpellElement::Scroll,
            SpellEffect::LightningLine,
        ),
    ]
}

pub fn by_name(name: &str) -> Option<Spell> {
    let raw = name.trim().to_lowercase();
    // Los títulos de carta pueden llevar el tipo delante:
    // «Pergamino de Hechizo — Rayo Mortífero» / «...: Tempestad».
    let needle = raw
        .strip_prefix("pergamino de hechizo — ")
        .or_else(|| raw.strip_prefix("pergamino de hechizo: "))
        .unwrap_or(&raw)
        .trim()
        .to_string();
    catalog()
        .into_iter()
        .find(|spell| spell.name.to_lowercase() == needle || spell.name.to_lowercase() == raw)
}

pub fn by_element(element: SpellElement) -> Vec<Spell> {
    catalog()
        .into_iter()
        .filter(|spell| spell.element == element)
        .collect()
}
