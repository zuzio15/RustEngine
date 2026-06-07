
mod structure;
mod engine;
mod ui;
mod systems;

use std::collections::HashSet;
use eframe::egui::Key;
use crate::structure::Scene;
use crate::structure::Character;
use crate::systems::{check_collision, EditData, Interaction, InteractionTrigger, InteractionType, Vector2d};
use crate::systems::InteractionType::{Delete, Edit};
use crate::ui::ui_main;

fn main() {
    let mut character = Character::new(1,Vector2d::new(10f32,0f32),30f32,80f32,Vector2d::new(0f32,0f32),100f32, HashSet::new(),true);

    let mut scene = Scene::new(character);

    scene.add_block(Vector2d::new(50f32,40f32),20f32,20f32,true);
    scene.add_block(Vector2d::new(100f32,200f32),20f32,20f32,true);
    scene.add_block(Vector2d::new(1f32,900f32),900f32,10f32,true);
    scene.add_block(Vector2d::new(1f32,1f32),900f32,10f32,true);
    scene.add_block(Vector2d::new(900f32,1f32),10f32,900f32,true);
    scene.add_block(Vector2d::new(1f32,1f32),10f32,900f32,true);


    scene.add_block(Vector2d::new(10f32,300f32),300f32,10f32,true);


    scene.add_item(Vector2d::new(200f32,200f32),30f32,30f32,true,false);
    scene.add_item(Vector2d::new(300f32,300f32),30f32,30f32,true,false);

    scene.character.interactions.push(Interaction::new(Delete,Vec::from([InteractionTrigger::ItemPickUp(0)]),1));

    scene.character.interactions.push(Interaction::new(Edit(1,EditData{position:None,width:Some(50f32),height: Some(50f32),is_solid:None,is_pickable:None})
                                                       ,Vec::from([InteractionTrigger::Keyboard(Key::E)]),1));



    /*
    let mut character2 = Character::new(1,Vector2d::new(30.0, 10.0),10.0, 20.0, Vector2d::new(-10.0, 0.0) ,true);

    let mut scene2 = Scene::new(character2);

    scene2.add_block(Vector2d::new(10f32,10f32),10f32,10f32,true);

    let a=check_collision(&mut scene2).0;
    println!("{}", a);*/


    ui_main(scene);

}
