pub struct Character {
    pub(crate) character_id: i32,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) speed: i32,
    //jump_height: i32,
    //inventory: ?,
     is_solid: bool,

}

impl Character {
    pub fn new(character_id: i32, x: i32, y: i32, width: i32, height: i32, speed: i32, is_solid: bool) -> Character {
        Character {
            character_id,
            x,
            y,
            width,
            height,
            is_solid,
            speed,
        }

    }
}