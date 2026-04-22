
pub struct Block {
    pub block_id: i32,
    pub x: i32,
    pub y: i32,
     pub(crate) width: i32,
     pub(crate) height: i32,
     pub(crate) is_solid: bool,
}

impl Block {
    pub(crate) fn new(block_id: i32, x: i32, y: i32, width: i32, height: i32, is_solid: bool) -> Block {
        Block{
            block_id,
            x,
            y,
            width,
            height,
            is_solid,
        }
    }
}