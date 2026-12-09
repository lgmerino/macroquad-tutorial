use macroquad::prelude::*;

const MOVEMENT_SPEED: f32 = 200.0;

struct Ship {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
}

impl Ship {
    fn new(size: f32, speed: f32, x: f32, y: f32) -> Self {
        Self { size, speed, x, y }
    }

    fn collides_with(&self, other: &Self) -> bool {
        self.rect().overlaps(&other.rect())
    }

    fn rect(&self) -> Rect {
        Rect {
            x: self.x - self.size / 2.0,
            y: self.y - self.size / 2.0,
            w: self.size,
            h: self.size,
        }
    }
}

#[macroquad::main("Macroquad tutorial")]
async fn main() {
    rand::srand(miniquad::date::now() as u64);
    
    let mut player = Ship::new(16.0, MOVEMENT_SPEED, screen_width() / 2.0, screen_height() / 2.0);
    let mut enemies: Vec<Ship> = vec![];
    let mut game_over = false;
    
    loop {
        clear_background(BEIGE);
        let delta_time = get_frame_time();
        
        draw_circle(player.x, player.y, player.size, YELLOW);
        spawn_enemies(&mut enemies);
        update_enemies(&delta_time, &mut enemies);
        remove_enemies(&mut enemies);
        draw_enemies(&enemies);

        if game_over{
            draw_game_over();
            restart_game(&mut player, &mut enemies, &mut game_over);
        }
        else{
            move_player_ship(&delta_time, &mut player);
            game_over = is_player_colliding_with_enemy(&player, &enemies);
        }
        
        next_frame().await
    }
}


fn move_player_ship(delta_time: &f32, ship: &mut Ship){
    if is_key_down(KeyCode::Right) {
        ship.x += ship.speed * delta_time;
    }
    if is_key_down(KeyCode::Left) {
        ship.x -= ship.speed * delta_time;
    }
    if is_key_down(KeyCode::Down) {
        ship.y += ship.speed * delta_time;
    }
    if is_key_down(KeyCode::Up) {
        ship.y -= ship.speed * delta_time;
    }
    ship.x = clamp(ship.x, ship.size, screen_width()-ship.size);
    ship.y = clamp(ship.y, ship.size, screen_height()-ship.size);
}

fn update_enemies(delta_time: &f32, enemies: &mut Vec<Ship>) {
    for enemy in enemies.iter_mut() {
        enemy.y += enemy.speed * delta_time;
    }
}

fn spawn_enemies(enemies: &mut Vec<Ship>) {
    if rand::gen_range(0, 99) >= 95 {
        let size = rand::gen_range(16.0, 64.0);
        enemies.push(Ship::new(
            size,
            rand::gen_range(50.0, 150.0),
            rand::gen_range(size / 2.0, screen_width() - size / 2.0),
            -size,
        ));
    }
}

fn draw_enemies(enemies: &Vec<Ship>) {
    for enemy in enemies {
        draw_rectangle(
            enemy.x - enemy.size / 2.0,
            enemy.y - enemy.size / 2.0,
            enemy.size,
            enemy.size,
            GREEN,
        );
    }
}

fn remove_enemies(enemies: &mut Vec<Ship>) {
    enemies.retain(|enemy| enemy.y - enemy.size / 2.0 <= screen_height());
}

fn is_player_colliding_with_enemy(player: &Ship, enemies: &Vec<Ship>) -> bool {
    enemies.iter().any(|enemy| player.collides_with(enemy))
}

fn draw_game_over(){
    let text = "GAME OVER!";
    let subtext = "Press SPACE to restart";
    let text_dimensions = measure_text(text, None, 50, 1.0);
    draw_text(
        text,
        screen_width() / 2.0 - text_dimensions.width / 2.0,
        screen_height() / 2.0,
        50.0,
        RED,
    );
    let subtext_dimensions = measure_text(subtext, None, 30, 1.0);
    draw_text(
        subtext,
        screen_width() / 2.0 - subtext_dimensions.width / 2.0,
        screen_height() / 2.0 + 50.0,
        30.0,
        WHITE,
    );
}

fn restart_game(player: &mut Ship, enemies: &mut Vec<Ship>, game_over: &mut bool) {
    if is_key_pressed(KeyCode::Space) {
        player.x = screen_width() / 2.0;
        player.y = screen_height() / 2.0;
        enemies.clear();
        *game_over = false;
    }
}
