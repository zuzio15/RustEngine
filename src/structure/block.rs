use eframe::egui::Color32;
use eframe::wgpu::Color;
use crate::systems::Vector2d;

#[derive(Clone)]
pub struct Block {
    pub block_id: i32,
    pub position: Vector2d,
     pub(crate) width: f32,
     pub(crate) height: f32,
     pub(crate) is_solid: bool,
    pub(crate) color: Color32
}

impl Block {
    pub(crate) fn new(block_id: i32, position: Vector2d, width: f32, height: f32, is_solid: bool, color:Color32) -> Block {
        Block{
            block_id,
            position,
            width,
            height,
            is_solid,
            color
        }
    }
}