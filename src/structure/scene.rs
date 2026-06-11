use std::collections::{HashMap, HashSet};
use eframe::egui::Color32;
use crate::structure::{Block, Item, Character};
use crate::systems::{EditData, Variable, Vector2d};

#[derive(Clone)]
pub struct Scene {
    pub blocks: HashMap<i32,Block>,
    pub items: HashMap<i32,Item>,
    pub character: Character,
    pub next_block_id:i32,
    pub next_item_id: i32,
    pub spatial_block_grid: HashMap<(i32, i32),Vec<i32>>,  //tylko bloki solid?  //1 hasjmap na wszystko solid, 2 na interktowalne rzeczy??? -tak
    pub spatial_item_grid: HashMap<(i32, i32),Vec<i32>>, //tylko solid itemki
    pub spatial_pickable_item_grid:  HashMap<(i32, i32),Vec<i32>>,
    pub(crate) cell_size: i32,
    pub(crate) frames: i32,
    pub(crate) time:f32,
    pub(crate) gravity:f32,
    pub (crate) variables: HashMap<String,Variable>, //temp, jak potem bedzie struct w game to tam trzymac bo ma byc takie same miedzy scenami
}


impl Scene {

    pub fn new(character: Character) -> Scene {
        Scene {
            blocks: HashMap::new(),
            items: HashMap::new(),
            character,
            next_block_id:0,
            next_item_id:0,
            spatial_block_grid: HashMap::new(),
            spatial_item_grid: HashMap::new(),
            spatial_pickable_item_grid: HashMap::new(),
            cell_size:10, // nie hardkodowac!!!!!!!!!!!!!!!!!!!!!!!!!!!!
            frames: 30,   //tego tez nie !!!
            time: 0f32,
            gravity: 25f32, //tego tez nie
            variables: HashMap::new(),
        }
    }

    pub fn get_item(&self, item_id:i32) -> &Item {
        &self.items[&item_id]
    }

    pub fn edit_item(&mut self, item_id:i32, data: EditData) {
        println!("edit item");
        self.delete_item_from_grid(item_id);
        println!("ify item");
        if data.position !=None{
            self.items.get_mut(&item_id).unwrap().position=data.position.unwrap();
        }
        if data.height !=None{
            self.items.get_mut(&item_id).unwrap().height=data.height.unwrap();
        }
        if data.width !=None{
            self.items.get_mut(&item_id).unwrap().width=data.width.unwrap();
        }
        if data.is_solid !=None{
            self.items.get_mut(&item_id).unwrap().is_solid=data.is_solid.unwrap();
        }
        if data.is_pickable !=None{
            self.items.get_mut(&item_id).unwrap().is_pickable=data.is_pickable.unwrap();
        }

        println!("addujemy item");
        self.add_item_to_grid(item_id);

    }

    pub(crate) fn add_block(&mut self,position:Vector2d, width: f32, height: f32, is_solid: bool,color:Color32 ) {
        let block =Block::new(self.next_block_id,position,width,height,is_solid,color);
        self.blocks.insert(block.block_id, block);

        let min_x= (position.x/self.cell_size as f32).floor() as i32;
        let max_x= ((position.x+width)/self.cell_size as f32).floor() as i32;
        let min_y= (position.y/self.cell_size as f32).floor() as i32;
        let max_y= ((position.y+height)/self.cell_size as f32).floor() as i32;
        if is_solid==true{
            for i in min_x ..=max_x {
                for j in  min_y ..=max_y {
                    self.spatial_block_grid.entry( (i, j) ).or_insert_with(Vec::new)
                        .push(self.next_block_id);

                }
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
        
        if block.is_solid==true{
            for i in min_x ..=max_x {
                for j in  min_y ..=max_y {
                    self.spatial_block_grid.get_mut(&(i, j)).unwrap().retain(|&x| x != block_id);

                }
            } 
        }
        
        

        self.blocks.remove(&block_id);
    }


    pub(crate) fn add_item(&mut self, position:Vector2d, width: f32, height: f32, is_solid: bool, is_pickable: bool,color:Color32) {
        let item = Item::new(self.next_item_id,position,width,height,is_solid,is_pickable,color);
        self.items.insert(item.item_id , item);

        self.add_item_to_grid(self.next_item_id);

        self.next_item_id+=1;
    }

    pub fn add_item_to_grid(&mut self,item_id : i32){

        let item=self.items.get(&item_id).unwrap();

        let min_x= (item.position.x/self.cell_size as f32).floor() as i32;
        let max_x= ((item.position.x+item.width)/self.cell_size as f32).floor() as i32;
        let min_y= (item.position.y/self.cell_size as f32).floor() as i32;
        let max_y= ((item.position.y+item.height)/self.cell_size as f32).floor() as i32;

        if item.is_solid==true && item.is_pickable==false {
            for i in min_x ..=max_x {
                for j in  min_y ..=max_y {
                    self.spatial_item_grid.entry( (i, j) ).or_insert_with(Vec::new)
                        .push(item_id);

                }
            }
        }
        if item.is_pickable==true{
            for i in min_x ..=max_x {
                for j in  min_y ..=max_y {
                    self.spatial_pickable_item_grid.entry( (i, j) ).or_insert_with(Vec::new)
                        .push(item_id);

                }
            }
        }
    }

    pub(crate) fn delete_item(&mut self, item_id: i32){
        println!("robie delete from grid");
        self.delete_item_from_grid(item_id);
        println!("robie remove");
        self.items.remove(&item_id);
    }

    pub fn delete_item_from_grid(&mut self,item_id:i32){
        let item=self.items.get(&item_id).unwrap();
        let min_x= (item.position.x/self.cell_size as f32).floor() as i32;
        let max_x= ((item.position.x+item.width)/self.cell_size as f32).floor() as i32;
        let min_y= (item.position.y/self.cell_size as f32).floor() as i32;
        let max_y= ((item.position.y+item.height)/self.cell_size as f32).floor() as i32;
        if item.is_solid==true  && item.is_pickable==false{
            for i in min_x ..=max_x {
                for j in  min_y ..=max_y {
                    self.spatial_item_grid.get_mut(&(i, j)).unwrap().retain(|&x| x != item_id);

                }
            }
        }
        if item.is_pickable==true{
            for i in min_x ..=max_x {
                for j in  min_y ..=max_y {
                    self.spatial_pickable_item_grid.get_mut(&(i, j)).unwrap().retain(|&x| x != item_id);

                }
            }
        }
    }

    pub(crate) fn pickup_item(&mut self, item_id:&i32 ){
        let item=self.items.get(&item_id).unwrap().to_owned();
        self.character.inventory.insert(item);
        self.delete_item(*item_id);

    }
    
    pub(crate) fn add_variable(&mut self, name:String, variable: Variable){
        self.variables.insert(name, variable);
    }
    pub(crate) fn delete_variable(&mut self, name:String){
        self.variables.remove(&name);
    }
    

}