use crate::structure::World;


pub fn genenrate_world(world: &World){
    let mut display = [["[ ]";10]; 10];

    for (block_id,block) in world.blocks.iter(){
        display[block.y as usize][block.x as usize]="[B]"
    }
    for (item_id,item) in world.items.iter(){
        display[item.y as usize][item.x as usize]="[I]"
    }

    for row in &display {
        println!("{:?}", row);
    }



}