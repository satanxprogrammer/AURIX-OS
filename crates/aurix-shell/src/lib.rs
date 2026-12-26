//! Lightweight AuriShell drawing primitives.
//!
//! The current shell prototype uses a small CPU framebuffer. It deliberately
//! avoids blur, shadows, and continuous animations to keep memory and CPU use low.

/// Fixed dark desktop background color in 0x00RRGGBB format.
pub const BACKGROUND: u32 = 0x0011_141B;
const PANEL: u32 = 0x001D_2430;
const ACCENT: u32 = 0x006E_A8FE;
const DOCK: u32 = 0x0024_2D3B;

/// Paint a minimal AuriShell frame into a 0x00RRGGBB pixel buffer.
pub fn render_frame(width: u32, height: u32, pixels: &mut [u32]) {
    let expected = width as usize * height as usize;
    if width == 0 || height == 0 || pixels.len() < expected {
        return;
    }

    pixels[..expected].fill(BACKGROUND);
    fill_rect(pixels, width, height, 0, 0, width, 28, PANEL);
    fill_rect(pixels, width, height, 12, 9, 48, 4, ACCENT);
    fill_rect(pixels, width, height, 72, 9, 30, 4, 0x008B_96A8);
    fill_rect(pixels, width, height, 12, 48, width.saturating_sub(24), 2, 0x0030_3948);

    let dock_width = width.min(360);
    let dock_x = width.saturating_sub(dock_width) / 2;
    let dock_y = height.saturating_sub(64);
    fill_rect(pixels, width, height, dock_x, dock_y, dock_width, 48, DOCK);

    let icon_size = 22;
    let gap = 12;
    let count = 6;
    let total = count * icon_size + (count - 1) * gap;
    let start_x = width.saturating_sub(total) / 2;
    let colors = [
        0x006E_A8FE,
        0x008D_CCA8,
        0x00D9_A86C,
        0x00B4_9AF2,
        0x00E0_7E91,
        0x0094_A6B8,
    ];

    for (index, color) in colors.into_iter().enumerate() {
        let x = start_x + index as u32 * (icon_size + gap);
        fill_rect(
            pixels,
            width,
            height,
            x,
            dock_y + 13,
            icon_size,
            icon_size,
            color,
        );
    }
}

fn fill_rect(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    rect_width: u32,
    rect_height: u32,
    color: u32,
) {
    let x_end = x.saturating_add(rect_width).min(width);
    let y_end = y.saturating_add(rect_height).min(height);

    for row in y.min(height)..y_end {
        let start = row as usize * width as usize + x.min(width) as usize;
        let end = row as usize * width as usize + x_end as usize;
        pixels[start..end].fill(color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_paints_only_inside_the_buffer() {
        const WIDTH: usize = 400;
        const HEIGHT: usize = 200;
        let sentinel = 0x1234_5678;
        let mut pixels = vec![sentinel; WIDTH * HEIGHT + 1];

        render_frame(WIDTH as u32, HEIGHT as u32, &mut pixels);

        assert_eq!(pixels[0], PANEL, "the top panel should be painted");
        assert_eq!(pixels[30 * WIDTH + 200], BACKGROUND, "the desktop area below the top panel should retain its background");
        assert_eq!(pixels[WIDTH * HEIGHT], sentinel, "rendering must not write past the framebuffer");
    }

    #[test]
    fn invalid_buffer_is_ignored() {
        let mut pixels = vec![0x1234_5678; 4];
        render_frame(8, 8, &mut pixels);
        assert_eq!(pixels, vec![0x1234_5678; 4]);
    }
}
