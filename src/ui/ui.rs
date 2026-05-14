use std::collections::HashSet;
use std::time::Duration;
use eframe::App;
use eframe::egui;
use eframe::egui::{vec2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use eframe::Frame;
use crate::engine;
use crate::engine::game;
use crate::engine::game::update_character;
use crate::structure::Scene;
use crate::systems::{move_character, Vector2d};

pub fn ui_main(scene: Scene) {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Engine",
        options,
        Box::new(|cc| Ok(Box::new(MyUi::new(cc,scene)))),
    );
}

struct MyUi {
    label: String,
    scene: Scene,
    runtime_scene: Option<Scene>,
    block_add_input: BlockAddInput,
    item_add_input: ItemAddInput,
    is_playing: bool,

}

struct BlockAddInput{
    x: String,
    y: String,
    width: String,
    height: String,
    //solid: bool dodac z checkboxem
}

struct ItemAddInput {
    x: String,
    y: String,
    width: String,
    height: String,
}

impl MyUi {
    fn new(_cc: &eframe::CreationContext<'_>, scene:  Scene) -> Self {
        MyUi{label: "Component list".to_string(), scene, runtime_scene: None,
            block_add_input: BlockAddInput{x:String::new(),y:String::new(),width:String::new(),height:String::new()},
            item_add_input: ItemAddInput{x:String::new(),y:String::new(),width:String::new(),height:String::new()},

            is_playing:false}
    }

    fn sidebar(&mut self, ui: &mut egui::Ui){
        let mut block_to_delete =None;
        let mut item_to_delete= None;
        ui.vertical(|ui| {
            ui.add_enabled_ui(!self.is_playing, |ui|{
                ui.label(&self.label);
                //Listing blocks
                ui.label("Blocks");
                for (block_id,_) in self.scene.blocks.iter(){
                    ui.horizontal(|ui| {
                        ui.label(block_id.to_string());
                        if ui.button("delete").clicked(){
                            block_to_delete = Some(*block_id);
                        }
                    });

                }
                //Listing items
                ui.label("Items");
                for (item_id,_) in self.scene.items.iter(){
                    ui.horizontal(|ui| {
                        ui.label(item_id.to_string());
                        if ui.button("delete").clicked(){
                            item_to_delete = Some(*item_id);
                        }
                    });

                }
                if let Some(id) = item_to_delete{engine::delete_item_parser(&mut self.scene, id)}
                if let Some(id)= block_to_delete {engine::delete_block_parser(&mut self.scene, id);};

                ui.label("Add new block");
                ui.text_edit_singleline(&mut self.block_add_input.x);
                ui.text_edit_singleline(&mut self.block_add_input.y);
                 ui.text_edit_singleline(&mut self.block_add_input.width);
                 ui.text_edit_singleline(&mut self.block_add_input.height);
                if ui.button("Add block").clicked(){
                    engine::add_block_parser(&mut self.scene,&self.block_add_input.x,&self.block_add_input.y,&self.block_add_input.width,&self.block_add_input.height);
                }
                
                ui.label("Add new item");
                ui.text_edit_singleline(&mut self.item_add_input.x);
                ui.text_edit_singleline(&mut self.item_add_input.y);
                ui.text_edit_singleline(&mut self.item_add_input.width);
                ui.text_edit_singleline(&mut self.item_add_input.height);
                if ui.button("Add item").clicked(){
                    engine::add_item_parser(&mut self.scene,&self.item_add_input.x,&self.item_add_input.y,&self.item_add_input.width,&self.item_add_input.height);
                }
                
                
            });

        });


    }

    fn content(&mut self, ui: &mut egui::Ui){
        ui.vertical(|ui| {
            ui.label("Game");
            if ui.button("▶").clicked(){
                self.is_playing = !self.is_playing;
                self.runtime_scene = Some(self.scene.clone());

            }
            //scene drawing
            let size = Vec2::splat(1000.0);
            let sense=Sense::hover();
            let (response,painter)= ui.allocate_painter(size,sense);
            let rect = response.rect;
            painter.rect_filled(Rect{ min: Pos2{x:rect.min.x,y:rect.min.y}, max: Pos2{x:rect.max.x,y:rect.max.y} }
                                , (2), (Color32::from_rgb(237,226,161)));

            let scene = if self.is_playing{
                self.runtime_scene.as_ref().unwrap()
            }
            else{
                &self.scene
            };
            //blocks rendering
            for (_,block) in scene.blocks.iter(){
                painter.rect_filled(Rect{ min: Pos2{x:rect.min.x+block.position.x,y:rect.min.y+block.position.y}, max: Pos2{x:rect.min.x+block.position.x+block.width,y:rect.min.y+block.position.y+block.height} }
                                    , (0), (Color32::from_rgb(10,228,216)));

            }
            //items rendering
            for (_,item) in scene.items.iter(){
                painter.rect_filled(Rect{ min: Pos2{x:rect.min.x+item.position.x,y:rect.min.y+item.position.y}, max: Pos2{x:rect.min.x+item.position.x+item.width,y:rect.min.y+item.position.y+item.height} }
                                    , (0), (Color32::from_rgb(230,218,94)));

            }
            painter.rect_filled(Rect{ min: Pos2{x:rect.min.x+scene.character.position.x,y:rect.min.y+scene.character.position.y}, max: Pos2{x:rect.min.x+scene.character.position.x+scene.character.width,y:rect.min.y+scene.character.position.y+scene.character.height} }
                                , (0), (Color32::from_rgb(9,158,66)));
        });
        //input for game
        if self.is_playing{
            let mut inputs=HashSet::new();  //zmienic na wszystkie streamem
            ui.input(|i|{
                if i.key_down(egui::Key::A){
                    inputs.insert(egui::Key::A);
                }
                if i.key_down(egui::Key::S){
                    inputs.insert(egui::Key::S);

                }
                if i.key_down(egui::Key::D){
                    inputs.insert(egui::Key::D);

                }
                if i.key_down(egui::Key::W){
                    inputs.insert(egui::Key::W);

                }
            });
            game::collect_input(self.runtime_scene.as_mut().unwrap(),inputs);
            self.runtime_scene.as_mut().unwrap().time+=1f32/self.scene.frames as f32; //zeby sie updatowalo co sekunde -> bedzie widac klatki w ruchu?
            println!("czas sceny: {}",self.runtime_scene.as_ref().unwrap().time);
            update_character(self.runtime_scene.as_mut().unwrap());
        }




    }
}

impl App for MyUi {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {


        egui::CentralPanel::default().frame(egui::Frame::none().fill(Color32::from_rgb(232,228,216)))
            .show_inside(ui, |ui| {
                let total_width = ui.available_width();


                ui.horizontal(|ui| {
                    self.sidebar(ui);
                    self.content(ui);
                })

        });
    }

}