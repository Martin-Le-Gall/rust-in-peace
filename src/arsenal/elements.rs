#[derive(Clone, Copy)]
pub enum Element {
    Feu,
    Eau,
    Terre,
    Glace,
}

/// Renvoie le nom de l'élément, pour l'affichage.
pub fn nom_element(element: &Element) -> &'static str {
    match element {
        Element::Feu => "Feu",
        Element::Eau => "Eau",
        Element::Terre => "Terre",
        Element::Glace => "Glace",
    }
}

/// Indique si l'élément `attaque` est fort contre l'élément `defense`.
pub fn superiorite(attaque: &Element, defense: &Element) -> bool {
    matches!(
        (attaque, defense),
        (Element::Feu, Element::Terre) | (Element::Eau, Element::Feu) | (Element::Terre, Element::Glace) | (Element::Glace, Element::Eau)
    )
}

/// Multiplicateur de dégâts : x1.5 si l'attaque est forte, x0.5 si elle est faible, x1 sinon.
pub fn multiplicateur(attaque: &Element, defense: &Element) -> f32 {
    if superiorite(attaque, defense) {
        1.5
    } else if superiorite(defense, attaque) {
        0.5
    } else {
        1.0
    }
}
