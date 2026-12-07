use macroquad::prelude::*;

#[macroquad::main("Macroquad tutorial")]
async fn main() {
    let mut x = screen_width() / 2.0;
    let mut y = screen_height() / 2.0;

    loop {
        clear_background(BEIGE);
        move_player_ship(&mut x, &mut y);
        draw_circle(x, y, 16.0, YELLOW);
        next_frame().await
    }
}

fn move_player_ship(x: &mut f32, y: &mut f32){
    if is_key_down(KeyCode::Right) {
        *x += 1.0;
    }
    if is_key_down(KeyCode::Left) {
        *x -= 1.0;
    }
    if is_key_down(KeyCode::Down) {
        *y += 1.0;
    }
    if is_key_down(KeyCode::Up) {
        *y -= 1.0;
    }
}