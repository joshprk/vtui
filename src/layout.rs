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
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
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

    /// Determines if this rectangle intersects another.
    pub fn intersects(self, other: Self) -> bool {
        self.x.max(other.x) < self.right().min(other.right())
            && self.y.max(other.y) < self.bottom().min(other.bottom())
    }

    /// The x-value of the rectangle's right edge.
    pub const fn right(self) -> i32 {
        self.x.saturating_add(self.width)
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

#[cfg(test)]
mod tests {
    use super::Region;

    #[test]
    fn intersection_clips_overlap_and_zeroes_disjoint_dimensions() {
        let rect = Region {
            x: -4,
            y: 2,
            width: 10,
            height: 7,
        };
        for (other, expected) in [
            (
                Region {
                    x: 5,
                    width: 0,
                    ..rect
                },
                Region {
                    x: 5,
                    y: 2,
                    ..Region::zeroed()
                },
            ),
            (
                Region {
                    y: 3,
                    height: 0,
                    ..rect
                },
                Region {
                    x: -4,
                    y: 3,
                    ..Region::zeroed()
                },
            ),
            (
                Region {
                    x: 1,
                    y: 4,
                    width: i32::MAX,
                    height: i32::MAX,
                },
                Region {
                    x: 1,
                    y: 4,
                    width: 5,
                    height: 5,
                },
            ),
            (
                Region {
                    x: -1,
                    y: -2,
                    width: 9,
                    height: 8,
                },
                Region {
                    x: -1,
                    y: 2,
                    width: 7,
                    height: 4,
                },
            ),
            (
                Region {
                    x: -2,
                    y: 3,
                    width: 2,
                    height: 3,
                },
                Region {
                    x: -2,
                    y: 3,
                    width: 2,
                    height: 3,
                },
            ),
            (
                Region {
                    x: 6,
                    y: 3,
                    width: 2,
                    height: 3,
                },
                Region {
                    x: 6,
                    y: 3,
                    width: 0,
                    height: 0,
                },
            ),
            (
                Region {
                    x: -2,
                    y: 10,
                    width: 2,
                    height: 3,
                },
                Region {
                    x: -2,
                    y: 10,
                    width: 0,
                    height: 0,
                },
            ),
        ] {
            assert_eq!(rect.intersection(other), expected);
            assert_eq!(other.intersection(rect), expected);
            assert_eq!(rect.intersects(other), expected.width > 0);
            assert_eq!(other.intersects(rect), expected.width > 0);
        }
    }
}
