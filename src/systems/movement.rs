use crate::structure::Scene;

use crate::systems::collision::check_collision;
use crate::systems::Vector2d;

pub fn move_character(scene: &mut Scene,direction: Vector2d){
    //nie hardkodowac!!!!!!!!!!!!
    scene.character.velocity=direction*scene.character.speed;

    println!("probuje ruszyc postac");
    let (collision,time,_,_)=check_collision(scene);
    if !collision{

        scene.character.position=scene.character.position+scene.character.velocity;
        println!("ruszylem postac");
    }
    else{
        println!("czas zderzenia: {}",&time);
        scene.character.position=scene.character.position.lerp(&(scene.character.velocity+scene.character.position),time);
            println!("byla kolizja ale ruszylem postac");
    }
}

