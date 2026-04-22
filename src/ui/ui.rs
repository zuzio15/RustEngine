use crate::structure::Scene;


pub fn genenrate_world(scene: &Scene){
    let mut display = [["[ ]";10]; 10];

    for (block_id,block) in scene.blocks.iter(){
        display[block.y as usize][block.x as usize]="[B]"
    }
    for (item_id,item) in scene.items.iter(){
        display[item.y as usize][item.x as usize]="[I]"
    }
    for i in scene.character.x..scene.character.x+ scene.character.width{
        for j in scene.character.y..scene.character.y+ scene.character.height{
            display[j as usize][i as usize]="[C]";
        }
    }


    for row in &display {
        println!("{:?}", row);
    }



}