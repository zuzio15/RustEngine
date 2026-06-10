use std::hash::{Hash, Hasher};
use eframe::egui::Color32;
use crate::systems::Vector2d;

#[derive(Clone)]


pub struct Item{
    pub item_id: i32,
    pub position: Vector2d,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) is_solid: bool,
    pub(crate) is_pickable: bool,
    pub(crate) color: Color32
}

impl Item{
    pub(crate) fn new(item_id: i32, position: Vector2d, width: f32, height: f32, is_solid: bool, is_pickable: bool,color:Color32) ->Item{
        Item{
            item_id,
            position,
            width,
            height,
            is_solid,
            is_pickable,
            color
        }

    }
}

impl Eq for Item{}
impl PartialEq for Item{
    fn eq(&self, other: &Self) -> bool {
        self.item_id == other.item_id
    }
}

impl Hash for Item {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.item_id.hash(state);
    }
}