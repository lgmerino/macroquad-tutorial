use macroquad::prelude::*;

#[macroquad::main("Macroquad tutorial")]
async fn main() {
    loop {
        clear_background(BEIGE);
        next_frame().await
    }
}