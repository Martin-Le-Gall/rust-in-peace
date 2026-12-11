use crate::arsenal::elements::Element;

pub struct Competences {
    pub pv: f32,
    pub force: u32,
    pub portee: u32,
    pub regeneration: u32,
    pub defense: u32,
    pub vitesse_attaque: u32,
    pub element: Element,
}