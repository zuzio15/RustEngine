use std::collections::HashSet;
use eframe::egui;
use eframe::egui::Key;
use crate::structure::{Item, Scene};
use crate::systems::Vector2d;

#[derive(Debug,Clone)]
pub enum InteractionType{
    Edit(i32,EditData),
    Delete(i32),
    IncrementVariable(String,i32), //zmienic na change i reszta dzialan
    SetVariable(String,i32),
    //Add?
}

#[derive(Debug,Clone)]
pub enum InteractionTrigger{
    Collision(i32),  
    Keyboard(Key),
    Item(i32), 
    Distance(f32,i32),
    ItemPickUp(i32),
    VariableValue(String,i32),
}

#[derive(Clone,Debug)]

pub struct Interaction{
    pub i_types: Vec<Vec<InteractionType>>, //na zewnątrz indeksowany , wewnętrz combo
    pub triggers: Vec<InteractionTrigger>,
    pub index: usize

}
#[derive(Debug,Clone,Copy)]
pub struct EditData{
    pub position: Option<Vector2d>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub is_solid: Option<bool>,
    pub is_pickable: Option<bool>,
}

impl Interaction{

    pub fn new(i_types: Vec<Vec<InteractionType>>, triggers: Vec<InteractionTrigger>)->Interaction{
        Interaction{
            i_types,
            triggers,
            index: 0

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
                InteractionTrigger::Distance(distance,item_id)=>{
                    if (scene.character.position-scene.get_item(*item_id).position).length()<=*distance{
                        counter+=1;
                    }
                },
                InteractionTrigger::Keyboard(key)=>{
                    if keys.contains(key){
                        counter+=1;
                    }
                }
                InteractionTrigger::VariableValue(name,value)=>{
                    if scene.variables.get(name).unwrap().value==*value{
                        counter+=1;
                    }
                }
            }
        }
        
        self.triggers.len()== counter

    }

    pub fn execute_interaction(&mut self, scene: &mut Scene){
        println!("Index na poczatku : {}",self.index);
        let combo =&self.i_types[self.index];
        for interaction in combo{
            match interaction {
                InteractionType::Delete(item_id) =>{
                    if scene.items.contains_key(&item_id){
                        println!("interakcja delete");
                        scene.delete_item(*item_id);
                        self.index=(self.index+1)%self.i_types.len();
                    }

                    println!("DODAJE INDEX");
                },
                InteractionType::Edit(item_id,data)=>{
                    println!("interakcja edit");
                    if scene.items.contains_key(&item_id){
                        scene.edit_item(*item_id,*data);
                        self.index=(self.index+1)%self.i_types.len();
                    }

                    println!("DODAJE INDEX {}", self.index);



                },
                InteractionType::IncrementVariable(name,value)=>{
                    scene.variables.get_mut(name).unwrap().add(*value);
                    println!("interakcja increment variable nazwa: {} ,wartosc:{}",name,scene.variables.get(name).unwrap().value);
                    self.index=(self.index+1)%self.i_types.len();
                },
                InteractionType::SetVariable(name,value)=>{
                    scene.variables.get_mut(name).unwrap().set(*value);
                    println!("interakcja set variable nazwa: {} ,wartosc:{}",name,scene.variables.get(name).unwrap().value);

                    self.index=(self.index+1)%self.i_types.len();
                },

            }
        }



    }
}

