
pub struct Item{
    pub item_id: i32,
    pub x: i32,
    pub y: i32,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) is_solid: bool,
    is_pickable: bool,
}

impl Item{
    pub(crate) fn new(item_id: i32, x: i32, y: i32, width: i32, height: i32, is_solid: bool, is_pickable: bool) ->Item{
        Item{
            item_id,
            x,
            y,
            width,
            height,
            is_solid,
            is_pickable,
        }

    }
}