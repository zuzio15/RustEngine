use std::collections::HashSet;
use eframe::App;
use eframe::egui;
use eframe::egui::{vec2, Color32, Event, Key, Pos2, Rect, Sense, Stroke, Vec2};
use crate::engine;
use crate::engine::game;
use crate::engine::game::update_character;
use crate::structure::Scene;


pub fn ui_main(scene: Scene) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1920.0, 1080.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Engine",
        options,
        Box::new(|cc| Ok(Box::new(MyUi::new(cc,scene)))),

    );
}

#[derive(PartialEq)]
enum SettingTab {
    AddTab,
    IntTab,
}

struct MyUi {
    current_tab: SettingTab,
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
    color: Color32,
    solid: bool
}

struct ItemAddInput {
    x: String,
    y: String,
    width: String,
    height: String,
    color: Color32,
    solid: bool,
    pickable: bool,
}

impl MyUi {
    fn new(_cc: &eframe::CreationContext<'_>, scene:  Scene) -> Self {
        MyUi{label: "Component list".to_string(), scene, runtime_scene: None,
            block_add_input: BlockAddInput{x:String::new(),y:String::new(),width:String::new(),height:String::new(),color: Color32::GRAY,solid:true},
            item_add_input: ItemAddInput{x:String::new(),y:String::new(),width:String::new(),height:String::new(),color: Color32::GRAY,solid:true,pickable:true},
            current_tab: SettingTab::AddTab,
            is_playing:false}
    }

    fn sidebar(&mut self, ui: &mut egui::Ui){

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.current_tab, SettingTab::AddTab, "Ogólne");
                ui.selectable_value(&mut self.current_tab, SettingTab::IntTab, "Interakcje");
            });
            match self.current_tab {
                SettingTab::AddTab => {self.add_tab(ui)},
                SettingTab::IntTab => {self.int_tab(ui)},
            }
        });


    }


    fn add_tab(&mut self, ui: &mut egui::Ui){
        let mut block_to_delete =None;
        let mut item_to_delete= None;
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
            ui.color_edit_button_srgba(&mut self.block_add_input.color);
            ui.checkbox(&mut self.block_add_input.solid,"Solid");
            if ui.button("Add block").clicked(){
                engine::add_block_parser(&mut self.scene,&self.block_add_input.x,&self.block_add_input.y,&self.block_add_input.width,&self.block_add_input.height,self.block_add_input.color,self.block_add_input.solid);
            }

            ui.label("Add new item");
            ui.text_edit_singleline(&mut self.item_add_input.x);
            ui.text_edit_singleline(&mut self.item_add_input.y);
            ui.text_edit_singleline(&mut self.item_add_input.width);
            ui.text_edit_singleline(&mut self.item_add_input.height);
            ui.color_edit_button_srgba(&mut self.item_add_input.color);
            ui.checkbox(&mut self.item_add_input.solid,"Solid");
            ui.checkbox(&mut self.item_add_input.pickable,"Pickable");

            if ui.button("Add item").clicked(){
                engine::add_item_parser(&mut self.scene,&self.item_add_input.x,&self.item_add_input.y,&self.item_add_input.width,&self.item_add_input.height,self.item_add_input.color,self.item_add_input.solid,self.item_add_input.pickable);
            }


        });

    }

    fn int_tab(&mut self, ui: &mut egui::Ui){

        let mut interaction_to_delete= None;
        ui.add_enabled_ui(!self.is_playing, |ui|{
            ui.label("Interactions");
            for (idx, interaction) in self.scene.character.interactions.iter().enumerate() {
                ui.group(|ui| {
                    ui.vertical(|ui| {


                        ui.horizontal(|ui| {
                            ui.strong("Triggers: ");
                            if interaction.triggers.is_empty() {
                                ui.weak("None");
                            } else {
                                for trigger in &interaction.triggers {

                                    let trigger_text = format!("{:?}", trigger);
                                    ui.colored_label(egui::Color32::from_rgb(33, 48, 93), trigger_text);
                                }
                            }


                        });


                        ui.horizontal(|ui| {
                            ui.strong("Effects: ");
                            if interaction.i_types.is_empty() {
                                ui.weak("None");
                            } else {
                                ui.vertical(|ui| {



                                    for (g_idx, combo) in interaction.i_types.iter().enumerate() {


                                        ui.horizontal_wrapped(|ui| {
                                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);


                                            if g_idx == 0 {
                                                ui.label("  ➔ ");
                                            } else {
                                                ui.label("  ➔ ");
                                            }


                                            ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_rgb(36, 89, 50));
                                            ui.label("[");

                                            for (i_idx, i_type) in combo.iter().enumerate() {
                                                if i_idx > 0 {
                                                    ui.label(" + ");
                                                }
                                                ui.label(format!("{:?}", i_type));
                                            }

                                            ui.label("]");

                                            ui.style_mut().visuals.override_text_color = None;
                                        });
                                    }
                                });
                            }
                        });


                            if ui.button("Delete").clicked() {
                                interaction_to_delete = Some(idx);
                            }


                    });
                });
                ui.add_space(4.0);
            }
        });

    }
    fn content(&mut self, ui: &mut egui::Ui){
        ui.request_repaint_after( core::time::Duration::from_secs_f32(1.0 / self.scene.frames as f32));

        ui.vertical(|ui| {
            ui.label("Game");
            if ui.button("▶").clicked(){
                self.is_playing = !self.is_playing;
                self.runtime_scene = Some(self.scene.clone());

            }
            if self.is_playing {
                ui.ctx().send_viewport_cmd(
                    egui::ViewportCommand::CursorVisible(false),
                );
                ui.ctx().send_viewport_cmd(
                    egui::ViewportCommand::CursorGrab(
                        egui::CursorGrab::Locked,
                    ),
                );
            } else {
                ui.ctx().send_viewport_cmd(
                    egui::ViewportCommand::CursorVisible(true),
                );
                ui.ctx().send_viewport_cmd(
                    egui::ViewportCommand::CursorGrab(
                        egui::CursorGrab::None,
                    ),
                );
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
                                    , (0), block.color);

            }
            //items rendering
            for (_,item) in scene.items.iter(){
                painter.rect_filled(Rect{ min: Pos2{x:rect.min.x+item.position.x,y:rect.min.y+item.position.y}, max: Pos2{x:rect.min.x+item.position.x+item.width,y:rect.min.y+item.position.y+item.height} }
                                    , (0), item.color);

            }
            painter.rect_filled(Rect{ min: Pos2{x:rect.min.x+scene.character.position.x,y:rect.min.y+scene.character.position.y}, max: Pos2{x:rect.min.x+scene.character.position.x+scene.character.width,y:rect.min.y+scene.character.position.y+scene.character.height} }
                                , (0), scene.character.color);
        });
        //input for game
        if self.is_playing{
            let mut inputs=HashSet::new();
            ui.input(|i| {
                for key in [Key::W, Key::A, Key::S, Key::D] {
                    if i.key_down(key) {
                        inputs.insert(key);
                    }
                }

                for event in &i.events {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        ..
                    } = event
                    {
                        inputs.insert(*key);
                    }
                }
            });
            if inputs.contains(&Key::Escape ) {
                self.is_playing = false;
            }
            game::collect_input(self.runtime_scene.as_mut().unwrap(),&inputs);
            update_character(self.runtime_scene.as_mut().unwrap(),&inputs);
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