
mod structure;
mod engine;
mod ui;

use crate::structure::World;
use crate::structure::Character;

use crate::ui::genenrate_world;
use crate::engine::engine_loop;


fn main() {
    let mut character = Character::new(1,4,4,1,1,true);

    let mut world = World::new(character);

    genenrate_world(&world);
    engine_loop(world);

}
