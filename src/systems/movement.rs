use crate::structure::Scene;
use crate::engine::game::GameActions;

use crate::systems::collision::check_collision;

pub fn move_character(scene: &mut Scene, direction:GameActions){
    
    let mut x_temp= scene.character.x;
    match direction {
        GameActions::MoveLeft => {x_temp= x_temp- scene.character.speed}, //kolizja po drodze?
        GameActions::MoveRight => {x_temp= x_temp+ scene.character.speed},
        _ => {},
    }
    println!("probuje ruszyc postac");
    if !check_collision(scene, x_temp, scene.character.y){
        scene.character.x=x_temp;
        println!("ruszylem postac");
    }
}