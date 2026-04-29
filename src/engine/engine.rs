use std::io;
use crate::engine::game::game_loop;
use crate::structure::Scene;
use crate::systems::Vector2d;
use crate::ui::ui_main;



pub fn add_block_parser(scene:&mut Scene,x:&String,y:&String,width:&String,height:&String){
    
    let parsed=(x.parse::<f32>().unwrap(),y.parse::<f32>().unwrap(),width.parse::<f32>().unwrap(),height.parse::<f32>().unwrap());
    Scene::add_block( scene,Vector2d::new(parsed.0,parsed.1),parsed.2,parsed.3,true);
}

pub fn delete_block_parser(scene:&mut Scene, id: i32){
    Scene::delete_block( scene,id);
}



enum EngineActions{
    AddBlock,
    DeleteBlock,
    //EditBlock,
    AddItem,
    DeleteItem,
    //EditItem,
    //EditCharacter,
    StartGameLoop,
    StopEngine,
}

fn ask_for_input()-> EngineActions {
    println!("Enter your choice(1-2/4-5): ");

    let stdin = io::stdin();
    let input = &mut String::new();

    input.clear();
    stdin.read_line(input);

    match input.trim() {
        "1" => return EngineActions::AddBlock,
        "2" => return EngineActions::DeleteBlock,

        "4" => return EngineActions::AddItem,
        "5" => return EngineActions::DeleteItem,
        
        "8"=> return EngineActions::StartGameLoop,
        _ => return EngineActions::StopEngine,
    }

}

fn ask_add_block()->(i32,i32,i32,i32,bool) {
    println!("Enter 2 numbers (0-19) for block positions: ");

    let stdin = io::stdin();
    let input = &mut String::new();
    input.clear();
    stdin.read_line(input);
    let parts: Vec<i32> = input
        .split_whitespace()
        .map(|s| s.parse().expect("Invalid number"))
        .collect();
    return (parts[0],parts[1],1,1,true);
}

fn ask_delete_block()->i32 {
    println!("Give block ID: ");
    let stdin = io::stdin();
    let input = &mut String::new();
    input.clear();
    stdin.read_line(input);
    return input.trim().parse().expect("Invalid number");

}

fn ask_add_item()->(i32,i32,i32,i32,bool,bool) {
    println!("Enter 2 numbers (0-19) for item positions: ");

    let stdin = io::stdin();
    let input = &mut String::new();
    input.clear();
    stdin.read_line(input);
    let parts: Vec<i32> = input
        .split_whitespace()
        .map(|s| s.parse().expect("Invalid number"))
        .collect();
    return (parts[0],parts[1],1,1,true,true);
}

fn ask_delete_item()->i32 {
    println!("Give item ID: ");
    let stdin = io::stdin();
    let input = &mut String::new();
    input.clear();
    stdin.read_line(input);
    return input.trim().parse().expect("Invalid number");

}
