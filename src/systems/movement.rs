use crate::structure::Scene;
use crate::engine::game::GameActions;

use crate::systems::collision::check_collision;
use crate::systems::Vector2d;

pub fn move_character(scene: &mut Scene, direction:GameActions){
    //nie hardkodowac!!!!!!!!!!!!

    match direction {
        GameActions::MoveLeft => {scene.character.velocity=Vector2d::new(-10.0,0.0); },
        GameActions::MoveRight => {scene.character.velocity=Vector2d::new(10.0,0.0); },
        _ => {},
    }
    println!("probuje ruszyc postac");
    let (collision,time,_,_)=check_collision(scene);
    if !collision{

        scene.character.position=scene.character.position+scene.character.velocity;
        println!("ruszylem postac");
    }
    else{
        scene.character.position=scene.character.position+scene.character.position.lerp(&scene.character.velocity,time);
            println!("byla kolizja ale ruszylem postac");
    }
}

