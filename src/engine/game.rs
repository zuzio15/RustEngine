use std::collections::HashSet;
use std::io;
use eframe::egui;
use crate::structure::Scene;
use crate::systems::{check_pickable_item_collision, move_character, Vector2d};

pub fn game_main(scene: &mut Scene){
    //potem przez to bedzie przechodzil caly input 
}

pub fn collect_input(scene: &mut Scene,inputs:HashSet<egui::Key>){
    let mut direction = Vector2d::new(0.0,0.0);

    for input in inputs{
        match input {
            egui::Key::A => { direction.x=direction.x-1f32;  },
            egui::Key::S => {direction.y=direction.y+1f32; },
            egui::Key::D => {direction.x=direction.x+1f32; },
            egui::Key::W => {direction.y=direction.y-1f32; },
            _=>{},

        }
    }
    if direction.x !=0f32 || direction.y!=0f32{//zamienic na equals!!!!!!!!!
        scene.character.velocity=direction*scene.character.speed;
        println!("ustawiam predkosc");
        scene.character.is_moving=false;

    }

}

pub fn update_character(scene:&mut Scene){
    if scene.character.velocity.x !=0f32 || scene.character.velocity.y !=0f32{
        move_character(scene);
        println!("odpalam move character");
        println!("test");
    }
    println!("odpalam update character");
}





