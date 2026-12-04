//! Icono de la app Twinpad rasterizado en código (SPEC-010 W1/W12, CR-170).
//!
//! Lo comparten las dos bandejas nativas: el StatusNotifierItem de Linux
//! (`ksni`, ARGB32) y la bandeja del sistema de Windows (`tray-icon`, RGBA).
//! Un único rasterizador garantiza que ambas plataformas muestran el mismo
//! icono: el glifo de la app Android (dos trapecios enfrentados en Signal
//! Violet sobre el lienzo blanco redondeado del icono adaptativo), con
//! supermuestreo 4x4 para bordes suaves.

/// Lienzo (unidades del vector) del icono de la app Android.
const GLYPH_VIEWPORT: f32 = 1254.0;
/// Pivote y escala del glifo en `ic_launcher_foreground.xml`.
const GLYPH_CENTER: (f32, f32) = (627.0, 599.0);
const GLYPH_SCALE: f32 = 0.6;
/// Desplazamiento vertical del grupo del glifo en el vector Android.
const GLYPH_OFFSET_Y: f32 = 28.0;
/// Recorte al área visible del icono adaptativo (72dp de 108dp), que es la
/// que ve el usuario una vez aplicada la máscara del launcher.
const GLYPH_ZOOM: f32 = 1.5;
/// Lado del icono rasterizado, en píxeles (los 64dp visibles).
pub const SIZE: u32 = 64;

/// Contorno aplanado del trapecio izquierdo del glifo: los ocho tramos del
/// `pathData` de `ic_launcher_foreground.xml` (curvas Bézier cúbicas y
/// rectas) muestreados en una polilínea; el derecho es su espejo respecto a
/// `GLYPH_CENTER.0`.
fn glyph_outline() -> Vec<(f32, f32)> {
    const STEPS: u32 = 8;
    // Cada tramo es [x0, y0, c1x, c1y, c2x, c2y, x3, y3]: inicio, controles
    // de la curva y fin. En las rectas los controles coinciden con los
    // extremos, así que una misma fórmula cúbica sirve para curvas y rectas.
    const SEGMENTS: [[f32; 8]; 8] = [
        [530.0, 340.0, 565.0, 328.0, 601.0, 352.0, 601.0, 392.0],
        [601.0, 392.0, 601.0, 392.0, 601.0, 815.0, 601.0, 815.0],
        [601.0, 815.0, 601.0, 850.0, 575.0, 870.0, 540.0, 864.0],
        [540.0, 864.0, 540.0, 864.0, 312.0, 778.0, 312.0, 778.0],
        [312.0, 778.0, 285.0, 768.0, 271.0, 745.0, 271.0, 720.0],
        [271.0, 720.0, 271.0, 720.0, 271.0, 478.0, 271.0, 478.0],
        [271.0, 478.0, 271.0, 450.0, 288.0, 428.0, 312.0, 420.0],
        [312.0, 420.0, 312.0, 420.0, 530.0, 340.0, 530.0, 340.0],
    ];
    let mut outline = Vec::with_capacity((STEPS * SEGMENTS.len() as u32) as usize);
    for [x0, y0, c1x, c1y, c2x, c2y, x3, y3] in SEGMENTS {
        for step in 1..=STEPS {
            let t = step as f32 / STEPS as f32;
            let u = 1.0 - t;
            let cubic = |a: f32, b: f32, c: f32, d: f32| {
                u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
            };
            outline.push((cubic(x0, c1x, c2x, x3), cubic(y0, c1y, c2y, y3)));
        }
    }
    outline
}

/// ¿El punto normalizado (0..1) cae dentro del lienzo redondeado del icono?
fn inside_icon_canvas(x: f32, y: f32) -> bool {
    const RADIUS: f32 = 0.22;
    let dx = x - x.clamp(RADIUS, 1.0 - RADIUS);
    let dy = y - y.clamp(RADIUS, 1.0 - RADIUS);
    dx * dx + dy * dy <= RADIUS * RADIUS
}

/// Prueba de interior por cruce de rayos (par-impar).
fn point_in_polygon(points: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let (xi, yi) = points[i];
        let (xj, yj) = points[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// ¿El punto normalizado (0..1) cae dentro de alguno de los dos trapecios?
fn inside_icon_glyph(outline: &[(f32, f32)], x: f32, y: f32) -> bool {
    let vx = ((x - 0.5) / GLYPH_ZOOM + 0.5) * GLYPH_VIEWPORT;
    let vy = ((y - 0.5) / GLYPH_ZOOM + 0.5) * GLYPH_VIEWPORT;
    let gx = (vx - GLYPH_CENTER.0) / GLYPH_SCALE + GLYPH_CENTER.0;
    let gy = (vy - GLYPH_OFFSET_Y - GLYPH_CENTER.1) / GLYPH_SCALE + GLYPH_CENTER.1;
    point_in_polygon(outline, gx, gy) || point_in_polygon(outline, GLYPH_VIEWPORT - gx, gy)
}

/// Píxeles del icono en RGBA (fila superior primero, alfa al final de cada
/// píxel): el orden que consume `tray-icon` en Windows y la base de la que
/// `tray.rs` deriva el ARGB32 en orden de bytes de red (SNI) de Linux.
pub fn rgba() -> (u32, u32, Vec<u8>) {
    const SAMPLES: i32 = 4;
    const VIOLET: (f32, f32, f32) = (0x70 as f32, 0x64 as f32, 0xF2 as f32);
    let size = SIZE as i32;
    let samples = (SAMPLES * SAMPLES) as f32;
    let outline = glyph_outline();
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (mut canvas, mut glyph) = (0.0f32, 0.0f32);
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let px = (x as f32 + (sx as f32 + 0.5) / SAMPLES as f32) / size as f32;
                    let py = (y as f32 + (sy as f32 + 0.5) / SAMPLES as f32) / size as f32;
                    if inside_icon_canvas(px, py) {
                        canvas += 1.0;
                    }
                    if inside_icon_glyph(&outline, px, py) {
                        glyph += 1.0;
                    }
                }
            }
            let pixel: [u8; 4] = if canvas == 0.0 {
                [0, 0, 0, 0]
            } else {
                // Glifo compuesto sobre el lienzo blanco; el alfa sale de la
                // cobertura del lienzo redondeado.
                let blend = |channel: f32| -> u8 {
                    ((channel * glyph + 255.0 * (canvas - glyph)) / canvas).round() as u8
                };
                [
                    blend(VIOLET.0),
                    blend(VIOLET.1),
                    blend(VIOLET.2),
                    (canvas / samples * 255.0).round() as u8,
                ]
            };
            data.extend_from_slice(&pixel);
        }
    }
    (SIZE, SIZE, data)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    // TEST-0277 — verifies CR-170 (SPEC-010 W12): el rasterizador compartido
    // produce un icono de 64x64 opaco en el centro (lienzo blanco) y
    // transparente en la esquina (fuera del lienzo redondeado).
    #[test]
    fn icon_is_opaque_center_and_transparent_corner() {
        let (width, height, rgba) = rgba();
        assert_eq!((width, height), (SIZE, SIZE));
        assert_eq!(rgba.len(), (SIZE * SIZE * 4) as usize);
        let pixel = |x: u32, y: u32| {
            let at = ((y * SIZE + x) * 4) as usize;
            [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]]
        };
        assert_eq!(pixel(0, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(SIZE / 2, SIZE / 2)[3], 255);
        assert_eq!(pixel(SIZE - 1, SIZE - 1), [0, 0, 0, 0]);
    }
}
