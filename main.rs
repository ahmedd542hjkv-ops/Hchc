use macroquad::prelude::*;

struct Block {
    x: f32,
    y: f32,
    size: f32,
    speed: f32,
}

fn conf() -> Conf {
    Conf {
        window_title: "Dodge".to_owned(),
        ..Default::default()
    }
}

fn pointer_x() -> Option<f32> {
    if let Some(t) = touches().first() {
        return Some(t.position.x);
    }
    if is_mouse_button_down(MouseButton::Left) {
        return Some(mouse_position().0);
    }
    None
}

fn pressed() -> bool {
    is_mouse_button_pressed(MouseButton::Left)
        || touches().iter().any(|t| t.phase == TouchPhase::Started)
}

#[macroquad::main(conf)]
async fn main() {
    rand::srand(miniquad::date::now() as u64);
    let mut px = screen_width() / 2.0;
    let mut blocks: Vec<Block> = Vec::new();
    let mut spawn_timer = 0.0f32;
    let mut score = 0.0f32;
    let mut best = 0.0f32;
    let mut alive = true;

    loop {
        clear_background(Color::from_rgba(20, 24, 38, 255));
        let dt = get_frame_time().min(0.05);
        let w = screen_width();
        let h = screen_height();
        let py = h * 0.88;
        let pr = (w * 0.045).max(14.0);

        if alive {
            if let Some(x) = pointer_x() {
                px += (x - px) * (12.0 * dt).min(1.0);
            }
            px = px.clamp(pr, w - pr);

            score += dt;
            spawn_timer -= dt;
            if spawn_timer <= 0.0 {
                let size = rand::gen_range(w * 0.06, w * 0.14);
                blocks.push(Block {
                    x: rand::gen_range(0.0, w - size),
                    y: -size,
                    size,
                    speed: rand::gen_range(h * 0.25, h * 0.45) * (1.0 + score * 0.03),
                });
                spawn_timer = (0.7 - score * 0.01).max(0.2);
            }

            for b in blocks.iter_mut() {
                b.y += b.speed * dt;
                // circle vs rectangle collision
                let cx = px.clamp(b.x, b.x + b.size);
                let cy = py.clamp(b.y, b.y + b.size);
                let (dx, dy) = (px - cx, py - cy);
                if dx * dx + dy * dy < pr * pr {
                    alive = false;
                }
            }
            blocks.retain(|b| b.y < h);
            if score > best {
                best = score;
            }
        } else if pressed() {
            blocks.clear();
            score = 0.0;
            spawn_timer = 0.0;
            alive = true;
        }

        for b in &blocks {
            draw_rectangle(b.x, b.y, b.size, b.size, Color::from_rgba(240, 90, 90, 255));
        }
        draw_circle(px, py, pr, Color::from_rgba(90, 200, 250, 255));

        let fs = (w * 0.06).max(24.0);
        draw_text(&format!("Score: {:.1}", score), 16.0, fs + 8.0, fs, WHITE);
        draw_text(&format!("Best: {:.1}", best), 16.0, fs * 2.0 + 12.0, fs * 0.8, GRAY);

        if !alive {
            let msg = "Game Over - tap to restart";
            let d = measure_text(msg, None, fs as u16, 1.0);
            draw_text(msg, (w - d.width) / 2.0, h / 2.0, fs, YELLOW);
        }

        next_frame().await;
    }
}
