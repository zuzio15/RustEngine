use crate::structure::World;
use crate::ui::genenrate_world;

pub fn game_loop(world: World){
    while true{
       genenrate_world(&world);

    }
}



