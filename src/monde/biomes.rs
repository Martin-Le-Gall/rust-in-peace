//! Biomes de la carte : chacun a son élément et sa difficulté.

use crate::arsenal::elements::Element;

/// Les quatre biomes de la carte.
#[derive(Clone, Copy)]
pub enum Biome {
    Foret,
    Desert,
    Mer,
    Montagne,
}

impl Biome {
    /// Renvoie le nom du biome, pour l'affichage.
    pub fn nom(&self) -> &'static str {
        match self {
            Biome::Foret => "Forêt",
            Biome::Desert => "Désert",
            Biome::Mer => "Mer",
            Biome::Montagne => "Montagne",
        }
    }

    /// Élément des animaux et des monstres du biome.
    pub fn element(&self) -> Element {
        match self {
            Biome::Foret => Element::Terre,
            Biome::Desert => Element::Feu,
            Biome::Mer => Element::Eau,
            Biome::Montagne => Element::Glace,
        }
    }

    /// Difficulté du biome, de 1 (Forêt, biome de départ) à 4.
    pub fn difficulte(&self) -> u32 {
        match self {
            Biome::Foret => 1,
            Biome::Desert => 2,
            Biome::Mer => 3,
            Biome::Montagne => 4,
        }
    }

    /// Multiplicateur appliqué aux stats et à l'xp des monstres du biome :
    /// x1 en Forêt, puis +0.25 par niveau de difficulté.
    pub fn multiplicateur(&self) -> f32 {
        1.0 + 0.25 * (self.difficulte() - 1) as f32
    }
}
