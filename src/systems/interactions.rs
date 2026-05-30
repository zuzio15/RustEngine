use std::collections::HashSet;
use eframe::egui;
use eframe::egui::Key;
use crate::structure::{Item, Scene};

#[derive(Debug,Clone)]
pub enum InteractionType{
    Edit, //dane do edycji
    Delete(i32), //id
    //Add?
}

#[derive(Debug,Clone)]
pub enum InteractionTrigger{
    Collision(i32),  //wziasc item id do kolizji
    Keyboard(Key),
    Item(i32), //sprawdzic czy mam item  //jednorazuwa na pickup?
    Distance(f32)
}

#[derive(Clone)]

pub struct Interaction{
    pub i_type: InteractionType,
    pub triggers: HashSet<InteractionTrigger>,
    pub object: Item,

}

impl Interaction{

    pub fn new(i_type: InteractionType, triggers: HashSet<InteractionTrigger>, object: Item)->Interaction{
        Interaction{
            i_type,
            triggers,
            object
        }
    }

    pub fn can_interact(&self,scene: &Scene)->bool{
        let mut counter=0;
        for trigger in &self.triggers{
            match trigger {
                InteractionTrigger::Collision(item_id)=>{},
                InteractionTrigger::Item(item_id)=>{
                    if scene.character.inventory.iter().any(|item| item.item_id==*item_id){
                        counter+=1;
                    }
                },
                InteractionTrigger::Distance(distance)=>{
                    if (scene.character.position-self.object.position).length()<=*distance{
                        counter+=1;
                    }
                },
                InteractionTrigger::Keyboard(Key)=>{

                }
            }
        }

        //jak spelnia wszystkie warunki to true
        self.triggers.len()== counter

    }

    pub fn execute_interaction(){
        //jak przejdzie can_interact to to wywołujemy
    }
}


//game:
// can interact-> + item picked up
// sprawdzamy po typach triggerow
//jak ok to robimy interakcje