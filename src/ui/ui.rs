use std::collections::HashSet;
use eframe::App;
use eframe::egui;
use eframe::egui::{vec2, Color32, Event, Key, Pos2, Rect, Sense, Stroke, Vec2};
use crate::engine;
use crate::engine::game;
use crate::engine::game::update_character;
use crate::structure::Scene;
use crate::systems::{EditData, Interaction, InteractionTrigger, InteractionType, Vector2d};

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
    variable_add_input: VariableAddInput,
    interaction_builder: InteractionBuilder,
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

struct VariableAddInput{
    name: String,
    value:String,
    max: String,
    min: String,
}

#[derive(Default)]
pub struct InteractionBuilder {
    pub triggers: Vec<InteractionTrigger>,
    pub current_combo: Vec<InteractionType>,
    pub effects: Vec<Vec<InteractionType>>,

    pub selected_trigger_kind: usize,
    pub selected_effect_kind: usize,


    pub temp_i32: i32,
    pub temp_f32: f32,
    pub temp_string: String,


    pub temp_key_string: String,

    pub edit_use_position: bool,
    pub edit_pos_x: f32,
    pub edit_pos_y: f32,

    pub edit_use_width: bool,
    pub edit_width: f32,

    pub edit_use_height: bool,
    pub edit_height: f32,

    pub edit_use_solid: bool,
    pub edit_solid: bool,

    pub edit_use_pickable: bool,
    pub edit_pickable: bool,
}

impl MyUi {
    fn new(_cc: &eframe::CreationContext<'_>, scene:  Scene) -> Self {
        MyUi{label: "Component list".to_string(), scene, runtime_scene: None,
            block_add_input: BlockAddInput{x:String::new(),y:String::new(),width:String::new(),height:String::new(),color: Color32::GRAY,solid:true},
            item_add_input: ItemAddInput{x:String::new(),y:String::new(),width:String::new(),height:String::new(),color: Color32::GRAY,solid:true,pickable:true},
            variable_add_input: VariableAddInput{name:String::new(),value:String::new(),max:String::new(),min:String::new()},
            interaction_builder: InteractionBuilder::default(),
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
        let mut variable_to_delete = None;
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
            //Listing variables

            ui.label("Variables");
            for (name,variable) in self.scene.variables.iter(){
                ui.horizontal(|ui| {
                    ui.label(format!("{} value:{}",name,variable.value));
                    if ui.button("delete").clicked(){
                        variable_to_delete = Some(name.clone());
                    }
                });

            }
            if let Some(id) = item_to_delete{engine::delete_item_parser(&mut self.scene, id)}
            if let Some(id)= block_to_delete {engine::delete_block_parser(&mut self.scene, id);};
            if let Some(name)= variable_to_delete {engine::delete_variable_parser(&mut self.scene, name);};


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

            ui.label("Add new variable");
            ui.text_edit_singleline(&mut self.variable_add_input.name);
            ui.text_edit_singleline(&mut self.variable_add_input.value);
            ui.text_edit_singleline(&mut self.variable_add_input.max);
            ui.text_edit_singleline(&mut self.variable_add_input.min);

            if ui.button("Add variable").clicked(){
                engine::add_variable_parser(&mut self.scene,&self.variable_add_input.name,&self.variable_add_input.value,&self.variable_add_input.max,&self.variable_add_input.min);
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
            if let Some(idx) = interaction_to_delete{engine::delete_interaction_parser(&mut self.scene, idx)}




            ui.group(|ui| {

                //TRIGGERS
                ui.strong("1. Add Triggers");
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_source("trigger_combo")
                        .selected_text(match self.interaction_builder.selected_trigger_kind {
                            0 => "Collision",
                            1 => "Keyboard",
                            2 => "Item",
                            3 => "Distance",
                            4 => "ItemPickUp",
                            5 => "VariableValue",
                            _ => "Unknown",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.interaction_builder.selected_trigger_kind, 0, "Collision");
                            ui.selectable_value(&mut self.interaction_builder.selected_trigger_kind, 1, "Keyboard");
                            ui.selectable_value(&mut self.interaction_builder.selected_trigger_kind, 2, "Item");
                            ui.selectable_value(&mut self.interaction_builder.selected_trigger_kind, 3, "Distance");
                            ui.selectable_value(&mut self.interaction_builder.selected_trigger_kind, 4, "ItemPickUp");
                            ui.selectable_value(&mut self.interaction_builder.selected_trigger_kind, 5, "VariableValue");
                        });


                    match self.interaction_builder.selected_trigger_kind {
                        0 | 2 | 4 => { // Collision(i32), Item(i32), ItemPickUp(i32)
                            ui.label("ID:");
                            ui.add(egui::DragValue::new(&mut self.interaction_builder.temp_i32));
                        }
                        1 => {
                            ui.label("Key (1 letter):");


                            ui.text_edit_singleline(&mut self.interaction_builder.temp_key_string);


                            if self.interaction_builder.temp_key_string.len() > 1 {
                                let last_char = self.interaction_builder.temp_key_string.chars().last().unwrap();
                                self.interaction_builder.temp_key_string = last_char.to_string();
                            }


                            self.interaction_builder.temp_key_string = self.interaction_builder.temp_key_string.to_uppercase();
                        }
                        3 => {
                            ui.label("Distance:");
                            ui.add(egui::DragValue::new(&mut self.interaction_builder.temp_f32));
                            ui.label("Target ID:");
                            ui.add(egui::DragValue::new(&mut self.interaction_builder.temp_i32));
                        }
                        5 => {
                            ui.label("Var Name:");
                            ui.text_edit_singleline(&mut self.interaction_builder.temp_string);
                            ui.label("Value:");
                            ui.add(egui::DragValue::new(&mut self.interaction_builder.temp_i32));
                        }
                        _ => {}
                    }

                    if ui.button("Add Trigger").clicked() {
                        let new_trigger = match self.interaction_builder.selected_trigger_kind {
                            0 => InteractionTrigger::Collision(self.interaction_builder.temp_i32),

                            1 => {

                                let key_char = self.interaction_builder.temp_key_string.chars().next().unwrap_or('A');

                                let parsed_key = match key_char {
                                    'B' => Key::B,
                                    'C' => Key::C,
                                    'E' => Key::E,
                                    'F' => Key::F,
                                    'G' => Key::G,
                                    'H' => Key::H,
                                    'I' => Key::I,
                                    'J' => Key::J,
                                    'K' => Key::K,
                                    'L' => Key::L,
                                    'M' => Key::M,
                                    'N' => Key::N,
                                    'O' => Key::O,
                                    'P' => Key::P,
                                    'Q' => Key::Q,
                                    'R' => Key::R,
                                    'T' => Key::T,
                                    'U' => Key::U,
                                    'V' => Key::V,
                                    'X' => Key::X,
                                    'Y' => Key::Y,
                                    'Z' => Key::Z,

                                    _ => Key::Enter,
                                };

                                InteractionTrigger::Keyboard(parsed_key)
                            },
                            2 => InteractionTrigger::Item(self.interaction_builder.temp_i32),
                            3 => InteractionTrigger::Distance(self.interaction_builder.temp_f32, self.interaction_builder.temp_i32),
                            4 => InteractionTrigger::ItemPickUp(self.interaction_builder.temp_i32),
                            5 => InteractionTrigger::VariableValue(self.interaction_builder.temp_string.clone(), self.interaction_builder.temp_i32),
                            _ => InteractionTrigger::Collision(0),
                        };
                        self.interaction_builder.triggers.push(new_trigger);
                    }
                });

                ui.label(format!("Current triggers: {:?}", self.interaction_builder.triggers));
                ui.separator();


                // INTERACTION TYPES

                ui.strong("2. Build Effect Combo");


                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_source("effect_combo")
                        .selected_text(match self.interaction_builder.selected_effect_kind {
                            0 => "Edit",
                            1 => "Delete",
                            2 => "IncrementVariable",
                            3 => "SetVariable",
                            _ => "Unknown",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.interaction_builder.selected_effect_kind, 0, "Edit");
                            ui.selectable_value(&mut self.interaction_builder.selected_effect_kind, 1, "Delete");
                            ui.selectable_value(&mut self.interaction_builder.selected_effect_kind, 2, "IncrementVariable");
                            ui.selectable_value(&mut self.interaction_builder.selected_effect_kind, 3, "SetVariable");
                        });

                    match self.interaction_builder.selected_effect_kind {
                        0 => { // Edit(i32, EditData)
                            ui.label("Target ID:");
                            ui.add(egui::DragValue::new(&mut self.interaction_builder.temp_i32));
                        }
                        1 => { // Delete(i32)
                            ui.label("Target ID:");
                            ui.add(egui::DragValue::new(&mut self.interaction_builder.temp_i32));
                        }
                        2 | 3 => { // IncrementVariable / SetVariable
                            ui.label("Var Name:");
                            ui.text_edit_singleline(&mut self.interaction_builder.temp_string);
                            ui.label("Value:");
                            ui.add(egui::DragValue::new(&mut self.interaction_builder.temp_i32));
                        }
                        _ => {}
                    }
                });

                // EditData
                if self.interaction_builder.selected_effect_kind == 0 {
                    ui.group(|ui| {
                        ui.label("EditData Parameters:");
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.interaction_builder.edit_use_position, "Position:");

                            ui.add_enabled_ui(self.interaction_builder.edit_use_position, |ui| {
                                ui.label("X:");
                                ui.add(egui::DragValue::new(&mut self.interaction_builder.edit_pos_x));

                                ui.label("Y:");
                                ui.add(egui::DragValue::new(&mut self.interaction_builder.edit_pos_y));
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.interaction_builder.edit_use_width, "Width:");
                            ui.add_enabled(self.interaction_builder.edit_use_width, egui::DragValue::new(&mut self.interaction_builder.edit_width));

                            ui.checkbox(&mut self.interaction_builder.edit_use_height, "Height:");
                            ui.add_enabled(self.interaction_builder.edit_use_height, egui::DragValue::new(&mut self.interaction_builder.edit_height));
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.interaction_builder.edit_use_solid, "Set Solid");
                            ui.add_enabled(self.interaction_builder.edit_use_solid, egui::Checkbox::new(&mut self.interaction_builder.edit_solid, "Solid"));

                            ui.checkbox(&mut self.interaction_builder.edit_use_pickable, "Set Pickable");
                            ui.add_enabled(self.interaction_builder.edit_use_pickable, egui::Checkbox::new(&mut self.interaction_builder.edit_pickable, "Pickable"));
                        });

                    });
                }

                if ui.button("Add to Combo (+)").clicked() {
                    let new_effect = match self.interaction_builder.selected_effect_kind {
                        0 => {

                            let e_data = EditData {
                                position: if self.interaction_builder.edit_use_position {
                                    Some(Vector2d::new(self.interaction_builder.edit_pos_x, self.interaction_builder.edit_pos_y))
                                } else {
                                    None
                                },
                                width: if self.interaction_builder.edit_use_width { Some(self.interaction_builder.edit_width) } else { None },
                                height: if self.interaction_builder.edit_use_height { Some(self.interaction_builder.edit_height) } else { None },
                                is_solid: if self.interaction_builder.edit_use_solid { Some(self.interaction_builder.edit_solid) } else { None },
                                is_pickable: if self.interaction_builder.edit_use_pickable { Some(self.interaction_builder.edit_pickable) } else { None },
                            };
                            InteractionType::Edit(self.interaction_builder.temp_i32, e_data)
                        }
                        1 => InteractionType::Delete(self.interaction_builder.temp_i32),
                        2 => InteractionType::IncrementVariable(self.interaction_builder.temp_string.clone(), self.interaction_builder.temp_i32),
                        3 => InteractionType::SetVariable(self.interaction_builder.temp_string.clone(), self.interaction_builder.temp_i32),
                        _ => InteractionType::Delete(0),
                    };
                    self.interaction_builder.current_combo.push(new_effect);
                }

                ui.label(format!("Current Combo: {:?}", self.interaction_builder.current_combo));

                if ui.button("Finalize Combo (➔ Next Step)").clicked() && !self.interaction_builder.current_combo.is_empty() {
                    self.interaction_builder.effects.push(self.interaction_builder.current_combo.clone());
                    self.interaction_builder.current_combo.clear();
                }

                ui.label(format!("Saved Sequence: {:?}", self.interaction_builder.effects));
                ui.separator();


                // FINAL CREATE

                if ui.button(" CREATE FULL INTERACTION").clicked() {


                    let new_interaction = Interaction::new(self.interaction_builder.effects.clone(),self.interaction_builder.triggers.clone());

                    engine::add_interaction_parser(&mut self.scene, new_interaction);
                    self.interaction_builder = InteractionBuilder::default();
                }
            });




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