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
}

#[macroquad::main("Macroquad tutorial")]
async fn main() {
    let mut player = Ship::new(16.0, MOVEMENT_SPEED, screen_width() / 2.0, screen_height() / 2.0);
    loop {
        clear_background(BEIGE);
        let delta_time = get_frame_time();
        move_player_ship(&delta_time, &mut player);
        draw_circle(player.x, player.y, player.size, YELLOW);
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
