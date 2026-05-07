use crate::structure::Scene;

use crate::systems::collision::check_collision;
use crate::systems::{check_pickable_item_collision, Vector2d};

pub fn move_character(scene: &mut Scene,direction: Vector2d){
    //nie hardkodowac!!!!!!!!!!!!
    scene.character.velocity=scene.character.velocity+direction*scene.character.speed;
    scene.character.velocity=scene.character.velocity/2.0;

    let (collision,time,_,_)=check_collision(scene);
    let final_position = if !collision{
        scene.character.position+scene.character.velocity

    }
    else{
        println!("czas zderzenia: {}",&time);
        println!("byla kolizja ale ruszylem postac");
        scene.character.position.lerp(&(scene.character.velocity+scene.character.position),time)

    };

    let (hit_items,items) =check_pickable_item_collision(scene,final_position);
    if hit_items{
        for item in items{
            scene.pickup_item(item);
            println!("pdnioslem itemek");
        }
    }


    //let first_positon=scene.character.position;
    scene.character.position=final_position;

}

