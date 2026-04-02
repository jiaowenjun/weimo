use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Clear, Widget},
};

pub fn expand_rect(rect: Rect, bounds: Rect, top: u16, bottom: u16, left: u16, right: u16) -> Rect {
    let rect_left = (rect.x as u32).saturating_sub(left as u32);
    let rect_top = (rect.y as u32).saturating_sub(top as u32);
    let rect_right = (rect.x as u32)
        .saturating_add(rect.width as u32)
        .saturating_add(right as u32);
    let rect_bottom = (rect.y as u32)
        .saturating_add(rect.height as u32)
        .saturating_add(bottom as u32);

    let bounds_left = bounds.x as u32;
    let bounds_top = bounds.y as u32;
    let bounds_right = (bounds.x as u32).saturating_add(bounds.width as u32);
    let bounds_bottom = (bounds.y as u32).saturating_add(bounds.height as u32);

    let left = rect_left.clamp(bounds_left, bounds_right);
    let top = rect_top.clamp(bounds_top, bounds_bottom);
    let right = rect_right.clamp(bounds_left, bounds_right);
    let bottom = rect_bottom.clamp(bounds_top, bounds_bottom);

    Rect {
        x: left as u16,
        y: top as u16,
        width: right.saturating_sub(left) as u16,
        height: bottom.saturating_sub(top) as u16,
    }
}

pub struct ExpandedClear<W> {
    inner: W,
    bounds: Option<Rect>,
    top: u16,
    bottom: u16,
    left: u16,
    right: u16,
}

impl<W> ExpandedClear<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
            bounds: None,
            top: 0,
            bottom: 0,
            left: 0,
            right: 0,
        }
    }

    pub fn bounds(mut self, bounds: Rect) -> Self {
        self.bounds = Some(bounds);
        self
    }

    pub fn expand(mut self, top: u16, bottom: u16, left: u16, right: u16) -> Self {
        self.top = top;
        self.bottom = bottom;
        self.left = left;
        self.right = right;
        self
    }
}

impl<W: Widget> Widget for ExpandedClear<W> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let bounds = self.bounds.unwrap_or(area);
        let clear_area = expand_rect(area, bounds, self.top, self.bottom, self.left, self.right);
        Clear.render(clear_area, buf);
        self.inner.render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::{ExpandedClear, expand_rect};
    use ratatui::{
        buffer::Buffer,
        layout::Rect,
        widgets::{Block, Widget},
    };

    #[test]
    fn expands_inside_bounds() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 100,
        };
        let rect = Rect {
            x: 10,
            y: 10,
            width: 10,
            height: 10,
        };
        let out = expand_rect(rect, bounds, 1, 1, 1, 1);
        assert_eq!(
            out,
            Rect {
                x: 9,
                y: 9,
                width: 12,
                height: 12
            }
        );
    }

    #[test]
    fn clamps_to_bounds_top_left() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 20,
            height: 20,
        };
        let rect = Rect {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        };
        let out = expand_rect(rect, bounds, 1, 1, 1, 1);
        assert_eq!(
            out,
            Rect {
                x: 0,
                y: 0,
                width: 11,
                height: 11
            }
        );
    }

    #[test]
    fn clamps_to_bounds_bottom_right() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 20,
            height: 20,
        };
        let rect = Rect {
            x: 15,
            y: 15,
            width: 5,
            height: 5,
        };
        let out = expand_rect(rect, bounds, 1, 2, 1, 2);
        assert_eq!(
            out,
            Rect {
                x: 14,
                y: 14,
                width: 6,
                height: 6
            }
        );
    }

    #[test]
    fn expanded_clear_clears_expanded_area_then_renders_inner() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 10,
            height: 6,
        };
        let mut buf = Buffer::empty(bounds);

        for y in 0..bounds.height {
            for x in 0..bounds.width {
                buf[(x, y)].set_char('x');
            }
        }

        let area = Rect {
            x: 3,
            y: 2,
            width: 4,
            height: 2,
        };

        ExpandedClear::new(Block::default())
            .bounds(bounds)
            .expand(1, 1, 1, 1)
            .render(area, &mut buf);

        let cleared = expand_rect(area, bounds, 1, 1, 1, 1);
        for y in 0..bounds.height {
            for x in 0..bounds.width {
                let c = buf[(x, y)].symbol().chars().next().unwrap_or(' ');
                let inside = x >= cleared.x
                    && x < cleared.x.saturating_add(cleared.width)
                    && y >= cleared.y
                    && y < cleared.y.saturating_add(cleared.height);
                if inside {
                    assert_ne!(c, 'x');
                } else {
                    assert_eq!(c, 'x');
                }
            }
        }
    }
}
