use std::collections::{HashMap, HashSet};
use eframe::egui;
use eframe::egui::Color32;
use crate::structure::Item;
use crate::systems::{Interaction, Vector2d};

#[derive(Clone)]
pub struct Character {
    pub(crate) character_id: i32,
    pub(crate) position: Vector2d,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) velocity: Vector2d,
    pub(crate) speed: f32,    
    //jump_height: f32,
    pub inventory: HashSet<Item>,
    //acceleration: Vector2d
     is_solid: bool,
    pub is_moving: bool,
    pub movement_counter: i32,
    pub interactions: Vec<Interaction>,
    pub(crate) color: Color32,
    pub is_jumping:bool,

}

impl Character {
    pub fn new(character_id: i32, position:Vector2d, width: f32, height: f32, velocity: Vector2d, speed: f32,inventory: HashSet<Item>, is_solid: bool,color:Color32) -> Character {
        Character {
            character_id,
            position,
            width,
            height,
            is_solid,
            velocity,
            speed,
            inventory,
            is_moving:false,
            movement_counter: 0,
            interactions: Vec::new(),
            color,
            is_jumping:false,
        }

    }
    pub(crate)  fn delete_interaction(&mut self, idx:usize) {
        self.interactions.remove(idx);
    }
    
    pub (crate) fn add_interaction(&mut self, interaction: Interaction) {
        self.interactions.push(interaction);
    }
    
}