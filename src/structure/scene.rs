use std::collections::HashMap;
use crate::structure::{Block, Item, Character};

pub struct Scene {
    pub blocks: HashMap<i32,Block>,
    pub items: HashMap<i32,Item>,
    pub character: Character,
    pub next_block_id:i32,
    pub next_item_id: i32,
}


impl Scene {

    pub fn new(character: Character) -> Scene {
        Scene {
            blocks: HashMap::new(),
            items: HashMap::new(),
            character,
            next_block_id:0,
            next_item_id:0,
        }
    }
    pub(crate) fn add_block(&mut self,x: i32, y: i32, width: i32, height: i32, is_solid: bool ) {
        let block =Block::new(self.next_block_id,x,y,width,height,is_solid);
        self.blocks.insert(block.block_id, block);
        self.next_block_id+=1;

    }

    pub(crate) fn delete_block(&mut self, block_id: i32){
        self.blocks.remove(&block_id);
    }

    pub(crate) fn add_item(&mut self, x: i32, y: i32, width: i32, height: i32, is_solid: bool, is_pickable: bool) {
        let item = Item::new(self.next_item_id,x,y,width,height,is_solid,is_pickable);
        self.items.insert(item.item_id , item);
        self.next_item_id+=1;
    }

    pub(crate) fn delete_item(&mut self, item_id: i32){
        self.items.remove(&item_id);
    }

}