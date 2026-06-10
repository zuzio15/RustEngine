use std::collections::HashSet;
use crate::structure::{Scene};
use crate::systems::Vector2d;

//return true if colliding
pub fn check_collision(scene: &mut Scene) ->(bool,f32,Vector2d,i32,bool){
    let (collision,time,norm,id)=check_block_collision(scene);
    println!("bloki sprawdzone");
    let (collision2,time2,norm2,id2)=  check_item_collision(scene);
    println!("itemki sprawdzone");
    if time2<time{
        (collision2,time2,norm2,id2,true)
    }
    else {
        (collision,time,norm,id,false)
    }

}


//zrobic fn calculate broad phase (takie same do obydwu)
//wgl refactorowac to cale
 fn check_block_collision(scene: &mut Scene) ->(bool,f32,Vector2d,i32){
    let mut broad_phase = HashSet::<i32>::new();
    let character = &scene.character;
    let min_x=(character.position.x/scene.cell_size as f32).min(((character.position+scene.character.velocity).x)/scene.cell_size as f32).floor() as i32;
    let max_x=(((character.position.x+character.width)/scene.cell_size as f32).max(((character.position+character.velocity).x+character.width)/scene.cell_size as f32).floor()) as i32;
    let min_y=(character.position.y/scene.cell_size as f32).min(((character.position+character.velocity).y)/scene.cell_size as f32).floor() as i32;
    let max_y=(((character.position.y+character.height)/scene.cell_size as f32).max(((character.position+character.velocity).y+character.height)/scene.cell_size as f32).floor()) as i32;

    for x in min_x..=max_x {
        for y in min_y..=max_y {
            if scene.spatial_block_grid.contains_key(&(x, y)){
                broad_phase.extend(scene.spatial_block_grid.get(&(x, y)).unwrap());
            }
        }
    }

    let character_center= Vector2d::new(scene.character.position.x+scene.character.width/2.0,scene.character.position.y+scene.character.height/2.0);

    let mut t_enter_min=1f32;
    let mut hit_block_id=-1;
    let mut final_t_x = 0f32;
    let mut final_t_y = 0f32;
    for block_id in broad_phase.iter() {
        let block= scene.blocks.get(block_id).unwrap();
        let block_center=  Vector2d::new(block.position.x+block.width/2.0,block.position.y+block.height/2.0);
        //println!("block_center: {:?}", block_center);

        let overlap_x = (block_center.x - character_center.x).abs() < block.width/2.0 + scene.character.width/2.0;
        let overlap_y = (block_center.y - character_center.y).abs() < block.height/2.0 + scene.character.height/2.0;

        let (t_x_min, t_x_max) = if scene.character.velocity.x != 0f32 {
            let t1 = ((block_center.x - block.width / 2.0 - scene.character.width / 2.0) - character_center.x) / scene.character.velocity.x;
            let t2 = ((block_center.x + block.width / 2.0 + scene.character.width / 2.0) - character_center.x) / scene.character.velocity.x;
            (t1.min(t2), t1.max(t2))
        } else {
            if overlap_x { (f32::NEG_INFINITY, f32::INFINITY) } else { (f32::INFINITY, f32::NEG_INFINITY) }
        };

        let (t_y_min, t_y_max) = if scene.character.velocity.y != 0f32 {
            let t1 = ((block_center.y - block.height / 2.0 - scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y;
            let t2 = ((block_center.y + block.height / 2.0 + scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y;
            (t1.min(t2), t1.max(t2))
        } else {
            if overlap_y { (f32::NEG_INFINITY, f32::INFINITY) } else { (f32::INFINITY, f32::NEG_INFINITY) }
        };

        let t_enter = t_x_min.max(t_y_min);
        let t_exit = t_x_max.min(t_y_max);

        // Sprawdzanie warunku kolizji
        if t_enter < t_exit && t_enter >= 0f32 && t_enter <= 1f32 && t_exit >= 0f32 {
            if t_enter < t_enter_min {
                t_enter_min = t_enter;
                hit_block_id = *block_id;
                final_t_x = t_x_min;
                final_t_y = t_y_min;
            }
        }

    }
    if t_enter_min<1f32{
        let mut norm = Vector2d::new(0f32, 0f32);
        let epsilon = 0.00001f32;

        if (t_enter_min - final_t_x).abs() < epsilon {
            norm.x = scene.character.velocity.x.signum();
        }
        if (t_enter_min - final_t_y).abs() < epsilon {
            norm.y = scene.character.velocity.y.signum();
        }

        return(true, t_enter_min, norm, hit_block_id); // czy tu dac - przy norm?
    }


    (false,1f32,Vector2d{x:0f32,y:0f32},-1) //czy tak to zostawic?

}

fn check_item_collision(scene: &mut Scene) ->(bool,f32,Vector2d,i32){
    let mut broad_phase = HashSet::<i32>::new();
    let character = &scene.character;
    let min_x=(character.position.x/scene.cell_size as f32).min(((character.position+scene.character.velocity).x)/scene.cell_size as f32).floor() as i32;
    let max_x=(((character.position.x+character.width)/scene.cell_size as f32).max(((character.position+character.velocity).x+character.width)/scene.cell_size as f32).floor()) as i32;
    let min_y=(character.position.y/scene.cell_size as f32).min(((character.position+character.velocity).y)/scene.cell_size as f32).floor() as i32;
    let max_y=(((character.position.y+character.height)/scene.cell_size as f32).max(((character.position+character.velocity).y+character.height)/scene.cell_size as f32).floor()) as i32;

    for x in min_x..=max_x {
        for y in min_y..=max_y {
            if scene.spatial_item_grid.contains_key(&(x, y)){
                broad_phase.extend(scene.spatial_item_grid.get(&(x, y)).unwrap());
                println!("broad phase: {:?}",broad_phase);
            }
        }
    }

    let character_center= Vector2d::new(scene.character.position.x+scene.character.width/2.0,scene.character.position.y+scene.character.height/2.0);

    let mut t_enter_min=1f32;
    let mut hit_item_id =-1;
    let mut final_t_x = 0f32;
    let mut final_t_y = 0f32;
    for item_id in broad_phase.iter() {
        println!("id: {}",item_id);
        let item = scene.items.get(item_id).unwrap();
        let item_center =  Vector2d::new(item.position.x+ item.width/2.0, item.position.y+ item.height/2.0);
        //println!("block_center: {:?}", block_center);

        let overlap_x = (item_center.x - character_center.x).abs() < item.width/2.0 + scene.character.width/2.0;
        let overlap_y = (item_center.y - character_center.y).abs() < item.height/2.0 + scene.character.height/2.0;

        let (t_x_min, t_x_max) = if scene.character.velocity.x != 0f32 {
            let t1 = ((item_center.x - item.width / 2.0 - scene.character.width / 2.0) - character_center.x) / scene.character.velocity.x;
            let t2 = ((item_center.x + item.width / 2.0 + scene.character.width / 2.0) - character_center.x) / scene.character.velocity.x;
            (t1.min(t2), t1.max(t2))
        } else {
            if overlap_x { (f32::NEG_INFINITY, f32::INFINITY) } else { (f32::INFINITY, f32::NEG_INFINITY) }
        };

        let (t_y_min, t_y_max) = if scene.character.velocity.y != 0f32 {
            let t1 = ((item_center.y - item.height / 2.0 - scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y;
            let t2 = ((item_center.y + item.height / 2.0 + scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y;
            (t1.min(t2), t1.max(t2))
        } else {
            if overlap_y { (f32::NEG_INFINITY, f32::INFINITY) } else { (f32::INFINITY, f32::NEG_INFINITY) }
        };

        let t_enter = t_x_min.max(t_y_min);
        let t_exit = t_x_max.min(t_y_max);

        // Sprawdzanie warunku kolizji
        if t_enter < t_exit && t_enter >= 0f32 && t_enter <= 1f32 && t_exit >= 0f32 {
            if t_enter < t_enter_min {
                t_enter_min = t_enter;
                hit_item_id = *item_id;
                final_t_x = t_x_min;
                final_t_y = t_y_min;
            }
        }

    }
    if t_enter_min<1f32{
        let mut norm = Vector2d::new(0f32, 0f32);
        let epsilon = 0.00001f32;

        if (t_enter_min - final_t_x).abs() < epsilon {
            norm.x = scene.character.velocity.x.signum();
        }
        if (t_enter_min - final_t_y).abs() < epsilon {
            norm.y = scene.character.velocity.y.signum();
        }

        return(true, t_enter_min, norm, hit_item_id); // czy tu dac - przy norm?
    }


    (false,1f32,Vector2d{x:0f32,y:0f32},-1) //czy tak to zostawic?

}


pub fn check_pickable_item_collision(scene: &mut Scene) -> (bool, HashSet<i32>) {
    let mut broad_phase = HashSet::<i32>::new();
    let mut items = HashSet::<i32>::new();

    let character = &scene.character;

    let min_x = (character.position.x / scene.cell_size as f32)
        .min(
            (character.position + character.velocity).x
                / scene.cell_size as f32,
        )
        .floor() as i32;

    let max_x = (
        ((character.position.x + character.width)
            / scene.cell_size as f32)
            .max(
                ((character.position + character.velocity).x
                    + character.width)
                    / scene.cell_size as f32,
            )
            .floor()
    ) as i32;

    let min_y = (character.position.y / scene.cell_size as f32)
        .min(
            (character.position + character.velocity).y
                / scene.cell_size as f32,
        )
        .floor() as i32;

    let max_y = (
        ((character.position.y + character.height)
            / scene.cell_size as f32)
            .max(
                ((character.position + character.velocity).y
                    + character.height)
                    / scene.cell_size as f32,
            )
            .floor()
    ) as i32;

    for x in min_x..=max_x {
        for y in min_y..=max_y {
            if scene.spatial_pickable_item_grid.contains_key(&(x, y)) {
                broad_phase.extend(
                    scene
                        .spatial_pickable_item_grid
                        .get(&(x, y))
                        .unwrap(),
                );
            }
        }
    }

    let character_center = Vector2d::new(
        character.position.x + character.width / 2.0,
        character.position.y + character.height / 2.0,
    );

    for item_id in broad_phase.iter() {
        let item = scene.items.get(item_id).unwrap();

        let item_center = Vector2d::new(
            item.position.x + item.width / 2.0,
            item.position.y + item.height / 2.0,
        );

        let overlap_x =
            (item_center.x - character_center.x).abs()
                < item.width / 2.0 + character.width / 2.0;

        let overlap_y =
            (item_center.y - character_center.y).abs()
                < item.height / 2.0 + character.height / 2.0;

        let (t_x_min, t_x_max) = if character.velocity.x != 0.0 {
            let t1 =
                ((item_center.x - item.width / 2.0 - character.width / 2.0)
                    - character_center.x)
                    / character.velocity.x;

            let t2 =
                ((item_center.x + item.width / 2.0 + character.width / 2.0)
                    - character_center.x)
                    / character.velocity.x;

            (t1.min(t2), t1.max(t2))
        } else {
            if overlap_x {
                (f32::NEG_INFINITY, f32::INFINITY)
            } else {
                (f32::INFINITY, f32::NEG_INFINITY)
            }
        };

        let (t_y_min, t_y_max) = if character.velocity.y != 0.0 {
            let t1 =
                ((item_center.y - item.height / 2.0 - character.height / 2.0)
                    - character_center.y)
                    / character.velocity.y;

            let t2 =
                ((item_center.y + item.height / 2.0 + character.height / 2.0)
                    - character_center.y)
                    / character.velocity.y;

            (t1.min(t2), t1.max(t2))
        } else {
            if overlap_y {
                (f32::NEG_INFINITY, f32::INFINITY)
            } else {
                (f32::INFINITY, f32::NEG_INFINITY)
            }
        };

        let t_enter = t_x_min.max(t_y_min);
        let t_exit = t_x_max.min(t_y_max);

        if t_enter < t_exit
            && t_enter >= 0.0
            && t_enter <= 1.0
            && t_exit >= 0.0
        {
            items.insert(*item_id);
        }
    }

    (!items.is_empty(), items)
}

/*pub fn check_pickable_item_collision(scene: &mut Scene,final_position: Vector2d) ->(bool,HashSet<i32>) {
    let mut broad_phase = HashSet::<i32>::new();
    let mut items = HashSet::<i32>::new();
    let character = &scene.character;
    let min_x = (character.position.x / scene.cell_size as f32).min(((character.position + final_position).x) / scene.cell_size as f32).floor() as i32;
    let max_x = (((character.position.x + character.width) / scene.cell_size as f32).max(((character.position + final_position).x + character.width) / scene.cell_size as f32).floor()) as i32;
    let min_y = (character.position.y / scene.cell_size as f32).min(((character.position + final_position).y) / scene.cell_size as f32).floor() as i32;
    let max_y = (((character.position.y + character.height) / scene.cell_size as f32).max(((character.position + final_position).y + character.height) / scene.cell_size as f32).floor()) as i32;

    for x in min_x..=max_x {
        for y in min_y..=max_y {
            if scene.spatial_pickable_item_grid.contains_key(&(x, y)) {
                broad_phase.extend(scene.spatial_pickable_item_grid.get(&(x, y)).unwrap());
            }
        }
    }
    let character_center = Vector2d::new(scene.character.position.x + scene.character.width / 2.0, scene.character.position.y + scene.character.height / 2.0);
    for item_id in broad_phase.iter() {
        let item = scene.items.get(item_id).unwrap();
        let item_center = Vector2d::new(item.position.x + item.width / 2.0, item.position.y + item.height / 2.0);
        println!("item_center: {:?}", item_center);

        let overlap_x = (item_center.x - character_center.x).abs() <= item.width / 2.0 + scene.character.width / 2.0;
        let overlap_y = (item_center.y - character_center.y).abs() <= item.height / 2.0 + scene.character.height / 2.0;
        //czy tu velocity?? V
        let t_x_1 = if scene.character.velocity.x != 0f32 { ((item_center.x - item.width / 2.0 - scene.character.width / 2.0) - character_center.x) / scene.character.velocity.x } else { if overlap_x { f32::NEG_INFINITY } else { f32::INFINITY } };
        let t_x_2 = if scene.character.velocity.x != 0f32 { ((item_center.x + item.width / 2.0 + scene.character.width / 2.0) - character_center.x) / scene.character.velocity.x } else { if overlap_x { f32::INFINITY } else { f32::NEG_INFINITY } };
        let t_y_1 = if scene.character.velocity.y != 0f32 { ((item_center.y - item.height / 2.0 - scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y } else { if overlap_y { f32::NEG_INFINITY } else { f32::INFINITY } };
        let t_y_2 = if scene.character.velocity.y != 0f32 { ((item_center.y + item.height / 2.0 + scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y } else { if overlap_y { f32::INFINITY } else { f32::NEG_INFINITY } };
        println!("t_x_1:{}", t_x_1);
        println!("t_x_2:{}", t_x_2);
        println!("t_y_1:{}", t_y_1);
        println!("t_y_2:{}", t_y_2);
        let t_enter = (t_x_1.min(t_x_2)).max(t_y_1.min(t_y_2));
        let t_exit = (t_x_1.max(t_x_2)).min(t_y_1.max(t_y_2));
        println!("t_enter: {}, t_exit: {}", t_enter, t_exit);

        if t_enter < t_exit && 0f32 <= t_enter && t_enter <= 1f32 && t_exit >= 0f32 {
            items.insert(*item_id);
        }
        if items.len() > 0 {
            return (true, items);
        }


    }
    (false, items) 
}



 */




