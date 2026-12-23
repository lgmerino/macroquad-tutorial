use macroquad::prelude::*;
use macroquad_particles::{self as particles, ColorCurve, Emitter, EmitterConfig};

const FRAGMENT_SHADER: &str = include_str!("starfield-shader.glsl");

const VERTEX_SHADER: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying float iTime;

uniform mat4 Model;
uniform mat4 Projection;
uniform vec4 _Time;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    iTime = _Time.x;
}
";

const MOVEMENT_SPEED: f32 = 240.0;

enum GameState {
    MainMenu,
    Playing,
    Paused,
    GameOver,
}

trait Collidable {
    fn collides_with(&self, other: &impl Collidable) -> bool{
        self.rect().overlaps(&other.rect())
    }

    fn rect(&self) -> Rect;
}

struct Ship {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
    energy: i16,
    points: u32,
}

struct Bullet {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
    damage: i16,
    collisions: u8,
}

impl Ship {
    fn new(size: f32, speed: f32, x: f32, y: f32, energy: i16, points: u32) -> Self {
        Self { size, speed, x, y, energy, points }
    }
}

impl Collidable for Ship {
    fn rect(&self) -> Rect {
        Rect {
            x: self.x - self.size / 2.0,
            y: self.y - self.size / 2.0,
            w: self.size,
            h: self.size,
        }
    }
}

impl Collidable for Bullet {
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
    
    let mut player = Ship::new(
        16.0, 
        MOVEMENT_SPEED, 
        screen_width() / 2.0, 
        screen_height() / 2.0,
        100,
    0);
    let mut enemies: Vec<Ship> = vec![];
    let mut player_bullets: Vec<Bullet> = vec![];
    let mut game_state = GameState::MainMenu;
    let mut score: u32 = 0;
    let mut explosions: Vec<(Emitter, Vec2)> = vec![];

    let mut direction_modifier: f32 = 0.0;
    let render_target = render_target(320, 150);
    render_target.texture.set_filter(FilterMode::Nearest);
    let material = load_material(
        ShaderSource::Glsl {
            vertex: VERTEX_SHADER,
            fragment: FRAGMENT_SHADER,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("iResolution", UniformType::Float2),
                UniformDesc::new("direction_modifier", UniformType::Float1),
            ],
            ..Default::default()
        },
    )
    .unwrap();

    loop {
        clear_background(BLACK);
        material.set_uniform("iResolution", (screen_width(), screen_height()));
        material.set_uniform("direction_modifier", direction_modifier);
        gl_use_material(&material);
        draw_texture_ex(
            &render_target.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );
        gl_use_default_material();
        match game_state {
            GameState::MainMenu => {
                exit_game();
                restart_game(&mut player, &mut enemies, &mut player_bullets, &mut game_state, &mut score, &mut explosions);
                display_start_game_message();
            }
            GameState::Playing => {
                let delta_time = get_frame_time();
        
                draw_circle(player.x, player.y, player.size, YELLOW);
                spawn_enemies(&mut enemies);
                update_enemies(&delta_time, &mut enemies);
                spawn_player_bullets(&player, &mut player_bullets);
                update_player_bullets(&delta_time, &mut player_bullets);
                collide_player_bullets(&mut player_bullets, &mut enemies, &mut score, &mut explosions);
                draw_player_bullets(&player_bullets);
                remove_enemies(&mut enemies);
                draw_enemies(&enemies);
                display_score(&score);
                pause_game(&mut game_state);
                move_player_ship(&delta_time, &mut player, &mut direction_modifier);
                remove_explosions(&mut explosions);
                draw_explosions(&mut explosions);
                if is_game_over(&player, &enemies){
                    game_state = GameState::GameOver;
                }                
            }
            GameState::Paused => {
                draw_circle(player.x, player.y, player.size, YELLOW);
                draw_player_bullets(&player_bullets);
                draw_enemies(&enemies);
                display_score(&score);
                resume_game(&mut game_state);
                
            }
            GameState::GameOver => {
                draw_game_over();
                restart_game(&mut player, &mut enemies, &mut player_bullets, &mut game_state, &mut score, &mut explosions);
            }
        }
        
        next_frame().await
    }
}


fn move_player_ship(delta_time: &f32, ship: &mut Ship, direction_modifier: &mut f32){
    if is_key_down(KeyCode::Right) {
        ship.x += ship.speed * delta_time;
        *direction_modifier += 0.05 * delta_time;
    }
    if is_key_down(KeyCode::Left) {
        ship.x -= ship.speed * delta_time;
        *direction_modifier -= 0.05 * delta_time;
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

    enemies.retain(|enemy| enemy.y - enemy.size / 2.0 <= screen_height() && enemy.energy > 0);
}

fn spawn_enemies(enemies: &mut Vec<Ship>) {
    if rand::gen_range(0, 99) >= 95 {
        let size = rand::gen_range(16.0, 64.0);
        enemies.push(Ship::new(
            size,
            rand::gen_range(50.0, 150.0),
            rand::gen_range(size / 2.0, screen_width() - size / 2.0),
            -size,
            1,
            100,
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

fn exit_game() {
    if is_key_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}

fn restart_game(
    player: &mut Ship,
    enemies: &mut Vec<Ship>,
    player_bullets: &mut Vec<Bullet>,
    game_state: &mut GameState,
    score: &mut u32,
    explosions: &mut Vec<(Emitter, Vec2)>,
) {
    if is_key_pressed(KeyCode::Space) {
        player.x = screen_width() / 2.0;
        player.y = screen_height() / 2.0;
        enemies.clear();
        player_bullets.clear();
        explosions.clear();
        *score = 0;
        *game_state = GameState::Playing;
    }
}

fn pause_game(game_state: &mut GameState) {
    if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
        *game_state = GameState::Paused;
    }
}

fn display_start_game_message() {
    let text = "Press SPACE to start";
    let text_dimensions = measure_text(text, None, 50, 1.0);
    draw_text(
        text,
        screen_width() / 2.0 - text_dimensions.width / 2.0,
        screen_height() / 2.0,
        50.0,
        WHITE,
    );
}

fn spawn_player_bullets(player: &Ship, bullets: &mut Vec<Bullet>) {
    if is_key_pressed(KeyCode::Space) {
        bullets.push(Bullet {
            x: player.x,
            y: player.y,
            speed: player.speed * 2.0,
            size: 5.0,
            damage: 30,
            collisions: 1,
        });
    }
}

fn update_player_bullets(delta_time: &f32, bullets: &mut Vec<Bullet>) {
    for bullet in bullets.iter_mut() {
        bullet.y -= bullet.speed * delta_time;
    }
    bullets.retain(|bullet| bullet.y + bullet.size / 2.0 >= 0.0 && bullet.collisions > 0);
}

fn collide_player_bullets(bullets: &mut Vec<Bullet>, enemies: &mut Vec<Ship>, score: &mut u32, explosions: &mut Vec<(Emitter, Vec2)>) {
    for bullet in bullets.iter_mut() {
        for enemy in enemies.iter_mut() {
            if enemy.collides_with(bullet) {
                bullet.collisions -= 1;
                enemy.energy -= bullet.damage;
                *score += enemy.points;
                explosions.push((
                    Emitter::new(EmitterConfig {
                        amount: enemy.size.round() as u32 * 2,
                        ..particle_explosion()
                    }),
                    vec2(enemy.x, enemy.y),
                ));
            }
        }
    }
}

fn draw_player_bullets(bullets: &Vec<Bullet>) {
    for bullet in bullets {
        draw_circle(bullet.x, bullet.y, bullet.size, YELLOW);
    }
}

fn display_score(score: &u32) {
    let text = format!("Score: {}", score);
    let text_dimensions = measure_text(&text, None, 25, 1.0);
    draw_text(
        &text,
        screen_width() - text_dimensions.width - 10.0,
        35.0,
        25.0,
        WHITE,
    );
}

fn is_game_over(player: &Ship, enemies: &Vec<Ship>) -> bool {
    is_player_colliding_with_enemy(&player, &enemies)
}

fn resume_game(game_state: &mut GameState) {
    if is_key_pressed(KeyCode::Space) {
        *game_state = GameState::Playing;
    }
    let text = "Paused";
    let text_dimensions = measure_text(text, None, 50, 1.0);
    draw_text(
        text,
        screen_width() / 2.0 - text_dimensions.width / 2.0,
        screen_height() / 2.0,
        50.0,
        WHITE,
    );
    let text = "Press SPACE to resume";
    let text_dimensions = measure_text(text, None, 30, 1.0);
    draw_text(
        text,
        screen_width() / 2.0 - text_dimensions.width / 2.0,
        screen_height() / 2.0 + 40.0,
        30.0,
        WHITE,
    );
}

fn particle_explosion() -> particles::EmitterConfig {
    particles::EmitterConfig {
        local_coords: false,
        one_shot: true,
        emitting: true,
        lifetime: 0.7,
        lifetime_randomness: 0.3,
        explosiveness: 0.65,
        initial_direction_spread: 2.0 * std::f32::consts::PI,
        initial_velocity: 300.0,
        initial_velocity_randomness: 0.8,
        size: 3.0,
        size_randomness: 0.3,
        colors_curve: ColorCurve {
            start: RED,
            mid: ORANGE,
            end: RED,
        },
        ..Default::default()
    }
}

fn remove_explosions(explosions: &mut Vec<(Emitter, Vec2)>) {
    explosions.retain(|(explosion, _)| explosion.config.emitting);
}

fn draw_explosions(explosions: &mut Vec<(Emitter, Vec2)>) {
    for (explosion, coords) in explosions.iter_mut() {
        explosion.draw(*coords);
    }
}