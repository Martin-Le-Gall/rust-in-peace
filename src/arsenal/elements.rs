pub enum Element {
    Feu,
    Eau,
    Terre,
    Glace,
}

pub fn nom_element(element: &Element) -> &'static str {
    match element {
        Element::Feu => "Feu",
        Element::Eau => "Eau",
        Element::Terre => "Terre",
        Element::Glace => "Glace",
    }
}

pub fn superiorite(attaque: &Element, defense: &Element) -> bool{
    match (attaque, defense) {
        (Element::Feu, Element::Terre) => true,
        (Element::Eau, Element::Feu) => true,
        (Element::Terre, Element::Glace) => true,
        (Element::Glace, Element::Eau) => true,
        _ =>false,
    }
}

pub fn multiplicateur(attaque: &Element, defense: &Element) -> f32 {
    if superiorite(attaque, defense){
        1.5
    } else if superiorite(defense, attaque){
        0.5
    } else {
        1.0
    }
}