use crate::structure::Scene;


pub fn genenrate_world(scene: &Scene){
    let mut display = [["[ ]";10]; 10];

    for (block_id,block) in scene.blocks.iter(){
        display[block.position.y as usize][block.position.x as usize]="[B]"
    }
    for (item_id,item) in scene.items.iter(){
        display[item.position.y as usize][item.position.x as usize]="[I]"
    }
    for i in scene.character.position.x as i32..scene.character.position.x as i32 + scene.character.width as i32{
        for j in scene.character.position.y as i32..scene.character.position.y as i32+ scene.character.height as i32{
            display[j as usize][i as usize]="[C]";
        }
    }


    for row in &display {
        println!("{:?}", row);
    }



}