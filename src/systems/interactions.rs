use std::collections::HashSet;
use eframe::egui;
use eframe::egui::Key;
use crate::structure::{Item, Scene};
use crate::systems::Vector2d;

#[derive(Debug,Clone)]
pub enum InteractionType{
    Edit(i32,EditData),
    Delete,
    //Add?
}

#[derive(Debug,Clone)]
pub enum InteractionTrigger{
    Collision(i32),  
    Keyboard(Key),
    Item(i32), 
    Distance(f32),
    ItemPickUp(i32)
}

#[derive(Clone)]

pub struct Interaction{
    pub i_type: InteractionType,
    pub triggers: Vec<InteractionTrigger>,
    pub object: i32,

}
#[derive(Debug,Clone,Copy)]
pub struct EditData{
    pub position: Option<Vector2d>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub is_solid: Option<bool>,
    pub is_pickable: Option<bool>,
}

impl Interaction{  //interaction composite i potem pokolei interakcje z listy z 1 triggerem (zapetlanie pod 1 rzecz)

    pub fn new(i_type: InteractionType, triggers: Vec<InteractionTrigger>, object: i32)->Interaction{
        Interaction{
            i_type,
            triggers,
            object
        }
    }

    pub fn can_interact(&self,scene: &Scene,hit_item:bool,pick_up_items:&HashSet<i32>,keys: &HashSet<Key>)->bool{
        let mut counter=0;
        for trigger in &self.triggers{
            match trigger {
                InteractionTrigger::Collision(item_id)=>{
                    //jeszcze pomyslec co jak nie pickable item kolizja !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
                    if pick_up_items.contains(item_id){
                        counter+=1;
                    }
                    
                },
                InteractionTrigger::Item(item_id)=>{
                    if scene.character.inventory.iter().any(|item| item.item_id==*item_id){
                        counter+=1;
                    }
                },
                InteractionTrigger::ItemPickUp(item_id)=>{
                    if pick_up_items.contains(item_id){
                        counter+=1;
                    }
                },
                InteractionTrigger::Distance(distance)=>{
                    if (scene.character.position-scene.get_item(self.object).position).length()<=*distance{
                        counter+=1;
                    }
                },
                InteractionTrigger::Keyboard(key)=>{
                    if keys.contains(key){
                        counter+=1;
                    }
                }
            }
        }
        
        self.triggers.len()== counter

    }

    pub fn execute_interaction(&self, scene: &mut Scene){
        match self.i_type {
            InteractionType::Delete =>{
                if scene.items.contains_key(&self.object){
                    scene.delete_item(self.object);
                }

            },
            InteractionType::Edit(item_id,data)=>{
                if scene.items.contains_key(&self.object){
                    scene.edit_item(item_id,data);                }

            }
            
        }
    }
}


//game:
// can interact-> + item picked up
// sprawdzamy po typach triggerow
//jak ok to robimy interakcje