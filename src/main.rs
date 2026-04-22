
mod structure;
mod engine;
mod ui;
mod systems;

use crate::structure::Scene;
use crate::structure::Character;

use crate::ui::genenrate_world;
use crate::engine::engine_loop;


fn main() {
    let mut character = Character::new(1,3,3,1,2,1,true);

    let mut scene = Scene::new(character);

    engine_loop(scene);

}
