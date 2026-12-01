//! Breakout - Rust + macroquad
//!
//! Kontrol : Kiri/Kanan (A/D)  gerakkan paddle
//!           SPASI             luncurkan bola
//!           P                 jeda
//!           ENTER / SPASI     main lagi setelah game over
//!           ESC               keluar

use macroquad::prelude::*;

// ---------- Konstanta ----------

const SCREEN_W: f32 = 800.0;
const SCREEN_H: f32 = 600.0;
const HUD_H: f32 = 40.0;

const PADDLE_W: f32 = 110.0;
const PADDLE_H: f32 = 14.0;
const PADDLE_Y: f32 = SCREEN_H - 40.0;
const PADDLE_SPEED: f32 = 560.0;

const BALL_R: f32 = 8.0;
const MAX_BOUNCE_ANGLE: f32 = 1.05; // sekitar 60 derajat (dalam radian)

const BRICK_COLS: usize = 10;
const BRICK_W: f32 = 70.0;
const BRICK_H: f32 = 24.0;
const BRICK_GAP: f32 = 6.0;
const BRICKS_TOP: f32 = HUD_H + 40.0;

const START_LIVES: i32 = 3;

const ROW_COLORS: [Color; 8] = [RED, ORANGE, GOLD, YELLOW, GREEN, SKYBLUE, BLUE, PURPLE];

// ---------- Tipe data ----------

#[derive(Clone, Copy, PartialEq)]
enum State {
    Ready,    // bola menempel di paddle, menunggu diluncurkan
    Playing,
    GameOver,
}

struct Brick {
    rect: Rect,
    color: Color,
    points: u32,
    alive: bool,
}

struct Game {
    paddle: Rect,
    ball_pos: Vec2,
    ball_vel: Vec2,
    bricks: Vec<Brick>,
    score: u32,
    best: u32,
    lives: i32,
    level: u32,
    state: State,
}

// ---------- Fungsi bantu ----------

/// Tabrakan lingkaran dengan persegi panjang.
/// Mengembalikan (normal, kedalaman tembus) jika bertabrakan.
fn circle_rect(pos: Vec2, r: f32, rect: &Rect) -> Option<(Vec2, f32)> {
    let closest = vec2(
        pos.x.clamp(rect.x, rect.x + rect.w),
        pos.y.clamp(rect.y, rect.y + rect.h),
    );
    let diff = pos - closest;
    let dist = diff.length();

    if dist >= r {
        return None;
    }
    if dist > 1e-4 {
        Some((diff / dist, r - dist))
    } else {
        // pusat bola persis di dalam persegi panjang
        let n = (pos - rect.center()).normalize_or_zero();
        let n = if n == Vec2::ZERO { vec2(0.0, -1.0) } else { n };
        Some((n, r))
    }
}

fn draw_centered(text: &str, y: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (SCREEN_W - dims.width) / 2.0, y, size, color);
}

fn build_bricks(level: u32) -> Vec<Brick> {
    let rows = ((4 + level) as usize).min(8);
    let total_w = BRICK_COLS as f32 * BRICK_W + (BRICK_COLS as f32 - 1.0) * BRICK_GAP;
    let left = (SCREEN_W - total_w) / 2.0;

    let mut bricks = Vec::with_capacity(rows * BRICK_COLS);
    for row in 0..rows {
        for col in 0..BRICK_COLS {
            bricks.push(Brick {
                rect: Rect::new(
                    left + col as f32 * (BRICK_W + BRICK_GAP),
                    BRICKS_TOP + row as f32 * (BRICK_H + BRICK_GAP),
                    BRICK_W,
                    BRICK_H,
                ),
                color: ROW_COLORS[row],
                points: (rows - row) as u32 * 10, // baris atas bernilai lebih tinggi
                alive: true,
            });
        }
    }
    bricks
}

// ---------- Logika game ----------

impl Game {
    fn new(best: u32) -> Self {
        let mut game = Game {
            paddle: Rect::new((SCREEN_W - PADDLE_W) / 2.0, PADDLE_Y, PADDLE_W, PADDLE_H),
            ball_pos: Vec2::ZERO,
            ball_vel: Vec2::ZERO,
            bricks: build_bricks(1),
            score: 0,
            best,
            lives: START_LIVES,
            level: 1,
            state: State::Ready,
        };
        game.stick_ball();
        game
    }

    /// Makin tinggi level, makin cepat bola.
    fn ball_speed(&self) -> f32 {
        (340.0 + (self.level - 1) as f32 * 35.0).min(650.0)
    }

    fn stick_ball(&mut self) {
        self.ball_pos = vec2(
            self.paddle.x + self.paddle.w / 2.0,
            self.paddle.y - BALL_R - 1.0,
        );
        self.ball_vel = Vec2::ZERO;
    }

    fn update(&mut self, dt: f32) {
        let dt = dt.min(1.0 / 30.0);

        // gerakkan paddle
        let mut dir = 0.0;
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            dir -= 1.0;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            dir += 1.0;
        }
        self.paddle.x =
            (self.paddle.x + dir * PADDLE_SPEED * dt).clamp(0.0, SCREEN_W - self.paddle.w);

        match self.state {
            State::Ready => {
                self.stick_ball();
                if is_key_pressed(KeyCode::Space) {
                    let angle = rand::gen_range(-0.35f32, 0.35f32);
                    self.ball_vel = vec2(angle.sin(), -angle.cos()) * self.ball_speed();
                    self.state = State::Playing;
                }
            }
            State::Playing => self.step_ball(dt),
            State::GameOver => {}
        }
    }

    fn step_ball(&mut self, dt: f32) {
        let speed = self.ball_speed();
        self.ball_pos += self.ball_vel * dt;

        // dinding kiri, kanan, dan atas
        if self.ball_pos.x < BALL_R {
            self.ball_pos.x = BALL_R;
            self.ball_vel.x = self.ball_vel.x.abs();
        }
        if self.ball_pos.x > SCREEN_W - BALL_R {
            self.ball_pos.x = SCREEN_W - BALL_R;
            self.ball_vel.x = -self.ball_vel.x.abs();
        }
        if self.ball_pos.y < HUD_H + BALL_R {
            self.ball_pos.y = HUD_H + BALL_R;
            self.ball_vel.y = self.ball_vel.y.abs();
        }

        // paddle: arah pantulan ditentukan posisi bola mengenai paddle
        if self.ball_vel.y > 0.0
            && self.ball_pos.y < self.paddle.y + self.paddle.h * 0.5
            && circle_rect(self.ball_pos, BALL_R, &self.paddle).is_some()
        {
            let half = self.paddle.w / 2.0;
            let offset = ((self.ball_pos.x - (self.paddle.x + half)) / half).clamp(-1.0, 1.0);
            let angle = offset * MAX_BOUNCE_ANGLE;
            self.ball_vel = vec2(angle.sin(), -angle.cos()) * speed;
            self.ball_pos.y = self.paddle.y - BALL_R;
        }

        // balok (maksimal satu per frame supaya pantulan tidak ganda)
        for brick in self.bricks.iter_mut().filter(|b| b.alive) {
            if let Some((normal, depth)) = circle_rect(self.ball_pos, BALL_R, &brick.rect) {
                brick.alive = false;
                self.score += brick.points;
                self.best = self.best.max(self.score);
                self.ball_pos += normal * depth;
                let along = self.ball_vel.dot(normal);
                if along < 0.0 {
                    self.ball_vel -= 2.0 * along * normal;
                }
                break;
            }
        }

        // jaga kecepatan tetap dan sudut tidak terlalu datar
        self.ball_vel = self.ball_vel.normalize_or_zero() * speed;
        if self.ball_vel.y.abs() < speed * 0.2 {
            let sign = if self.ball_vel.y < 0.0 { -1.0 } else { 1.0 };
            self.ball_vel.y = speed * 0.2 * sign;
            self.ball_vel = self.ball_vel.normalize() * speed;
        }

        // bola jatuh
        if self.ball_pos.y > SCREEN_H + BALL_R {
            self.lives -= 1;
            if self.lives <= 0 {
                self.state = State::GameOver;
            } else {
                self.state = State::Ready;
                self.stick_ball();
            }
            return;
        }

        // semua balok habis -> level berikutnya
        if self.bricks.iter().all(|b| !b.alive) {
            self.level += 1;
            self.bricks = build_bricks(self.level);
            self.state = State::Ready;
            self.stick_ball();
        }
    }

    // ---------- Gambar ----------

    fn draw(&self, paused: bool) {
        clear_background(Color::new(0.07, 0.08, 0.10, 1.0));

        // balok
        for brick in self.bricks.iter().filter(|b| b.alive) {
            let r = brick.rect;
            draw_rectangle(r.x, r.y, r.w, r.h, brick.color);
            draw_rectangle(r.x, r.y, r.w, 4.0, Color::new(1.0, 1.0, 1.0, 0.25));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.0, 0.0, 0.0, 0.35));
        }

        // paddle dan bola
        draw_rectangle(self.paddle.x, self.paddle.y, self.paddle.w, self.paddle.h, LIGHTGRAY);
        draw_rectangle(self.paddle.x, self.paddle.y, self.paddle.w, 4.0, WHITE);
        draw_circle(self.ball_pos.x, self.ball_pos.y, BALL_R, WHITE);

        // HUD
        draw_rectangle(0.0, 0.0, SCREEN_W, HUD_H, Color::new(0.12, 0.14, 0.18, 1.0));
        draw_text(&format!("Skor: {}", self.score), 16.0, 27.0, 26.0, WHITE);
        draw_centered(
            &format!("Level {}   Terbaik {}", self.level, self.best),
            27.0,
            22.0,
            GOLD,
        );
        for i in 0..self.lives.max(0) {
            draw_circle(SCREEN_W - 24.0 - i as f32 * 26.0, HUD_H / 2.0, 8.0, RED);
        }

        // pesan
        if self.state == State::Ready {
            draw_centered("Tekan SPASI untuk meluncurkan bola", SCREEN_H * 0.62, 28.0, LIGHTGRAY);
        }

        if self.state == State::GameOver || paused {
            draw_rectangle(0.0, 0.0, SCREEN_W, SCREEN_H, Color::new(0.0, 0.0, 0.0, 0.65));
            if self.state == State::GameOver {
                draw_centered("GAME OVER", SCREEN_H / 2.0 - 20.0, 64.0, WHITE);
                draw_centered(
                    &format!("Skor akhir: {}", self.score),
                    SCREEN_H / 2.0 + 25.0,
                    28.0,
                    GOLD,
                );
                draw_centered(
                    "Tekan ENTER untuk main lagi",
                    SCREEN_H / 2.0 + 65.0,
                    24.0,
                    LIGHTGRAY,
                );
            } else {
                draw_centered("JEDA", SCREEN_H / 2.0, 64.0, WHITE);
                draw_centered("Tekan P untuk lanjut", SCREEN_H / 2.0 + 40.0, 24.0, LIGHTGRAY);
            }
        }
    }
}

// ---------- Main ----------

fn window_conf() -> Conf {
    Conf {
        window_title: "Breakout Rust".to_owned(),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);

    let mut game = Game::new(0);
    let mut paused = false;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if game.state == State::GameOver {
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                game = Game::new(game.best);
                paused = false;
            }
        } else {
            if is_key_pressed(KeyCode::P) {
                paused = !paused;
            }
            if !paused {
                game.update(get_frame_time());
            }
        }

        game.draw(paused);
        next_frame().await;
    }
}
