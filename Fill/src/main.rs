use raylib::prelude::*;

mod buffer;
mod linea;
mod poligono;

use buffer::*;
use linea::*;
use poligono::poligono;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH as i32, HEIGHT as i32)
        .title("Bresenham")
        .build();

    rl.set_target_fps(60);

    let mut framebuffer = FrameBuffer::new();
    let mut contador_frames = 0;
    let mut guardado = false;

    while !rl.window_should_close() {
        framebuffer.clear();

        poligono(&mut framebuffer);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        framebuffer.draw(&mut d);

        drop(d);

        contador_frames += 1;

        if contador_frames == 10 && !guardado {
            rl.take_screenshot(&thread, "out.png");
            guardado = true;
        }
    }
}