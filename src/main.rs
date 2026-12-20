use macroquad::prelude::*;

struct Shape {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
}

#[macroquad::main("My Game")]
async fn main() {
    const MOVEMENT_SPEED: f32 = 300.0;

    rand::srand(miniquad::date::now() as u64);

    let mut x = screen_width() / 2.0;
    let mut y = screen_height() / 2.0;
    let mut squares = vec![];
    let mut circle = Shape {
        size: 32.0,
        speed: MOVEMENT_SPEED,
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
    };

    loop {
        clear_background(DARKPURPLE);
        let delta_time = get_frame_time();

        if is_key_down(KeyCode::D) {
            x += MOVEMENT_SPEED * delta_time;
        }
        if is_key_down(KeyCode::A) {
            x -= MOVEMENT_SPEED * delta_time;
        }
        if is_key_down(KeyCode::S) {
            y += MOVEMENT_SPEED * delta_time;
        }
        if is_key_down(KeyCode::W) {
            y -= MOVEMENT_SPEED * delta_time;
        }

        // clamp x and y to screen
        x = clamp(x, 16.0, screen_width() - 16.0);
        y = clamp(y, 16.0, screen_height() - 16.0);

        // generate a new square
        if rand::gen_range(0, 99) >= 95 {
            let size = rand::gen_range(16.0, 64.0);
            squares.push(Shape {
                size,
                speed: rand::gen_range(50.0, 150.0),
                x: rand::gen_range(size / 2.0, screen_width() - size / 2.0),
                y: -size,
            });
        }

        // move squares
        for square in &mut squares {
            square.y += square.speed * delta_time;
        }

        // remove square too far.
        squares.retain(|square| square.y < screen_height() + square.size);

        //draw everything
        draw_circle(x, y, 16.0, YELLOW);
        for square in &squares {
            draw_rectangle(
                square.x - square.size / 2.0,
                square.y - square.size / 2.0,
                square.size,
                square.size,
                GREEN,
            );
        }

        next_frame().await
    }
}
