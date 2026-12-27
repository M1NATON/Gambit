use crate::{Art, view::asset};
use gpui_kit::{RenderImage, Window};
use resvg::{tiny_skia, usvg};
use shakmaty::{Color, Piece, Role};
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
pub struct Set {
    pixels: u32,
    images: HashMap<Piece, Arc<RenderImage>>,
}

impl Set {
    pub fn prepare(&mut self, unit: f32, window: &mut Window) {
        let pixels = (unit * window.scale_factor()).round() as u32;
        if self.pixels == pixels {
            return;
        }
        self.pixels = pixels;
        for (_, image) in self.images.drain() {
            let _ = window.drop_image(image);
        }
        for color in Color::ALL {
            for role in Role::ALL {
                let piece = Piece { color, role };
                self.images.insert(piece, raster(piece, pixels));
            }
        }
    }

    pub fn get(&self, piece: Piece) -> Arc<RenderImage> {
        self.images[&piece].clone()
    }
}

// Average coverage at three samples per axis, in premultiplied space.
// GPUI expects straight BGRA. Unpremultiply only once, after filtering.
fn raster(piece: Piece, pixels: u32) -> Arc<RenderImage> {
    let svg = Art::get(&asset(piece)).expect("embedded chess piece");
    let tree = usvg::Tree::from_data(&svg.data, &Default::default()).expect("piece SVG");
    let side = pixels * 3;
    let mut surface = tiny_skia::Pixmap::new(side, side).unwrap();
    let scale = side as f32 / tree.size().width();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut surface.as_mut(),
    );
    let src = surface.data();
    let data = image::RgbaImage::from_fn(pixels, pixels, |x, y| {
        let mut sums = [0u32; 4];
        for row in 0..3 {
            let start = (((y * 3 + row) * side + x * 3) * 4) as usize;
            for sample in src[start..start + 12].as_chunks::<4>().0 {
                for i in 0..4 {
                    sums[i] += sample[i] as u32;
                }
            }
        }
        let [r, g, b, a] = sums;
        let channel = |v: u32| ((v * 255 + a / 2) / a.max(1)) as u8;
        image::Rgba([channel(b), channel(g), channel(r), ((a + 4) / 9) as u8])
    });
    Arc::new(RenderImage::new([image::Frame::new(data)]))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_resolution_and_smooth_edges() {
        for n in [49, 80, 125, 160] {
            for color in Color::ALL {
                for role in Role::ALL {
                    let img = raster(Piece { color, role }, n);
                    let bytes = img.as_bytes(0).unwrap();
                    assert_eq!(bytes.len(), (n * n * 4) as usize);
                    assert!(
                        bytes
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .any(|p| p[3] > 0 && p[3] < 255)
                    );
                    assert!(bytes.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
                    assert!(bytes.as_chunks::<4>().0.iter().enumerate().all(|(i, p)| {
                        let x = i % n as usize;
                        let y = i / n as usize;
                        (x > 0 && y > 0 && x + 1 < n as usize && y + 1 < n as usize) || p[3] == 0
                    }));
                }
            }
        }
    }
}
