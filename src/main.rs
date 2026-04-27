
mod structure;
mod engine;
mod ui;
mod systems;

use crate::structure::Scene;
use crate::structure::Character;

use crate::ui::genenrate_world;
use crate::engine::engine_loop;
use crate::systems::{check_collision, Vector2d};

fn main() {
    let mut character = Character::new(1,Vector2d::new(10f32,0f32),10f32,10f32,Vector2d::new(0f32,0f32),true);

    let mut scene = Scene::new(character);
    /*
    scene.add_block(Vector2d::new(5f32,4f32),2f32,2f32,true);

    let mut character2 = Character::new(1,Vector2d::new(30.0, 10.0),10.0, 20.0, Vector2d::new(-10.0, 0.0) ,true);

    let mut scene2 = Scene::new(character2);

    scene2.add_block(Vector2d::new(10f32,10f32),10f32,10f32,true);

    let a=check_collision(&mut scene2).0;
    println!("{}", a);*/

    engine_loop(scene);

}
