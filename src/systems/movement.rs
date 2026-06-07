use std::collections::HashSet;
use crate::structure::Scene;

use crate::systems::collision::check_collision;
use crate::systems::{check_pickable_item_collision, Vector2d};


//velocity = velocity - normal * dot(velocity, normal)
pub fn move_character(scene: &mut Scene) ->(bool,HashSet<i32>){
        //let temp = scene.character.velocity;
        scene.character.velocity=scene.character.velocity/scene.frames as f32;
        println!("prędkość:{:?}",scene.character.velocity);

    let original_vel = scene.character.velocity;
    scene.character.velocity =Vector2d::new(0.0, 0.1f32);

        let (_,_,norm,_,_)=check_collision(scene);

    scene.character.velocity= original_vel;


        if norm != Vector2d::new(0f32,1f32){
            println!("DODAJE GRAWITACJE");
            scene.character.velocity= scene.character.velocity+Vector2d::new(0.0, scene.gravity/scene.frames as f32);
        }
        else{
            
            if scene.character.velocity.y>0f32{
                println!("USUWAM GRAWITACJE");
                scene.character.velocity.y=0f32;
            }

        }
        let (collision,time,norm,potential_item_id,col_item)=check_collision(scene);

        if !collision{
            if scene.character.movement_counter!=scene.frames{
                scene.character.position.x=scene.character.position.x+(scene.character.velocity.x);
                scene.character.movement_counter+=1;
            }
            scene.character.position.y=scene.character.position.y+(scene.character.velocity.y);
        }
        else {
            if norm.x ==0f32{
                scene.character.position.x=scene.character.position.x+(scene.character.velocity.x);
            }
            else{
                scene.character.position.x=scene.character.position.x+(scene.character.velocity.x)*time;
            }
            if norm.y == 0f32 {
                scene.character.position.y = scene.character.position.y + (scene.character.velocity.y);
            }
            else {
                scene.character.position.y = scene.character.position.y + (scene.character.velocity.y) * time;
            }
        }

        println!("sprawdzilem kolizje");
        println!("czas zderzenia: {}",&time);

        /*let final_position = if !collision{
            scene.character.position+scene.character.velocity
        }
        else{
            scene.character.position.lerp(&(scene.character.velocity+scene.character.position),time)

        };
        scene.character.final_movement_position=Some(final_position) ;
        */

    let (hit_items, mut items) =check_pickable_item_collision(scene);
        scene.character.velocity=scene.character.velocity*scene.frames as f32;


        if hit_items{
            for item in &items{
                scene.pickup_item(item);
                println!("pdnioslem itemek!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!");
            }
        }
    if col_item{
        items.insert(potential_item_id);
    }
    
        (hit_items,items)

}

