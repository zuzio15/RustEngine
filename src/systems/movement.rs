use crate::structure::Scene;

use crate::systems::collision::check_collision;
use crate::systems::Vector2d;

pub fn move_character(scene: &mut Scene,direction: Vector2d){
    //nie hardkodowac!!!!!!!!!!!!
    scene.character.velocity=direction*scene.character.speed;

    println!("probuje ruszyc postac");
    let (collision,time,_,_)=check_collision(scene);
    let final_position = if !collision{
        println!("ruszylem postac");
        scene.character.position+scene.character.velocity

    }
    else{
        println!("czas zderzenia: {}",&time);
        println!("byla kolizja ale ruszylem postac");
        scene.character.position.lerp(&(scene.character.velocity+scene.character.position),time)

    };
    let first_positon=scene.character.position;
    for i in  0..scene.frames {
        scene.character.position= first_positon.lerp(&final_position,i as f32/scene.frames as f32);
    }
}

