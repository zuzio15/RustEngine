use crate::structure::{Character, Scene};

//return true if colliding
pub fn check_collision(scene: &mut Scene, x: i32, y: i32) ->bool{
    return check_block_collision(scene, x, y) || check_item_collision(scene, x, y);

}

fn check_block_collision(scene: &mut Scene, x: i32, y: i32) ->bool{
    let mut flag = false;
    for (_,block) in scene.blocks.iter() {
        if block.is_solid{
            if !(block.x+block.width<=x||x+ scene.character.width<=block.x){
                if flag==false {flag = true} else {return true }
            }
            if !(block.y+block.height<=y||y+ scene.character.height<=block.y){
                if flag== true {return true};

            }
        }

    }
    return false;
}

fn check_item_collision(scene: &mut Scene, x: i32, y: i32) ->bool{
    let mut flag = false;
    for (_,item) in scene.items.iter() {
        if item.is_solid{
            if !(item.x+item.width<=x||x+ scene.character.width<=item.x){
                if flag==false {flag = true} else {return true }
            }
            if !(item.y+item.height<=y||y+ scene.character.height<=item.y){
                if flag== true {return true};
            }
        }

    }
    return false;
}