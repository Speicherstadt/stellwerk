//! Das Tray-Icon, im Code gezeichnet: ein Kreis in der Farbe des Zustands mit den beiden weißen
//! Pfeilen des Logos (`docs/assets/icon.svg`). Der Kreis unterscheidet Stellwerk in der Leiste vom
//! Schild von Spielstand, das dieselben Farben trägt. Als Pixmaps im Protokoll übertragen, so kommt
//! das Icon mit dem Programm, und ein Update, das nur das Programm ersetzt, hält es richtig.

use std::sync::OnceLock;

use super::view::Look;

/// Ein quadratisches Bild: Breite, Höhe und ARGB32-Pixel in Netzwerk-Byte-Reihenfolge, wie
/// `org.kde.StatusNotifierItem` es überträgt (`a(iiay)`).
pub type Pixmap = (i32, i32, Vec<u8>);

/// Die Größen, nach denen Panels am häufigsten fragen; jedes nimmt die nächstliegende.
const SIZES: [u32; 5] = [16, 22, 32, 48, 64];
/// Abtastpunkte je Pixel und Achse, für glatte Kanten.
const SAMPLES: u32 = 4;
/// Der Radius des Kreises im 32×32-Kasten: knapp unter dem Rand, damit er neben dem Schild von
/// Spielstand gleich groß wirkt.
const RADIUS: f32 = 14.3;
/// Die Pfeile, verkleinert auf diesen Anteil, damit sie mit Abstand in den Kreis passen.
const ARROWS_SCALE: f32 = 0.85;
const STROKE: f32 = 2.8;

const LOOKS: [Look; 5] = [
    Look::Problem,
    Look::Waiting,
    Look::Offline,
    Look::Syncing,
    Look::InSync,
];

type Point = (f32, f32);

/// Ein Kreisbogen um `center` von `from` bis `to` (Grad, im Uhrzeigersinn wie in SVG), als Linie.
fn arc(center: Point, radius: f32, from: f32, to: f32) -> Vec<Point> {
    (0..=12)
        .map(|i| (from + (to - from) * i as f32 / 12.0).to_radians())
        .map(|angle| {
            (
                center.0 + radius * angle.cos(),
                center.1 + radius * angle.sin(),
            )
        })
        .collect()
}

/// Die Pfeile des Logos, um 4 verschoben wie dort: `M21 12a9 9 0 0 1-15.5 6.3L3 16`,
/// `M3 21v-5h5`, `M3 12a9 9 0 0 1 15.5-6.3L21 8`, `M21 3v5h-5`, um die Mitte auf
/// [`ARROWS_SCALE`] verkleinert. Die Bögen enden bei 136° und 316°, wo die Pfade sie zu den
/// Spitzen weiterführen.
fn arrows() -> Vec<Vec<Point>> {
    let shrink = |(x, y): Point| {
        (
            16.0 + (x - 16.0) * ARROWS_SCALE,
            16.0 + (y - 16.0) * ARROWS_SCALE,
        )
    };
    let center = (16.0, 16.0);
    let lower = [arc(center, 9.0, 0.0, 136.0), vec![(7.0, 20.0)]].concat();
    let upper = [arc(center, 9.0, 180.0, 316.0), vec![(25.0, 12.0)]].concat();
    [
        lower,
        vec![(7.0, 25.0), (7.0, 20.0), (12.0, 20.0)],
        upper,
        vec![(25.0, 7.0), (25.0, 12.0), (20.0, 12.0)],
    ]
    .into_iter()
    .map(|line| line.into_iter().map(shrink).collect())
    .collect()
}

/// Die Füllung, in den 600er-Tönen von Tailwind wie in der Oberfläche: grün synchron, blau beim
/// Synchronisieren, grau offline, orange beim Warten auf die Freigabe, rot bei einem Fehler.
fn colour(look: Look) -> [u8; 3] {
    match look {
        Look::InSync => [0x16, 0xa3, 0x4a],
        Look::Syncing => [0x25, 0x63, 0xeb],
        Look::Offline => [0x71, 0x71, 0x7a],
        Look::Waiting => [0xea, 0x58, 0x0c],
        Look::Problem => [0xdc, 0x26, 0x26],
    }
}

/// Ob `(x, y)` im Kreis um die Mitte des 32×32-Kastens liegt.
fn inside((x, y): Point) -> bool {
    (x - 16.0).powi(2) + (y - 16.0).powi(2) <= RADIUS * RADIUS
}

fn distance_to_segment((px, py): Point, (ax, ay): Point, (bx, by): Point) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((px - ax) * dx + (py - ay) * dy) / length).clamp(0.0, 1.0)
    };
    let (cx, cy) = (ax + t * dx, ay + t * dy);
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

fn on_stroke(strokes: &[Vec<Point>], point: Point) -> bool {
    strokes.iter().any(|line| {
        line.iter()
            .zip(line.iter().skip(1).chain(line.last()))
            .any(|(&a, &b)| distance_to_segment(point, a, b) <= STROKE / 2.0)
    })
}

/// Ein Pixel: wie viele seiner Abtastpunkte im Kreis und wie viele davon auf dem Zeichen liegen.
fn coverage(strokes: &[Vec<Point>], (px, py): (u32, u32), scale: f32) -> (u32, u32) {
    let offset =
        |pixel: u32, sample: u32| (pixel as f32 + (sample as f32 + 0.5) / SAMPLES as f32) * scale;
    (0..SAMPLES * SAMPLES)
        .map(|i| (offset(px, i % SAMPLES), offset(py, i / SAMPLES)))
        .filter(|&point| inside(point))
        .fold((0, 0), |(fill, white), point| {
            (fill + 1, white + u32::from(on_stroke(strokes, point)))
        })
}

/// Zeichnet einen Zustand in einer Größe.
pub fn render(look: Look, size: u32) -> Pixmap {
    let (strokes, [r, g, b]) = (arrows(), colour(look));
    let scale = 32.0 / size as f32;
    let data = (0..size * size)
        .flat_map(|i| {
            let (fill, white) = coverage(&strokes, (i % size, i / size), scale);
            // Gerades (nicht vormultipliziertes) Alpha; das Zeichen mischt von der Füllung zu Weiß.
            let mix = |c: u8| ((c as u32 * (fill - white) + 255 * white) / fill.max(1)) as u8;
            let alpha = (fill * 255 / (SAMPLES * SAMPLES)) as u8;
            [alpha, mix(r), mix(g), mix(b)]
        })
        .collect();
    (size as i32, size as i32, data)
}

/// Jede Größe eines Zustands, einmal je Prozess gezeichnet.
pub fn pixmaps(look: Look) -> Vec<Pixmap> {
    static DRAWN: OnceLock<Vec<(Look, Vec<Pixmap>)>> = OnceLock::new();
    DRAWN
        .get_or_init(|| {
            LOOKS
                .into_iter()
                .map(|l| (l, SIZES.iter().map(|&s| render(l, s)).collect()))
                .collect()
        })
        .iter()
        .find(|(l, _)| *l == look)
        .map(|(_, p)| p.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(pixmap: &Pixmap, x: i32, y: i32) -> [u8; 4] {
        let at = ((y * pixmap.0 + x) * 4) as usize;
        pixmap.2[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn every_size_is_square_argb() {
        let drawn = pixmaps(Look::InSync);
        assert_eq!(drawn.len(), SIZES.len());
        for (width, height, data) in &drawn {
            assert_eq!(width, height);
            assert_eq!(data.len(), (width * height * 4) as usize);
        }
    }

    #[test]
    fn a_circle_filled_in_the_state_colour_with_transparent_corners() {
        let drawn = render(Look::Problem, 32);
        // Die Ecken und die Ecken eines Quadrats, das der Kreis nicht füllt.
        assert_eq!(pixel(&drawn, 0, 0)[0], 0);
        assert_eq!(pixel(&drawn, 31, 31)[0], 0);
        assert_eq!(pixel(&drawn, 3, 3)[0], 0);
        // Am Rand des Kastens bleibt Luft, gleich daneben ist der Kreis gefüllt.
        assert_eq!(pixel(&drawn, 0, 16)[0], 0);
        assert_eq!(pixel(&drawn, 3, 16), [255, 0xdc, 0x26, 0x26]);
    }

    #[test]
    fn every_state_shows_the_arrows_of_the_logo() {
        for look in LOOKS {
            let drawn = render(look, 32);
            let [r, g, b] = colour(look);
            // Auf dem oberen Bogen (Mitte 16/16, Radius 9 · 0,85, bei 270°) und in der leeren Mitte.
            assert_eq!(pixel(&drawn, 15, 8), [255, 255, 255, 255], "{look:?}");
            assert_eq!(pixel(&drawn, 15, 15), [255, r, g, b], "{look:?}");
        }
    }

    #[test]
    fn each_state_looks_different() {
        let drawn: Vec<Pixmap> = LOOKS.iter().map(|&l| render(l, 22)).collect();
        for (i, a) in drawn.iter().enumerate() {
            for b in drawn.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
    }
}
