use ratatui::layout::Rect;

/// A rectangular area in virtual-screen coordinates, before clipping to the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl From<Rect> for Region {
    fn from(rect: Rect) -> Self {
        Self {
            x: rect.x as i32,
            y: rect.y as i32,
            width: rect.width as i32,
            height: rect.height as i32,
        }
    }
}

impl Region {
    /// Returns the intersection rectangle of this rectangle and another.
    pub fn intersection(self, other: Self) -> Self {
        let x1 = self.left().max(other.left());
        let y1 = self.top().max(other.top());
        let x2 = self.right().min(other.right());
        let y2 = self.bottom().min(other.bottom());

        if x2 <= x1 || y2 <= y1 {
            Self {
                x: x1,
                y: y1,
                width: 0,
                height: 0,
            }
        } else {
            Self {
                x: x1,
                y: y1,
                width: x2 - x1,
                height: y2 - y1,
            }
        }
    }

    /// Returns this region moved by `dx` and `dy`.
    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x.saturating_add(dx),
            y: self.y.saturating_add(dy),
            ..self
        }
    }

    /// Determines if this rectangle intersects another.
    pub fn intersects(self, other: Self) -> bool {
        self.left().max(other.left()) < self.right().min(other.right())
            && self.top().max(other.top()) < self.bottom().min(other.bottom())
    }

    /// The x-value of the rectangle's left edge.
    pub const fn left(self) -> i32 {
        self.x
    }

    /// The x-value of the rectangle's right edge.
    pub const fn right(self) -> i32 {
        self.x.saturating_add(self.width)
    }

    /// The y-value of the rectangle's top edge.
    pub const fn top(self) -> i32 {
        self.y
    }

    /// The y-value of the rectangle's bottom edge.
    pub const fn bottom(self) -> i32 {
        self.y.saturating_add(self.height)
    }

    pub fn zeroed() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    }
}
