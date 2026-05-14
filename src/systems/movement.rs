use crate::structure::Scene;

use crate::systems::collision::check_collision;
use crate::systems::{check_pickable_item_collision, Vector2d};


//velocity = velocity - normal * dot(velocity, normal)
pub fn move_character(scene: &mut Scene){
    if scene.character.is_moving{
        scene.character.position=scene.character.position+scene.character.velocity  //jak sie rusza to juz kolizja sprawdzona wiec idze do przodu
    }
    else{ //jak sie nie rusza to najpierw sprawdz kolizje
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

    }

    

    //let first_positon=scene.character.position;

    //jak skonczy ruch to koniec predkosci
    if scene.character.final_movement_position != None{
        if scene.character.position==scene.character.final_movement_position.unwrap(){
            scene.character.velocity=Vector2d::new(0f32,0f32);
            scene.character.final_movement_position = None;
        } 
    }
    
    //scene.character.position=final_position;

}

