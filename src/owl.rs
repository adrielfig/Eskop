//! The owl of `eskop.ico`, drawn for the tray in any size.

/// Red, green, blue and opacity of each point. The owl is gray when there is nothing to read.
pub fn pixels(size: i32, is_colored: bool) -> impl Iterator<Item = [u8; 4]> {
    const SUB: i32 = 4; // each point is an average of 4 x 4, for smooth edges
    let at = move |p: i32, sub: i32| (p as f32 + (sub as f32 + 0.5) / SUB as f32) / size as f32;
    (0..size * size).map(move |point| {
        let (x, y) = (point % size, point / size);
        let (mut sum, mut hits) = ([0; 3], 0);
        for s in 0..SUB * SUB {
            let Some([r, g, b]) = color(at(x, s % SUB), at(y, s / SUB)) else {
                continue;
            };
            let gray = (r * 3 + g * 6 + b) / 10;
            let color = if is_colored { [r, g, b] } else { [gray; 3] };
            sum = std::array::from_fn(|i| sum[i] + color[i]);
            hits += 1;
        }
        let [r, g, b] = sum.map(|part| (part / hits.max(1)) as u8);
        [r, g, b, (hits * 255 / (SUB * SUB)) as u8]
    })
}

/// Red, green and blue at a point from 0 to 1, or nothing outside of the owl.
fn color(x: f32, y: f32) -> Option<[i32; 3]> {
    let side = (x - 0.5).abs(); // both sides are the same
    let is_in =
        |cx: f32, cy: f32, w: f32, h: f32| ((side - cx) / w).powi(2) + ((y - cy) / h).powi(2) < 1.0;
    let top = 0.21 - 0.67 * side * side;
    if side > 0.43 || y < top || y > 0.58 && !is_in(0.0, 0.58, 0.43, 0.38) {
        None
    } else if y > 0.53 && y < 0.72 && side < (0.72 - y) * 0.55 {
        Some([0xff, 0xc2, 0x47]) // beak
    } else if y < 0.62 - side * 1.25 {
        Some([0xc2, 0x32, 0x5c]) // forehead, which is the flap of an envelope
    } else if is_in(0.17, 0.59, 0.09, 0.09) {
        Some([0x3a, 0x16, 0x40])
    } else if is_in(0.2, 0.56, 0.18, 0.18) {
        Some([0xff, 0xf4, 0xe6])
    } else {
        Some([0xff, 0x7a, 0x59])
    }
}
