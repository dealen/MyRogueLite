//! Pixel canvas and half-block presentation.
//!
//! The world is rendered into an RGB pixel buffer, then presented to the
//! terminal using the upper-half-block character '▀': each terminal cell
//! shows two vertically stacked pixels (foreground = top pixel, background
//! = bottom pixel). This doubles the vertical resolution and, because
//! terminal cells are roughly twice as tall as they are wide, the resulting
//! pixels are approximately square — so sprites look like real pixel art.

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Rgb = Rgb(0, 0, 0);

    pub fn to_color(self) -> Color {
        Color::Rgb(self.0, self.1, self.2)
    }
}

/// A small pixel-art sprite. `None` pixels are transparent.
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<Option<Rgb>>,
}

impl Sprite {
    /// Build a sprite from ASCII-art rows and a char -> color palette.
    /// '.' and ' ' are transparent pixels.
    pub fn from_art(art: &[&str], palette: &[(char, Rgb)]) -> Sprite {
        let h = art.len() as i32;
        let w = art.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let mut pixels = vec![None; (w * h).max(0) as usize];
        for (y, row) in art.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == '.' || ch == ' ' {
                    continue;
                }
                if let Some(&(_, c)) = palette.iter().find(|(p, _)| *p == ch) {
                    pixels[y * w as usize + x] = Some(c);
                }
            }
        }
        Sprite { w, h, pixels }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        self.pixels[(y * self.w + x) as usize]
    }
}

/// An RGB pixel buffer the size of the whole map.
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<Rgb>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        Canvas {
            w,
            h,
            pixels: vec![Rgb::BLACK; (w * h).max(0) as usize],
        }
    }

    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        self.pixels[(y * self.w + x) as usize] = c;
    }

    pub fn get(&self, x: i32, y: i32) -> Rgb {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return Rgb::BLACK;
        }
        self.pixels[(y * self.w + x) as usize]
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for dy in 0..h {
            for dx in 0..w {
                self.set(x + dx, y + dy, c);
            }
        }
    }

    /// Blit a sprite with its top-left corner at (x, y), clipping at the
    /// canvas edges. `tint` replaces every opaque pixel (used for hit flash).
    pub fn blit(&mut self, sprite: &Sprite, x: i32, y: i32, tint: Option<Rgb>) {
        for sy in 0..sprite.h {
            for sx in 0..sprite.w {
                if let Some(c) = sprite.get(sx, sy) {
                    self.set(x + sx, y + sy, tint.unwrap_or(c));
                }
            }
        }
    }
}

/// Present the canvas to the terminal using half blocks.
/// (cam_x, cam_y) is the top-left pixel of the view in canvas coordinates;
/// anything outside the canvas renders as black.
pub fn present(canvas: &Canvas, cam_x: i32, cam_y: i32, area: Rect, buf: &mut Buffer) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    for sy in 0..area.height as i32 {
        for sx in 0..area.width as i32 {
            let top = canvas.get(cam_x + sx, cam_y + sy * 2);
            let bottom = canvas.get(cam_x + sx, cam_y + sy * 2 + 1);
            let cell = &mut buf[(area.x + sx as u16, area.y + sy as u16)];
            cell.set_char('▀');
            cell.set_fg(top.to_color());
            cell.set_bg(bottom.to_color());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_block_colors() {
        let mut canvas = Canvas::new(1, 2);
        canvas.set(0, 0, Rgb(255, 0, 0));
        canvas.set(0, 1, Rgb(0, 0, 255));
        let area = Rect::new(0, 0, 1, 1);
        let mut buf = Buffer::empty(area);
        present(&canvas, 0, 0, area, &mut buf);
        let cell = &buf[(0, 0)];
        assert_eq!(cell.symbol(), "▀");
        assert_eq!(cell.fg, Color::Rgb(255, 0, 0));
        assert_eq!(cell.bg, Color::Rgb(0, 0, 255));
    }

    #[test]
    fn sprite_transparency_and_clipping() {
        let s = Sprite::from_art(&["x.", ".x"], &[('x', Rgb(1, 2, 3))]);
        assert_eq!((s.w, s.h), (2, 2));
        assert_eq!(s.get(0, 0), Some(Rgb(1, 2, 3)));
        assert_eq!(s.get(1, 0), None);

        let mut c = Canvas::new(2, 2);
        c.blit(&s, -1, -1, None); // fully clipped: must not panic
        c.blit(&s, 0, 0, None);
        assert_eq!(c.get(0, 0), Rgb(1, 2, 3));
        assert_eq!(c.get(1, 1), Rgb(1, 2, 3));
        assert_eq!(c.get(1, 0), Rgb::BLACK);
    }

    #[test]
    fn tint_replaces_opaque_pixels() {
        let s = Sprite::from_art(&["x."], &[('x', Rgb(1, 2, 3))]);
        let mut c = Canvas::new(2, 1);
        c.blit(&s, 0, 0, Some(Rgb(9, 9, 9)));
        assert_eq!(c.get(0, 0), Rgb(9, 9, 9));
        assert_eq!(c.get(1, 0), Rgb::BLACK); // transparent stays untouched
    }
}
