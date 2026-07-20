use raylib::prelude::*;

pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;

pub struct FrameBuffer {
    pub pixels: Vec<Color>,
}

impl FrameBuffer {
    pub fn new() -> Self {
        Self {
            pixels: vec![Color::BLACK; WIDTH * HEIGHT],
        }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(Color::WHITE);
    }

    pub fn plot(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < WIDTH as i32 &&
           y >= 0 && y < HEIGHT as i32 {
            self.pixels[y as usize * WIDTH + x as usize] = color;
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle) {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                d.draw_pixel(
                    x as i32,
                    y as i32,
                    self.pixels[y * WIDTH + x],
                );
            }
        }
    }
}