pub enum Element {
    Feu,
    Eau,
    Terre,
}

pub fn nom_element(element: &Element) -> &'static str {
    match element {
        Element::Feu => "Feu",
        Element::Eau => "Eau",
        Element::Terre => "Terre",
    }
}

pub fn multiplicateur(attaque: &Element, defense: &Element) -> f32 {
    match (attaque, defense) {
        (Element::Eau, Element::Feu) => 1.5,
        (Element::Feu, Element::Terre) => 1.5,
        (Element::Terre, Element::Eau) => 1.5,
        (Element::Feu, Element::Eau) => 0.5,
        (Element::Terre, Element::Feu) => 0.5,
        (Element::Eau, Element::Terre) => 0.5,
        _ => 1.0,
    }
}