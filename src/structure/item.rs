use crate::systems::Vector2d;

#[derive(Clone)]
pub struct Item{
    pub item_id: i32,
    pub position: Vector2d,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) is_solid: bool,
    pub(crate) is_pickable: bool,
}

impl Item{
    pub(crate) fn new(item_id: i32, position: Vector2d, width: f32, height: f32, is_solid: bool, is_pickable: bool) ->Item{
        Item{
            item_id,
            position,
            width,
            height,
            is_solid,
            is_pickable,
        }

    }
}