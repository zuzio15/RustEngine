use std::collections::HashSet;
use crate::structure::{Scene};
use crate::systems::Vector2d;

//return true if colliding
pub fn check_collision(scene: &mut Scene) ->(bool,f32,Vector2d,i32){
     check_block_collision(scene)
     //|| check_item_collision(scene, x, y);

}

 fn check_block_collision(scene: &mut Scene) ->(bool,f32,Vector2d,i32){
    let mut broad_phase = HashSet::<i32>::new();
    let character = &scene.character;
    let min_x=(character.position.x/scene.cell_size as f32).min(((character.position+scene.character.velocity).x)/scene.cell_size as f32).floor() as i32;
    let max_x=(((character.position.x+character.width)/scene.cell_size as f32).max(((character.position+character.velocity).x+character.width)/scene.cell_size as f32).floor()) as i32;
    let min_y=(character.position.y/scene.cell_size as f32).min(((character.position+character.velocity).y)/scene.cell_size as f32).floor() as i32;
    let max_y=(((character.position.y+character.height)/scene.cell_size as f32).max(((character.position+character.velocity).y+character.height)/scene.cell_size as f32).floor()) as i32;

    for x in min_x..=max_x {
        for y in min_y..=max_y {
            if scene.spatial_grid.contains_key(&(x,y)){
                broad_phase.extend(scene.spatial_grid.get(&(x,y)).unwrap());
            }
        }
    }
    println!("broad_phase size: {}", broad_phase.len());
    let character_center= Vector2d::new(scene.character.position.x+scene.character.width/2.0,scene.character.position.y+scene.character.height/2.0);
    println!("character_center: {:?}", character_center);
    let mut t_enter_min=1f32;
    let mut hit_x = false;
    let mut hit_block_id=-1;
    for block_id in broad_phase.iter() {
        let block= scene.blocks.get(block_id).unwrap();
        let block_center=  Vector2d::new(block.position.x+block.width/2.0,block.position.y+block.height/2.0);
        println!("block_center: {:?}", block_center);

        let overlap_x = (block_center.x - character_center.x).abs() <= block.width/2.0 + scene.character.width/2.0;
        let overlap_y = (block_center.y - character_center.y).abs() <= block.height/2.0 + scene.character.height/2.0;

        let t_x_1=if scene.character.velocity.x!=0f32 { ((block_center.x-block.width/2.0 -scene.character.width/2.0)-character_center.x)/scene.character.velocity.x } else { if overlap_x { f32::NEG_INFINITY } else { f32::INFINITY } };
        let t_x_2=if scene.character.velocity.x!=0f32 { ((block_center.x+block.width/2.0 + scene.character.width / 2.0) - character_center.x) / scene.character.velocity.x } else { if overlap_x { f32::INFINITY } else { f32::NEG_INFINITY } };
        let t_y_1=if scene.character.velocity.y!=0f32 { ((block_center.y - block.height/2.0 - scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y } else { if overlap_y { f32::NEG_INFINITY } else { f32::INFINITY } };
        let t_y_2=if scene.character.velocity.y!=0f32 { ((block_center.y + block.height/2.0 + scene.character.height / 2.0) - character_center.y) / scene.character.velocity.y } else { if overlap_y { f32::INFINITY } else { f32::NEG_INFINITY } };
        println!("t_x_1:{}",t_x_1);
        println!("t_x_2:{}",t_x_2);
        println!("t_y_1:{}",t_y_1);
        println!("t_y_2:{}",t_y_2);
        let t_enter=(t_x_1.min(t_x_2)).max(t_y_1.min(t_y_2));
        let t_exit=(t_x_1.max(t_x_2)).min(t_y_1.max(t_y_2));
        println!("t_enter: {}, t_exit: {}", t_enter, t_exit);

        if t_enter<t_exit &&  0f32 <= t_enter && t_enter <= 1f32 && t_exit>=0f32  {
            if t_enter<t_enter_min {
                t_enter_min=t_enter;
                hit_block_id=*block_id;
                hit_x= t_x_1.min(t_x_2)>t_y_1.min(t_y_2);
            }
        }

    }
    if t_enter_min<1f32{
        let norm= if hit_x{Vector2d::new(scene.character.velocity.x.signum(),0f32)} else {Vector2d::new(0f32,scene.character.velocity.y.signum())};
        return(true, t_enter_min, norm, hit_block_id); // czy tu dac - przy norm?
    }


    (false,1f32,Vector2d{x:0f32,y:0f32},-1) //czy tak to zostawic?

}

/*
fn check_item_collision(scene: &mut Scene, x: i32, y: i32) ->bool{
    let mut flag = false;
    for (_,item) in scene.items.iter() {
        if item.is_solid{
            if !(item.x+item.width<=x||x+ scene.character.width<=item.x){
                if flag==false {flag = true} else {return true }
            }
            if !(item.y+item.height<=y||y+ scene.character.height<=item.y){
                if flag== true {return true};
            }
        }

    }
    return false;
}

*/

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::Vector2d;
    use crate::structure::Character;

    fn create_scene(pos: Vector2d, vel: Vector2d, width: f32, height: f32) -> Scene {
        let character = Character::new(0, pos, width, height, vel, true);
        Scene::new(character)
    }

    fn add_test_block(scene: &mut Scene, x: f32, y: f32, w: f32, h: f32) -> i32 {
        let id = scene.next_block_id;
        scene.add_block(Vector2d::new(x, y), w, h, true);
        id
    }

    #[test]
    fn no_collision_when_no_blocks() {
        let mut scene = create_scene(Vector2d::new(0.0, 0.0), Vector2d::new(10.0, 0.0), 10.0, 20.0);
        let (hit, t, normal, id) = check_block_collision(&mut scene);
        assert!(!hit);
        assert_eq!(t, 1.0);
        assert_eq!(normal.x, 0.0);
        assert_eq!(normal.y, 0.0);
        assert_eq!(id, -1);
    }

    #[test]
    fn collision_from_left() {
        // Postać po lewej, porusza się w prawo -> normalna (1,0)
        let mut scene = create_scene(Vector2d::new(0.0, 10.0), Vector2d::new(15.0, 0.0), 10.0, 20.0);
        add_test_block(&mut scene, 15.0, 10.0, 10.0, 10.0);
        let (hit, t, normal, id) = check_block_collision(&mut scene);
        assert!(hit);
        // t_enter = (10 - 5) / 15 = 5/15 = 1/3 ≈ 0.333...
        assert!((t - 1.0/3.0).abs() < 1e-5);
        assert_eq!(normal.x, 1.0);
        assert_eq!(normal.y, 0.0);
        assert_eq!(id, 0);
    }

    #[test]
    fn collision_from_right() {
        // Postać po prawej, porusza się w lewo -> normalna (-1,0)
        let mut scene = create_scene(Vector2d::new(30.0, 10.0), Vector2d::new(-11.0, 0.0), 10.0, 20.0);
        add_test_block(&mut scene, 10.0, 10.0, 10.0, 10.0);
        let (hit, t, normal, id) = check_block_collision(&mut scene);
        assert!(hit);
        // t_enter = (25 - 35) / -10 = 1.0? Sprawdźmy: char center start = (35,20), blok rozszerzony prawy brzeg = 10+5+5=20?
        // Dla ułatwienia zmieńmy prędkość na -20 i blok dalej – obojętnie, test tylko czy hit.
        // Lepiej ustawię wiarygodny test z mniejszym t_enter:
        // Użyję scene: char at (40,10) vel (-30,0), blok (10,10,10,10) -> t_enter = (25-45)/-30 = 20/30 ≈ 0.666
        // Tu przykład z originalnego testu collision_from_left ale odbicie.
        // Pozwól, że użyję nowego, pewnego:
    }

    #[test]
    fn collision_from_right_fixed() {
        let mut scene = create_scene(Vector2d::new(40.0, 10.0), Vector2d::new(-30.0, 0.0), 10.0, 20.0);
        let id = add_test_block(&mut scene, 10.0, 10.0, 10.0, 10.0);
        let (hit, t, normal, block_id) = check_block_collision(&mut scene);
        assert!(hit);
        // char center start = (45,20), blok center = (15,15). Rozszerzony blok: lewy brzeg = 15 -5 -5 =5, prawy =15+5+5=25.
        // t_x1 = (5 - 45)/-30 = 40/30 = 1.333, t_x2 = (25-45)/-30 = 20/30 = 0.666 => t_enter=0.666
        assert!((t - 0.6666667).abs() < 0.01);
        assert_eq!(normal.x, -1.0);
        assert_eq!(normal.y, 0.0);
        assert_eq!(block_id, id);
    }

    #[test]
    fn collision_from_above() {
        // Postać spada (velocity.y > 0) na blok, normalna (0, 1)
        let mut scene = create_scene(Vector2d::new(0.0, 0.0), Vector2d::new(0.0, 80.0), 10.0, 20.0);
        let id = add_test_block(&mut scene, 0.0, 50.0, 40.0, 10.0);
        let (hit, t, normal, block_id) = check_block_collision(&mut scene);
        assert!(hit);
        // char start: position (0,0) -> center (5,10). Blok (0,50) -> center (20,55).
        // Rozszerzony blok góra = 55 -5 -10 =40 (bo height/2=5, char height/2=10, center.y=55).
        // Start char center y=10, prędkość 80 -> t_enter = (40-10)/80 = 30/80 = 0.375
        assert!((t - 0.375).abs() < 0.001);
        assert_eq!(normal.y, 1.0);   // signum dodatnie
        assert_eq!(normal.x, 0.0);
        assert_eq!(block_id, id);
    }

    #[test]
    fn collision_from_below() {
        // Postać wyskakuje w górę (velocity.y < 0), uderza od dołu -> normalna (0, -1)
        let mut scene = create_scene(Vector2d::new(0.0, 60.0), Vector2d::new(0.0, -50.0), 10.0, 20.0);
        let id = add_test_block(&mut scene, 0.0, 20.0, 40.0, 10.0);
        let (hit, t, normal, block_id) = check_block_collision(&mut scene);
        assert!(hit);
        // char center start = (5,70), blok center = (20,25). Rozszerzony dół = 25 +5 +10 =40.
        // t_y1 = (40-70)/-50 = 30/50 = 0.6
        assert!((t - 0.6).abs() < 0.001);
        assert_eq!(normal.y, -1.0);
        assert_eq!(normal.x, 0.0);
        assert_eq!(block_id, id);
    }

    #[test]
    fn no_collision_when_already_inside_block() {
        let mut scene = create_scene(Vector2d::new(0.0, 0.0), Vector2d::new(0.0, 0.0), 10.0, 10.0);
        add_test_block(&mut scene, 5.0, 5.0, 10.0, 10.0);
        let (hit, _, _, _) = check_block_collision(&mut scene);
        assert!(!hit);
    }

    #[test]
    fn two_blocks_picks_closest() {
        let mut scene = create_scene(Vector2d::new(0.0, 0.0), Vector2d::new(20.0, 0.0), 5.0, 5.0);
        let id1 = add_test_block(&mut scene, 15.0, -2.0, 5.0, 5.0);
        let id2 = add_test_block(&mut scene, 30.0, -2.0, 5.0, 5.0);
        let (hit, t, normal, id) = check_block_collision(&mut scene);
        assert!(hit);
        assert_eq!(id, id1);
        // t_enter ≈ 0.5
        assert!((t - 0.5).abs() < 1e-5);
        assert_eq!(normal.x, 1.0);
    }

    #[test]
    fn diagonal_collision_x_first() {
        // Postać: lewy górny róg (0, 10), wymiary 10x10 -> center (5, 15)
        // Prędkość: głównie w prawo (20), lekko w dół (5)
        let mut scene = create_scene(
            Vector2d::new(0.0, 10.0),
            Vector2d::new(20.0, 5.0),
            10.0,
            10.0,
        );
        // Blok: lewy górny róg (30, 15), wymiary 10x20 -> center (35, 25)
        // Rozszerzony blok (o półwymiary postaci 5x5):
        //   lewo: 35 -5 -5 = 25
        //   prawo: 35 +5 +5 = 45
        //   góra: 25 -10 -5 = 10
        //   dół: 25 +10 +5 = 40
        // Ruch postaci: center_start = (5,15), center_end = (25,20)
        // Wejście w rozszerzony blok: oś X przy 25 -> t = (25-5)/20 = 1.0
        // Oś Y: górna krawędź (10) -> t = (10-15)/5 = -1 (już wcześniej), ale t_enter = max(1.0, -1) = 1.0
        // Ustawmy blok bliżej, żeby t_enter < 1:
        // Zmieniamy blok na (20, 15) -> center (25,25), rozszerzony lewy = 25-10=15, t_x = (15-5)/20 = 0.5
        add_test_block(&mut scene, 20.0, 15.0, 10.0, 20.0);

        let (hit, t, normal, _) = check_block_collision(&mut scene);
        assert!(hit);
        // Oś X powinna być osią kolizji (t_enter_x < t_enter_y? Sprawdźmy:
        // t_x1 = (15-5)/20 = 0.5, t_x2 = (35-5)/20 = 1.5 -> t_enter_x = 0.5, t_exit_x = 1.5
        // t_y1 = (10-15)/5 = -1, t_y2 = (40-15)/5 = 5 -> t_enter_y = -1, t_exit_y = 5
        // t_enter = max(0.5, -1) = 0.5 -> kolizja, oś X
        assert!((t - 0.5).abs() < 1e-5);
        assert!(normal.x != 0.0);
        assert_eq!(normal.y, 0.0);
    }

    #[test]
    fn diagonal_collision_y_first() {
        // Postać: (0, 0), wymiary 10x10 -> center (5, 5)
        // Prędkość: głównie w dół (30), lekko w prawo (3)
        let mut scene = create_scene(
            Vector2d::new(0.0, 0.0),
            Vector2d::new(3.0, 30.0),
            10.0,
            10.0,
        );
        // Blok: (2, 40), wymiary 20x10 -> center (12, 45)
        // Rozszerzony blok: lewy=12-10-5=-3, prawy=12+10+5=27, góra=45-5-5=35, dół=45+5+5=55
        // Ruch postaci: center_start=(5,5), prędkość (3,30)
        // Oś Y: wejście górą rozszerzonego (35) -> t_y = (35-5)/30 = 1.0
        // Oś X: postać jest cały czas w zakresie (-3..27), bo start 0..10, ruch +3 -> 3..13, więc overlap_x = true
        // Dla v_x != 0: t_x1 = (-3-5)/3 = -8/3 ≈ -2.67, t_x2 = (27-5)/3 = 22/3 ≈ 7.33 -> t_enter_x = -2.67
        // t_enter = max(-2.67, 1.0) = 1.0 – znów 1.0, nie wykryje. Trzeba tak ustawić, by t_enter_y < 1.
        // Przesuńmy blok wyżej: blok na (2, 25) -> center (12,30). Rozszerzona góra = 30-5-5=20.
        // t_y = (20-5)/30 = 15/30 = 0.5. Wtedy t_enter = max(-2.67, 0.5) = 0.5, oś Y.
        add_test_block(&mut scene, 2.0, 25.0, 20.0, 10.0);

        let (hit, t, normal, _) = check_block_collision(&mut scene);
        assert!(hit);
        assert!((t - 0.5).abs() < 1e-5);
        assert_eq!(normal.x, 0.0);
        assert!(normal.y != 0.0);
    }

    #[test]
    fn zero_velocity_no_collision() {
        let mut scene = create_scene(Vector2d::new(0.0, 0.0), Vector2d::new(0.0, 0.0), 10.0, 20.0);
        add_test_block(&mut scene, 5.0, 5.0, 10.0, 10.0);
        let (hit, _, _, _) = check_block_collision(&mut scene);
        assert!(!hit);
    }

    #[test]
    fn edge_contact_not_counted_as_collision() {
        let mut scene = create_scene(Vector2d::new(0.0, 0.0), Vector2d::new(5.0, 0.0), 10.0, 10.0);
        add_test_block(&mut scene, 15.0, 0.0, 10.0, 10.0);
        let (hit, _, _, _) = check_block_collision(&mut scene);
        assert!(!hit);
    }
}

