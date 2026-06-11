
mod structure;
mod engine;
mod ui;
mod systems;

use std::collections::HashSet;
use eframe::egui::{Color32, Key};
use crate::structure::Scene;
use crate::structure::Character;
use crate::systems::{check_collision, EditData, Interaction, InteractionTrigger, InteractionType, Variable, Vector2d};
use crate::systems::InteractionType::{Delete, Edit, IncrementVariable};
use crate::ui::ui_main;

fn main() {

    //scena pokazowa
    let mut character = Character::new(1,Vector2d::new(45f32,45f32),30f32,80f32,Vector2d::new(0f32,0f32),100f32, HashSet::new(),true,Color32::from_rgb(9,158,66));

    let mut scene = Scene::new(character);

    scene.add_block(Vector2d::new(0f32,900f32),1000f32,40f32,true,Color32::from_rgb(168,112,15));
    scene.add_block(Vector2d::new(0f32,0f32),1000f32,40f32,true,Color32::from_rgb(168,112,15));
    scene.add_block(Vector2d::new(0f32,0f32),40f32,1000f32,true,Color32::from_rgb(168,112,15));
    scene.add_block(Vector2d::new(900f32,0f32),40f32,1000f32,true,Color32::from_rgb(168,112,15));


    scene.add_block(Vector2d::new(000f32,200f32),200f32,10f32,true,Color32::from_rgb(168,112,15));
    scene.add_block(Vector2d::new(0f32,500f32),1000f32,20f32,true,Color32::from_rgb(168,112,15));
    scene.add_block(Vector2d::new(600f32,200f32),300f32,20f32,true,Color32::from_rgb(168,112,15));






    scene.add_item(Vector2d::new(200f32,200f32),30f32,30f32,true,false,Color32::from_rgb(230,218,94));
    scene.add_item(Vector2d::new(300f32,300f32),30f32,30f32,true,false,Color32::from_rgb(230,218,94));




    scene.variables.insert("licznik".to_string(),Variable::new(5,Some(2000),Some(0)));

    scene.character.interactions.push(Interaction::new(Vec::from([Vec::from([Delete(1)])]),Vec::from([InteractionTrigger::ItemPickUp(0)])));

    scene.character.interactions.push(Interaction::new(Vec::from([Vec::from([Edit(1,EditData{position:None,width:Some(50f32),height: Some(50f32),is_solid:None,is_pickable:None})]),
        Vec::from([Edit(1,EditData{position:None,width:Some(20f32),height: Some(20f32),is_solid:None,is_pickable:None})])])
                                                       ,Vec::from([InteractionTrigger::Keyboard(Key::E)])));

    scene.character.interactions.push(Interaction::new(Vec::from([Vec::from([IncrementVariable("licznik".to_string(),2)])]),Vec::from([InteractionTrigger::Keyboard(Key::Q)])));





    ui_main(scene);

}
