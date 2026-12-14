//! Build native Windows multi-resolution icons from our three vector masters.
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};
use std::{fs, path::Path};
const SIZES: [u32; 11] = [16, 20, 24, 28, 32, 36, 40, 48, 64, 128, 256];

fn render(tree: &usvg::Tree, side: u32) -> Pixmap {
    // Average coverage in premultiplied space to keep the 16 px edges clean.
    let scale = if side <= 48 { 8 } else { 4 };
    let mut large = Pixmap::new(side * scale, side * scale).unwrap();
    let zoom = large.width() as f32 / tree.size().width();
    resvg::render(tree, Transform::from_scale(zoom, zoom), &mut large.as_mut());
    let mut small = Pixmap::new(side, side).unwrap();
    for (i, pixel) in small.data_mut().chunks_exact_mut(4).enumerate() {
        let x = i as u32 % side * scale;
        let y = i as u32 / side * scale;
        let mut sum = [0u32; 4];
        for row in y..y + scale {
            let start = ((row * large.width() + x) * 4) as usize;
            for rgba in large.data()[start..start + 4 * scale as usize].chunks_exact(4) {
                for c in 0..4 {
                    sum[c] += rgba[c] as u32;
                }
            }
        }
        let n = scale * scale;
        for c in 0..4 {
            pixel[c] = ((sum[c] + n / 2) / n) as u8;
        }
    }
    small
}

fn icon(dir: &Path, name: &str, svg: &str) {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).unwrap();
    let mut ico = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
    let mut data = Vec::new();
    for side in SIZES {
        let png = render(&tree, side).encode_png().unwrap();
        let offset = 6 + 16 * SIZES.len() + data.len();
        // ICO stores 256 as zero in the one-byte width and height fields.
        ico.extend([side as u8, side as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend((offset as u32).to_le_bytes());
        data.extend(png);
    }
    ico.extend(data);
    let out = dir.join(format!("{name}.ico"));
    if fs::read(&out).ok().as_ref() != Some(&ico) {
        fs::write(out, ico).unwrap();
    }
}
fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/icons");
    for name in ["suyan", "zh", "en"] {
        let svg = fs::read_to_string(dir.join(format!("{name}.svg"))).unwrap();
        icon(&dir, name, &svg);
        if name != "suyan" {
            icon(
                &dir,
                &format!("{name}-dark"),
                &svg.replace("#1069B5", "#87D4FF"),
            );
        }
    }
}
