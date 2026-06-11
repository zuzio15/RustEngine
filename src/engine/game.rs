use std::collections::HashSet;
use std::io;
use eframe::egui;
use eframe::egui::Key;
use crate::structure::Scene;
use crate::systems::{check_pickable_item_collision, move_character, Vector2d,Interaction};



pub fn collect_input(scene: &mut Scene,inputs:&HashSet<Key>){

    //if scene.character.is_moving { return; } //questionable?

    let mut direction = Vector2d::new(0.0,0.0);

    for input in inputs{
        match input {
            egui::Key::A => { direction.x=direction.x-1f32;  },
            egui::Key::S => {direction.y=direction.y+1f32; },
            egui::Key::D => {direction.x=direction.x+1f32; },
            egui::Key::W => {
                if scene.character.is_jumping==false{
                    direction.y=direction.y-5f32;
                    scene.character.is_jumping=true;
                }

                 }, //na raziw ustawiam żeby bylo widac skok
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

pub fn update_character(scene:&mut Scene,keys: &HashSet<Key>){

    let (hit_item,items)=move_character(scene);
    

    let mut to_execute = Vec::new();

    for (i, interaction) in scene.character.interactions.iter().enumerate() {
        if interaction.can_interact(scene, hit_item, &items, keys) {
            to_execute.push(i);
        }
    }

    for i in to_execute {
        let mut interaction = scene.character.interactions.remove(i);  //bardzo tymczasowe rozwiązanie

        interaction.execute_interaction(scene);

        scene.character.interactions.insert(i, interaction);
    }
    //println!("odpalam move character");
    println!("test");
    
}





