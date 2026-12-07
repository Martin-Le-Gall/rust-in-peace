mod arsenal;

use arsenal::elements::{multiplicateur, nom_element, Element};

fn main() {
    let feu = Element::Feu;
    let eau = Element::Eau;
    let terre = Element::Terre;
    println!("{} contre {} : x{}", nom_element(&eau), nom_element(&feu), multiplicateur(&eau, &feu));
    println!("{} contre {} : x{}", nom_element(&feu), nom_element(&eau), multiplicateur(&feu, &eau));
    println!("{} contre {} : x{}", nom_element(&terre), nom_element(&terre), multiplicateur(&terre, &terre));
}
