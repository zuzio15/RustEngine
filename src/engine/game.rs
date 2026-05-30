use std::collections::HashSet;
use std::io;
use eframe::egui;
use crate::structure::Scene;
use crate::systems::{check_pickable_item_collision, move_character, Vector2d};

pub fn game_main(scene: &mut Scene){
    //potem przez to bedzie przechodzil caly input 
}

pub fn collect_input(scene: &mut Scene,inputs:HashSet<egui::Key>){

    //if scene.character.is_moving { return; } //questionable?

    let mut direction = Vector2d::new(0.0,0.0);

    for input in inputs{
        match input {
            egui::Key::A => { direction.x=direction.x-1f32;  },
            egui::Key::S => {direction.y=direction.y+1f32; },
            egui::Key::D => {direction.x=direction.x+1f32; },
            egui::Key::W => {direction.y=direction.y-10f32; }, //na raziw ustawiam żeby bylo widac skok
            _=>{},

        }
    }
    scene.character.velocity.x = direction.x * scene.character.speed;
    if direction.x != 0.0 {
        scene.character.movement_counter = 0;
    }
    if direction.y != 0.0 {
        scene.character.velocity.y = direction.y * scene.character.speed;
    }

}

pub fn update_character(scene:&mut Scene){

    move_character(scene);
    //wywołać can interact ale tylko jak coś się wydarzyło?
    println!("odpalam move character");
    println!("test");
    
}





