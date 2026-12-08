use macroquad::prelude::*;

const MOVEMENT_SPEED: f32 = 200.0;
const PLAYER_RADIUS: f32 = 16.0;

#[macroquad::main("Macroquad tutorial")]
async fn main() {
    let mut x = screen_width() / 2.0;
    let mut y = screen_height() / 2.0;

    loop {
        clear_background(BEIGE);
        let delta_time = get_frame_time();
        move_player_ship(&delta_time, &mut x, &mut y);
        draw_circle(x, y, PLAYER_RADIUS, YELLOW);
        next_frame().await
    }
}

fn move_player_ship(delta_time: &f32, x: &mut f32, y: &mut f32){
    if is_key_down(KeyCode::Right) {
        *x += MOVEMENT_SPEED * delta_time;
    }
    if is_key_down(KeyCode::Left) {
        *x -= MOVEMENT_SPEED * delta_time;
    }
    if is_key_down(KeyCode::Down) {
        *y += MOVEMENT_SPEED * delta_time;
    }
    if is_key_down(KeyCode::Up) {
        *y -= MOVEMENT_SPEED * delta_time;
    }
    *x = clamp(*x, PLAYER_RADIUS, screen_width()-PLAYER_RADIUS);
    *y = clamp(*y, PLAYER_RADIUS, screen_height()-PLAYER_RADIUS);
}
