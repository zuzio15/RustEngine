use std::io;
use std::io::empty;
use eframe::egui::Color32;
use crate::structure::Scene;
use crate::systems::{Interaction, Variable, Vector2d};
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

pub fn add_variable_parser(scene:&mut Scene,name:&String,value:&String,max:&String,min:&String){
    let max_parsed = if max.len()==0{
        None
    } else {
        Some(max.parse::<i32>().unwrap())
    };
    let min_parsed = if min.len()==0{
        None
    } else {
        Some(min.parse::<i32>().unwrap())
    };
    scene.add_variable(name.clone(),Variable::new(value.parse::<i32>().unwrap(),max_parsed,min_parsed));
}

pub fn delete_variable_parser(scene:&mut Scene,name:String){
    scene.delete_variable(name);
}

pub fn add_interaction_parser(scene:&mut Scene,interaction: Interaction){
    scene.character.add_interaction(interaction);
}


pub fn delete_interaction_parser(scene:&mut Scene, idx:usize){
    scene.character.delete_interaction(idx)
}


