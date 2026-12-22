use serde::{Deserialize, Serialize};

use crate::entity::shared::Potion;

/// Efecto de un Hechizo de Terror. Textos oficiales en
/// docs/fuentes/sistema-base.md §5. Solo Zargon; un uso por misión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrorEffect {
    /// Tempestad: el héroe pierde su siguiente turno.
    Tempest,
    /// Invocar Muertos Vivientes: 1d6 → 4 esq. / 3 esq+2 zom. / 2 zom+2 mom.
    SummonUndead,
    /// Invocar Orcos: 1d6 → 4 / 5 / 6 orcos.
    SummonOrcs,
    /// Dormir: el héroe no actúa; rompe con 6 por mente.
    Sleep,
    /// Oxidación: destruye un arma metálica o el yelmo.
    Oxidize,
    /// Rayo Mortífero: 2 de daño a todo en la línea hasta pared/puerta.
    Lightning,
    /// Bola en Llamas: 2 de daño; cada 5-6 en 2 rojos reduce 1.
    Fireball,
    /// Nube de Terror: paraliza a los héroes de la sala/pasillo.
    TerrorCloud,
    /// Dominación / Dominar: Zargon controla al héroe hasta el final del
    /// turno del lanzador.
    Dominate,
    /// Huída Fugaz: el lanzador desaparece a un lugar seguro.
    Escape,
    /// Miedo: el héroe ataca con 1 dado; rompe con 6 por mente.
    Fear,
    /// Tormenta de Fuego: 3 de daño en la habitación (save 2 rojos).
    Firestorm,
    /// Canalizar el Terror (Delthrak / Luna del Terror): 1 dado rojo;
    /// +1 por cada monstruo adyacente capaz de lanzarlo (y +1 junto al
    /// Núcleo de Cristal); 1-3 resiste, 4-5 1 PC, 6+ 2 PC.
    ChannelDread,
    /// Agarre Trepador (Delthrak): enreda a un Héroe; no puede moverse
    /// hasta que él mismo u otro Héroe adyacente destruya las enredaderas.
    CreepingGrasp,
    /// Explosión Mental (Horda del Ogro): ambos tiran dados de Mente; quien
    /// saque más calaveras inflige la diferencia en Puntos Mentales.
    MindBurst,
    /// Parálisis Mental (Horda del Ogro): ambos tiran dados de Combate
    /// iguales a su Mente; cada calavera del atacante congela al defensor un
    /// turno (0 calaveras no tiene efecto).
    MindLock,
    /// Subyugación (Horda del Ogro / Dominar): tirada de Mente; con 2 o más
    /// calaveras del atacante el defensor queda bajo control hasta el final
    /// del turno del lanzador.
    Subjugate,
    /// El Horror Congelado.
    Chill,
    IceStorm,
    Skate,
    Calm,
    MindFreeze,
    IceWall,
    /// La Maga del Espejo.
    CounterSpell,
    MagicMirror,
    SpellBind,
    SummonWolves,
    Lycanthropy,
    Reanimate,
    RestoreTerror,
    /// La Luna del Terror.
    SummonSpecters,
    DreadLights,
    /// La Cripta de la Oscuridad Perpetua.
    AcidBreath,
    /// Magrian (La Luna del Terror): Terror puro que paraliza si no se resiste.
    Terror,
    /// Magrian: consume la magia del Héroe (modificadores y próximo hechizo).
    ConsumeMagic,
    /// Magrian: refleja el próximo Hechizo de Héroe dirigido al lanzador.
    Reflection,
    /// Magrian: intercambia su posición con la del Héroe objetivo.
    AlterReality,
    /// Kessandria (El Retorno del Señor de los Brujos): nube que confunde y
    /// paraliza a los Héroes de la habitación.
    ChaosCloud,
    /// Orden Imperiosa (Tormuk / Gárgola): el Héroe objetivo obedece a Zargon
    /// hasta el final del turno del lanzador.
    ImperiousOrder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerrorSpell {
    pub name: String,
    pub description: String,
    pub effect: TerrorEffect,
    /// Se puede lanzar "a voluntad" (sin consumir el uso por misión).
    #[serde(default)]
    pub at_will: bool,
}

impl TerrorSpell {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        effect: TerrorEffect,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            effect,
            at_will: false,
        }
    }

    pub fn at_will(mut self) -> Self {
        self.at_will = true;
        self
    }
}

/// Los 12 Hechizos de Terror oficiales más los dos de Delthrak
/// (Canalizar el Terror y Agarre Trepador).
pub fn catalog() -> Vec<TerrorSpell> {
    vec![
        TerrorSpell::new(
            "Tempestad",
            "El héroe pierde su siguiente turno.",
            TerrorEffect::Tempest,
        ),
        TerrorSpell::new(
            "Invocar Muertos Vivientes",
            "Rodea al lanzador de esqueletos, zombis o momias (1 Dado Rojo).",
            TerrorEffect::SummonUndead,
        ),
        TerrorSpell::new(
            "Invocar Orcos",
            "Rodea al lanzador de orcos (1 Dado Rojo).",
            TerrorEffect::SummonOrcs,
        ),
        TerrorSpell::new(
            "Dormir",
            "El héroe duerme (no actúa); rompe con 6 por mente.",
            TerrorEffect::Sleep,
        ),
        TerrorSpell::new(
            "Oxidación",
            "Un arma metálica o el yelmo se vuelve inútil para siempre.",
            TerrorEffect::Oxidize,
        ),
        TerrorSpell::new(
            "Rayo Mortífero",
            "2 de daño a todo en línea recta hasta pared o puerta.",
            TerrorEffect::Lightning,
        ),
        TerrorSpell::new(
            "Bola en Llamas",
            "2 de daño; cada 5-6 en 2 rojos reduce 1.",
            TerrorEffect::Fireball,
        ),
        TerrorSpell::new(
            "Nube de Terror",
            "Paraliza a los héroes de la sala o pasillo.",
            TerrorEffect::TerrorCloud,
        ),
        TerrorSpell::new(
            "Dominación",
            "Controla al héroe como un monstruo hasta el final del turno del lanzador.",
            TerrorEffect::Dominate,
        ),
        TerrorSpell::new(
            "Huída Fugaz",
            "El lanzador desaparece a un lugar seguro.",
            TerrorEffect::Escape,
        ),
        TerrorSpell::new(
            "Miedo",
            "El héroe ataca con 1 dado; rompe con 6 por mente.",
            TerrorEffect::Fear,
        ),
        TerrorSpell::new(
            "Tormenta de Fuego",
            "3 de daño en la habitación (save 2 rojos). No en pasillos.",
            TerrorEffect::Firestorm,
        ),
        TerrorSpell::new(
            "Canalizar el Terror",
            "Tira 1 Dado Rojo; +1 por cada Monstruo adyacente capaz de lanzarlo. 1-3 resiste, 4-5 pierde 1 PC, 6+ pierde 2 PC.",
            TerrorEffect::ChannelDread,
        ),
        TerrorSpell::new(
            "Agarre Trepador",
            "Enreda a un Héroe: no puede moverse hasta que él u otro Héroe adyacente destruya las enredaderas con una acción.",
            TerrorEffect::CreepingGrasp,
        ),
        TerrorSpell::new(
            "Explosión Mental",
            "Atacante y defensor tiran dados de Combate iguales a su Mente; quien saque más calaveras inflige la diferencia en Puntos Mentales.",
            TerrorEffect::MindBurst,
        ),
        TerrorSpell::new(
            "Parálisis Mental",
            "Atacante y defensor tiran dados de Combate iguales a su Mente; por cada calavera del atacante el defensor queda paralizado un turno (1 dado de Defensa, sin mover/atacar/actuar). Con 0 calaveras no tiene efecto; al final de cada turno paralizado rompe con 3+ calaveras.",
            TerrorEffect::MindLock,
        ),
        TerrorSpell::new(
            "Subyugación",
            "Atacante y defensor tiran dados de Combate iguales a su Mente; si el atacante saca 2 o más calaveras, el defensor queda dominado hasta el final del turno del lanzador.",
            TerrorEffect::Subjugate,
        ),
        // El Horror Congelado
        TerrorSpell::new(
            "Escalofrío",
            "Causa 1 Punto de Daño Corporal a cualquier Héroe o Monstruo adyacente ortogonal; no puede defenderse.",
            TerrorEffect::Chill,
        ),
        TerrorSpell::new(
            "Tormenta de Hielo",
            "Ventisca 2x2: ataca con 3 Dados de Combate sin defensa a todos los Héroes y Monstruos del área (no en pasillos).",
            TerrorEffect::IceStorm,
        ),
        TerrorSpell::new(
            "Patinar",
            "Permite mover hasta 12 casillas y atravesar Héroes y Monstruos durante un turno.",
            TerrorEffect::Skate,
        ),
        TerrorSpell::new(
            "Calma",
            "Restaura hasta 3 Puntos Corporales al lanzador o a cualquier Monstruo.",
            TerrorEffect::Calm,
        ),
        TerrorSpell::new(
            "Congelación Mental",
            "El Héroe tira 1 Dado de Combate por cada PM: con algún Escudo Blanco conserva 1 PM; sin escudos, sus PM quedan a 0.",
            TerrorEffect::MindFreeze,
        ),
        TerrorSpell::new(
            "Muro de Hielo",
            "Crea hasta 4 casillas de Hielo Sólido que bloquean el movimiento pero no la Línea de Visión.",
            TerrorEffect::IceWall,
        ),
        // La Maga del Espejo
        TerrorSpell::new(
            "Contrahechizo",
            "Intenta cancelar un Hechizo de Héroe: tira 1 Dado Rojo + PM; si supera al Héroe, el Hechizo se cancela.",
            TerrorEffect::CounterSpell,
        ),
        TerrorSpell::new(
            "Espejo Mágico",
            "Devuelve a un Héroe el Hechizo que haya lanzado sobre el Monstruo.",
            TerrorEffect::MagicMirror,
        ),
        TerrorSpell::new(
            "Estallido Mental",
            "Paraliza a un Héroe en Línea de Visión: no se mueve ni ataca y defiende con 1 dado; se rompe con un 6 en Dado Rojo por PM.",
            TerrorEffect::SpellBind,
        ),
        TerrorSpell::new(
            "Invocar Lobos",
            "Invoca Lobos Gigantes (1-2: 1; 3-4: 2; 5-6: 3) junto al lanzador.",
            TerrorEffect::SummonWolves,
        ),
        TerrorSpell::new(
            "La Maldición del Hombre Lobo",
            "El Héroe tira 1 Dado Rojo: con 6 no pasa nada; con otro resultado sufre la maldición del Hombre Lobo.",
            TerrorEffect::Lycanthropy,
        ),
        TerrorSpell::new(
            "Reanimación",
            "Reanima a todos los Esqueletos, Momias y Zombis derrotados en la misma Habitación con todos sus PC.",
            TerrorEffect::Reanimate,
        ),
        TerrorSpell::new(
            "Restaurar Terror",
            "Restaura hasta 6 Puntos Corporales al lanzador o a un Monstruo en su Línea de Visión.",
            TerrorEffect::RestoreTerror,
        ),
        // La Luna del Terror
        TerrorSpell::new(
            "Invocar Espectros",
            "Invoca Espectros junto al lanzador (1-2: 1; 3-5: 2; 6: 3).",
            TerrorEffect::SummonSpecters,
        ),
        TerrorSpell::new(
            "Luces del Terror",
            "Un Héroe en Línea de Visión sufre +1 Dado de Ataque de todos los Monstruos; se neutraliza con 5-6 en Dado Rojo.",
            TerrorEffect::DreadLights,
        ),
        // La Cripta de la Oscuridad Perpetua
        TerrorSpell::new(
            "Aliento Ácido (Venim)",
            "Llena de ácido la Habitación: 3 Puntos de Daño Corporal a todos los Héroes y Monstruos (salvo el lanzador); 2 Dados Rojos reducen 1 por cada 5-6.",
            TerrorEffect::AcidBreath,
        ),
        // Jefes con habilidades únicas (aproximación fiel al texto de misión).
        TerrorSpell::new(
            "Terror",
            "Magrian desata el Terror: el Héroe tira 1 Dado Rojo; con 5-6 resiste, si no pierde su siguiente turno.",
            TerrorEffect::Terror,
        ),
        TerrorSpell::new(
            "Consumir Magia",
            "Consume la magia del Héroe: pierde sus modificadores activos y no puede lanzar hechizos en su próximo turno.",
            TerrorEffect::ConsumeMagic,
        ),
        TerrorSpell::new(
            "Reflexión",
            "Prepara un reflejo: el próximo Hechizo de Héroe dirigido al lanzador rebota contra él.",
            TerrorEffect::Reflection,
        ),
        TerrorSpell::new(
            "Alterar Realidad",
            "Intercambia la posición de Magrian con la del Héroe objetivo.",
            TerrorEffect::AlterReality,
        ),
        TerrorSpell::new(
            "Nube del Caos",
            "Nube mágica que paraliza a todos los Héroes de la habitación y les hace perder 1 PM.",
            TerrorEffect::ChaosCloud,
        ),
        TerrorSpell::new(
            "Orden Imperiosa",
            "El Héroe objetivo obedece una orden de Zargon hasta el final del turno del lanzador.",
            TerrorEffect::ImperiousOrder,
        ),
    ]
}

pub fn by_name(name: &str) -> Option<TerrorSpell> {
    let needle = name.trim().to_lowercase();
    // Delthrak renombra el hechizo básico «Bola en Llamas» como
    // «Bola de Fuego»: mismo efecto exacto.
    if needle == "bola de fuego" || needle == "ball of flame" {
        let mut spell = catalog()
            .into_iter()
            .find(|spell| spell.effect == TerrorEffect::Fireball)?;
        spell.name = "Bola de Fuego".to_string();
        return Some(spell);
    }
    let normalized = match needle.as_str() {
        "channel dread" => "canalizar el terror",
        "creeping grasp" | "grasping vines" => "agarre trepador",
        "summon orcs" => "invocar orcos",
        "fear" => "miedo",
        "lightning bolt" => "rayo mortífero",
        "summon undead" => "invocar muertos vivientes",
        "mind burst" => "explosión mental",
        "mind lock" => "parálisis mental",
        "subjugate" | "dominar" => "subyugación",
        "sleep" => "dormir",
        "tempest" => "tempestad",
        "firestorm" => "tormenta de fuego",
        "dominate" => "dominación",
        "escape" => "huída fugaz",
        "terror cloud" => "nube de terror",
        "oxidize" => "oxidación",
        "chill" => "escalofrío",
        "ice storm" => "tormenta de hielo",
        "skate" => "patinar",
        "calm" => "calma",
        "mind freeze" => "congelación mental",
        "ice wall" => "muro de hielo",
        "counter spell" | "counterspell" => "contrahechizo",
        "magic mirror" => "espejo mágico",
        "mind bind" | "spell bind" => "estallido mental",
        "summon wolves" => "invocar lobos",
        "lycanthropy" | "werewolf curse" => "la maldición del hombre lobo",
        "reanimate" => "reanimación",
        "restore dread" => "restaurar terror",
        "summon specters" | "summon spectres" => "invocar espectros",
        "dread lights" => "luces del terror",
        "acid breath" | "aliento ácido" | "aliento acido" => "aliento ácido (venim)",
        "nube del caos" | "chaos cloud" => "nube del caos",
        "orden imperiosa" | "imperious order" => "orden imperiosa",
        "consumir magia" | "consume magic" => "consumir magia",
        "reflexión" | "reflexion" | "reflection" => "reflexión",
        "alterar realidad" | "alter reality" => "alterar realidad",
        "terror" => "terror",
        other => other,
    };
    catalog().into_iter().find(|spell| {
        spell.name.to_lowercase() == normalized
            || spell.name.to_lowercase() == needle
            || spell.name.to_lowercase().replace('í', "i") == normalized.replace('í', "i")
    })
}

/// Hechizos iniciales del Hechicero del Caos (provisional: 3 de misión).
pub fn chaos_sorcerer_spells() -> Vec<TerrorSpell> {
    ["Bola en Llamas", "Miedo", "Dormir"]
        .into_iter()
        .filter_map(by_name)
        .collect()
}

/// Gárgola jefa con magia (provisional).
pub fn gargoyle_spells() -> Vec<TerrorSpell> {
    ["Bola en Llamas"].into_iter().filter_map(by_name).collect()
}

/// Pociones que puede vender la Tienda del Alquimista.
pub fn alchemist_stock() -> Vec<Potion> {
    vec![
        crate::entity::shared::potion::shop_healing_potion(),
        crate::entity::shared::potion::shop_greater_healing_potion(),
        crate::entity::shared::potion::magic_potion(),
        crate::entity::shared::potion::wisdom_potion(),
        crate::entity::shared::potion::spider_potion(),
        crate::entity::shared::potion::snake_potion(),
        crate::entity::shared::potion::delthrak_healing_potion(),
    ]
}
