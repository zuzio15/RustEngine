use std::io;
use eframe::egui::Color32;
use crate::engine::game::game_main;
use crate::structure::Scene;
use crate::systems::Vector2d;
use crate::ui::ui_main;



pub fn add_block_parser(scene:&mut Scene,x:&String,y:&String,width:&String,height:&String){
    
    let parsed=(x.parse::<f32>().unwrap(),y.parse::<f32>().unwrap(),width.parse::<f32>().unwrap(),height.parse::<f32>().unwrap());
    Scene::add_block( scene,Vector2d::new(parsed.0,parsed.1),parsed.2,parsed.3,true,Color32::from_rgb(10,228,216));  //od hardkodowac to !!!!!!!!!!!!!!!!!!!!!
}

pub fn delete_block_parser(scene:&mut Scene, id: i32){
    Scene::delete_block( scene,id);
}

pub fn add_item_parser(scene:&mut Scene,x:&String,y:&String,width:&String,height:&String){
    let parsed=(x.parse::<f32>().unwrap(),y.parse::<f32>().unwrap(),width.parse::<f32>().unwrap(),height.parse::<f32>().unwrap());
    Scene::add_item( scene,Vector2d::new(parsed.0,parsed.1),parsed.2,parsed.3,false,true,Color32::from_rgb(230,218,94));  //od hardkodowac to !!!!!!!!!!!!!!!!!!!!!
}
pub fn delete_item_parser(scene:&mut Scene, id: i32){Scene::delete_item(scene,id)}


