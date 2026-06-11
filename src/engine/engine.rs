use std::io;
use eframe::egui::Color32;
use crate::engine::game::game_main;
use crate::structure::Scene;
use crate::systems::Vector2d;
use crate::ui::ui_main;



pub fn add_block_parser(scene:&mut Scene,x:&String,y:&String,width:&String,height:&String,color:Color32,solid:bool) {
    
    let parsed=(x.parse::<f32>().unwrap(),y.parse::<f32>().unwrap(),width.parse::<f32>().unwrap(),height.parse::<f32>().unwrap());
    Scene::add_block( scene,Vector2d::new(parsed.0,parsed.1),parsed.2,parsed.3,solid,color);
}

pub fn delete_block_parser(scene:&mut Scene, id: i32){
    Scene::delete_block( scene,id);
}

pub fn add_item_parser(scene:&mut Scene,x:&String,y:&String,width:&String,height:&String,color:Color32,solid:bool,pickable:bool){
    let parsed=(x.parse::<f32>().unwrap(),y.parse::<f32>().unwrap(),width.parse::<f32>().unwrap(),height.parse::<f32>().unwrap());
    Scene::add_item( scene,Vector2d::new(parsed.0,parsed.1),parsed.2,parsed.3,solid,pickable,color);
}
pub fn delete_item_parser(scene:&mut Scene, id: i32){Scene::delete_item(scene,id)}


