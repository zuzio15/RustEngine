use std::io;
use crate::engine::game::GameActions::{EndGame, MoveLeft, MoveRight};
use crate::structure::Scene;
use crate::ui::genenrate_world;
use crate::systems::move_character;

pub fn game_loop(scene: &mut Scene){
    loop{
       //genenrate_world(&scene);
       let input =ask_for_game_input();
        match input {
            GameActions::MoveLeft=>move_character(scene, MoveLeft),
            GameActions::MoveRight=>move_character(scene, MoveRight),
            GameActions::EndGame=>break,
        }

    }
}
pub enum GameActions {
    MoveLeft,
    MoveRight,
    //Jump,
    EndGame,
}
fn ask_for_game_input()->GameActions{
    println!("Valid inputs: A/D to move or P to end game ");

    let stdin = io::stdin();
    let input = &mut String::new();

    input.clear();
    stdin.read_line(input);

    match input.trim() {
        "A" => return MoveLeft,
        "D" => return MoveRight,
        "P" => return EndGame,
        _ => ask_for_game_input(),
    }

}



