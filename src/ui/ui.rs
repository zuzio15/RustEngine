use std::f32::consts::TAU;
use eframe::App;
use eframe::egui;
use eframe::egui::{vec2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use eframe::Frame;
use crate::engine;
use crate::structure::Scene;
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
    block_add_input: BlockAddInput,

}

struct BlockAddInput{
    x: String,
    y: String,
    width: String,
    height: String,
}

impl MyUi {
    fn new(_cc: &eframe::CreationContext<'_>, scene:  Scene) -> Self {
        MyUi{label: "Component list".to_string(), scene, block_add_input: BlockAddInput{x:String::new(),y:String::new(),width:String::new(),height:String::new()}}
    }

    fn sidebar(&mut self, ui: &mut egui::Ui){
        let mut to_delete=None;
        ui.vertical(|ui| {
            ui.label(&self.label);
            for (block_id,_) in self.scene.blocks.iter(){
                ui.horizontal(|ui| {
                    ui.label(block_id.to_string());
                    if ui.button("delete").clicked(){
                         to_delete = Some(*block_id);
                    }
                });

            }
            if let Some(id)=to_delete{engine::delete_block_parser(&mut self.scene, id);};

            ui.label("Add new block");
            let add_block_x = ui.text_edit_singleline(&mut self.block_add_input.x);
            let add_block_y = ui.text_edit_singleline(&mut self.block_add_input.y);
            let add_block_width = ui.text_edit_singleline(&mut self.block_add_input.width);
            let add_block_height = ui.text_edit_singleline(&mut self.block_add_input.height);
            if ui.button("Add block").clicked(){
                engine::add_block_parser(&mut self.scene,&self.block_add_input.x,&self.block_add_input.y,&self.block_add_input.width,&self.block_add_input.height);
            }
        });


    }

    fn content(&mut self, ui: &mut egui::Ui){
        ui.vertical(|ui| {
            ui.label("Game");

            let size = Vec2::splat(1000.0);
            let sense=Sense::hover();
            let (response,painter)= ui.allocate_painter(size,sense);
            let rect = response.rect;
            painter.rect_filled(Rect{ min: Pos2{x:rect.min.x,y:rect.min.y}, max: Pos2{x:rect.max.x,y:rect.max.y} }
                                , (2), (Color32::from_rgb(237,226,161)));
            for (_,block) in self.scene.blocks.iter(){
                painter.rect_filled(Rect{ min: Pos2{x:rect.min.x+block.position.x,y:rect.min.y+block.position.y}, max: Pos2{x:rect.min.x+block.position.x+block.width,y:rect.min.y+block.position.y+block.height} }
                                    , (2), (Color32::from_rgb(10,228,216)));

            }
            painter.rect_filled(Rect{ min: Pos2{x:rect.min.x+self.scene.character.position.x,y:rect.min.y+self.scene.character.position.y}, max: Pos2{x:rect.min.x+self.scene.character.position.x+self.scene.character.width,y:rect.min.y+self.scene.character.position.y+self.scene.character.height} }
                                , (2), (Color32::from_rgb(9,158,66)));
        });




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