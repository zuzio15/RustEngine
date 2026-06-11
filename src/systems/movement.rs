use std::collections::HashSet;
use crate::structure::Scene;

use crate::systems::collision::check_collision;
use crate::systems::{check_pickable_item_collision, Vector2d};


//velocity = velocity - normal * dot(velocity, normal)
pub fn move_character(scene: &mut Scene) ->(bool,HashSet<i32>){
    scene.character.velocity=scene.character.velocity/scene.frames as f32;

    let original_vel = scene.character.velocity;
    scene.character.velocity =Vector2d::new(0.0, 0.1f32);

    let (_,_,norm,_,_)=check_collision(scene);

    scene.character.velocity= original_vel;

    if norm != Vector2d::new(0f32,1f32){
        scene.character.velocity= scene.character.velocity+Vector2d::new(0.0, scene.gravity/scene.frames as f32);
    }
    else{
        if scene.character.velocity.y>0f32{
            scene.character.velocity.y=0f32;
            scene.character.is_jumping=false;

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

        let move_time = time.max(0.0);

        scene.character.position.x = scene.character.position.x + (scene.character.velocity.x * move_time);
        scene.character.position.y = scene.character.position.y + (scene.character.velocity.y * move_time);

        let remaining_time = 1.0 - time.max(0.0);

        let mut slide_vel = Vector2d::new(0f32, 0f32);
        if norm.x == 0f32 {
            slide_vel.x = scene.character.velocity.x * remaining_time;
        }
        if norm.y == 0f32 {
            slide_vel.y = scene.character.velocity.y * remaining_time;
        }

        if slide_vel.x != 0f32 || slide_vel.y != 0f32 {
            let temp_vel = scene.character.velocity;
            scene.character.velocity = slide_vel;

            let (slide_col, slide_time, _, _, _) = check_collision(scene);

            scene.character.velocity = temp_vel;

            if slide_col {
                let slide_move_time = slide_time.max(0.0);
                scene.character.position.x = scene.character.position.x + (slide_vel.x * slide_move_time);
                scene.character.position.y = scene.character.position.y + (slide_vel.y * slide_move_time);
            } else {
                scene.character.position.x = scene.character.position.x + slide_vel.x;
                scene.character.position.y = scene.character.position.y + slide_vel.y;
            }
        }
    }


    let (hit_items, mut items) =check_pickable_item_collision(scene);
    scene.character.velocity=scene.character.velocity*scene.frames as f32;

    if hit_items{
        for item in &items{
            scene.pickup_item(item);
        }
    }
    if col_item{
        items.insert(potential_item_id);
    }

    (hit_items,items)
}

