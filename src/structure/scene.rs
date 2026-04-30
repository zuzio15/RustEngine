use std::collections::HashMap;
use crate::structure::{Block, Item, Character};
use crate::systems::Vector2d;

#[derive(Clone)]
pub struct Scene {
    pub blocks: HashMap<i32,Block>,
    pub items: HashMap<i32,Item>,
    pub character: Character,
    pub next_block_id:i32,
    pub next_item_id: i32,
    pub spatial_grid: HashMap<(i32, i32),Vec<i32>>,
    pub(crate) cell_size: i32,
    dt: f32
}


impl Scene {

    pub fn new(character: Character) -> Scene {
        Scene {
            blocks: HashMap::new(),
            items: HashMap::new(),
            character,
            next_block_id:0,
            next_item_id:0,
            spatial_grid: HashMap::new(),
            cell_size:10, // nie hardkodowac!!!!!!!!!!!!!!!!!!!!!!!!!!!!
            dt: 0.0
        }
    }
    pub(crate) fn add_block(&mut self,position:Vector2d, width: f32, height: f32, is_solid: bool ) {
        let block =Block::new(self.next_block_id,position,width,height,is_solid);
        self.blocks.insert(block.block_id, block);

        let min_x= (position.x/self.cell_size as f32).floor() as i32;
        let max_x= ((position.x+width)/self.cell_size as f32).floor() as i32;
        let min_y= (position.y/self.cell_size as f32).floor() as i32;
        let max_y= ((position.y+height)/self.cell_size as f32).floor() as i32;

        for i in min_x ..=max_x {
            for j in  min_y ..=max_y {
                self.spatial_grid.entry( (i,j) ).or_insert_with(Vec::new)
                    .push(self.next_block_id);

            }
        }
        self.next_block_id+=1;

    }

    pub(crate) fn delete_block(&mut self, block_id: i32){


        let block=self.blocks.get(&block_id).unwrap();
        let min_x= (block.position.x/self.cell_size as f32).floor() as i32;
        let max_x= ((block.position.x+block.width)/self.cell_size as f32).floor() as i32;
        let min_y= (block.position.y/self.cell_size as f32).floor() as i32;
        let max_y= ((block.position.y+block.height)/self.cell_size as f32).floor() as i32;
        self.blocks.remove(&block_id);
        for i in min_x ..=max_x {
            for j in  min_y ..=max_y {
                self.spatial_grid.get_mut(&(i,j)).unwrap().retain(|&x| x != block_id);

            }
        }


    }


    //pozmieniac i pododawac spatail grid

    pub(crate) fn add_item(&mut self, position:Vector2d, width: f32, height: f32, is_solid: bool, is_pickable: bool) {
        let item = Item::new(self.next_item_id,position,width,height,is_solid,is_pickable);
        self.items.insert(item.item_id , item);
        self.next_item_id+=1;
    }

    pub(crate) fn delete_item(&mut self, item_id: i32){
        self.items.remove(&item_id);
    }

}