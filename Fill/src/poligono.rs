use crate::buffer::FrameBuffer;
use crate::linea::bresenham;
use raylib::prelude::*;

pub fn poligono(fb: &mut FrameBuffer) {
    let figura1 = [
        (165,380),
        (185,360),
        (180,330),
        (207,345),
        (233,330),
        (230,360),
        (250,380),
        (220,385),
        (205,410),
        (193,383),
    ];

    let figura2 = [
        (321,335),
        (288,286),
        (339,251),
        (374,302),
    ];

    let figura3 = [
        (377,249),
        (411,197),
        (436,249),
    ];

    let figura4 = [
        (413,177),
        (448,159),
        (502,88),
        (553,53),
        (535,36),
        (676,37),
        (660,52),
        (750,145),
        (761,179),
        (672,192),
        (659,214),
        (615,214),
        (632,230),
        (580,230),
        (597,215),
        (552,214),
        (517,144),
        (466,180),
    ];

    let hoyo = [
        (682,175),
        (708,120),
        (735,148),
        (739,170),
    ];

    fill_polygon(fb, &figura1, Color::YELLOW);
    fill_polygon(fb, &figura2, Color::RED);
    fill_polygon(fb, &figura3, Color::GREEN);

    // Azul bonito, ahora con el hueco recortado
    fill_polygon_with_holes(
        fb,
        &figura4,
        &[&hoyo],
        Color::new(140, 170, 255, 255),
    );

    draw_polygon(fb, &figura1, Color::WHITE);
    draw_polygon(fb, &figura2, Color::WHITE);
    draw_polygon(fb, &figura3, Color::WHITE);
    draw_polygon(fb, &figura4, Color::WHITE);
    draw_polygon(fb, &hoyo, Color::WHITE);
}

fn draw_polygon(
    fb: &mut FrameBuffer,
    puntos: &[(i32, i32)],
    color: Color,
) {
    for i in 0..puntos.len() {
        let (x0, y0) = puntos[i];
        let (x1, y1) = puntos[(i + 1) % puntos.len()];

        bresenham(fb, x0, y0, x1, y1, color);
    }
}

fn fill_polygon(
    fb: &mut FrameBuffer,
    puntos: &[(i32, i32)],
    color: Color,
) {
    // Sin huecos: simplemente delega a la versión general con lista vacía
    fill_polygon_with_holes(fb, puntos, &[], color);
}

/// Rellena un polígono, pero respeta los huecos indicados en `hoyos`.
/// Funciona agregando las aristas de TODOS los contornos (exterior + huecos)
/// a la misma lista de intersecciones por scanline. Al usar la regla
/// par-impar, las zonas que quedan "dentro" del hueco terminan sin pintarse.
fn fill_polygon_with_holes(
    fb: &mut FrameBuffer,
    puntos: &[(i32, i32)],
    hoyos: &[&[(i32, i32)]],
    color: Color,
) {
    // Encontrar el rango vertical total (contorno exterior)
    let mut y_min = puntos[0].1;
    let mut y_max = puntos[0].1;

    for &(_, y) in puntos {
        if y < y_min {
            y_min = y;
        }
        if y > y_max {
            y_max = y;
        }
    }

    // Juntamos todas las aristas: las del contorno exterior y las de cada hueco
    let mut aristas: Vec<((i32, i32), (i32, i32))> = Vec::new();

    for i in 0..puntos.len() {
        let a = puntos[i];
        let b = puntos[(i + 1) % puntos.len()];
        aristas.push((a, b));
    }

    for hoyo in hoyos {
        for i in 0..hoyo.len() {
            let a = hoyo[i];
            let b = hoyo[(i + 1) % hoyo.len()];
            aristas.push((a, b));
        }
    }

    // Recorrer cada línea horizontal
    for y in y_min..=y_max {
        let mut intersecciones: Vec<i32> = Vec::new();

        // Buscar intersecciones con cada arista (exterior + huecos)
        for &((x1, y1), (x2, y2)) in &aristas {
            // Ignorar líneas horizontales
            if y1 == y2 {
                continue;
            }

            // ¿La scanline cruza esta arista?
            if (y >= y1.min(y2)) && (y < y1.max(y2)) {
                let x = x1 as f32
                    + (y - y1) as f32 * (x2 - x1) as f32
                        / (y2 - y1) as f32;

                intersecciones.push(x.round() as i32);
            }
        }

        // Ordenar las intersecciones
        intersecciones.sort();
        
        let mut i = 0;
        while i + 1 < intersecciones.len() {
            let x_inicio = intersecciones[i];
            let x_fin = intersecciones[i + 1];

            for x in x_inicio..=x_fin {
                fb.plot(x, y, color);
            }

            i += 2;
        }
    }
}