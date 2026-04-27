use std::io;
use crate::engine::game::game_loop;
use crate::structure::Scene;
use crate::systems::Vector2d;
use crate::ui::genenrate_world;

pub fn engine_loop(mut scene: Scene){
    scene.add_block(Vector2d::new(50f32,5f32),10f32,10f32,true);
    println!("bloki:{}", scene.blocks.len());
    loop{
        //genenrate_world(&scene);
        let input =ask_for_input();
        match  input {
            EngineActions::AddBlock=> {
                let data = ask_add_block();
                //scene.add_block(data.0, data.1, data.2, data.3, data.4);
            },
            EngineActions::DeleteBlock=>{ scene.delete_block(ask_delete_block())},
            //EditBlock=>,
            EngineActions::AddItem=>{
                let data = ask_add_item();
                //scene.add_item(data.0, data.1, data.2, data.3, data.4, data.5);
            },
            EngineActions::DeleteItem=>{ scene.delete_item(ask_delete_item())},
            //EditItem=>,
            //EditCharacter=>,
            EngineActions::StartGameLoop=>game_loop(&mut scene),
            EngineActions::StopEngine=>break,
        }
        println!("");


    }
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
