//! Geometry — points, rects, monitors.

/// A 2D point in global compositor coords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Point {
    /// X coordinate.
    pub x: i32,
    /// Y coordinate.
    pub y: i32,
}

impl Point {
    /// Origin.
    pub fn origin() -> Self {
        Self { x: 0, y: 0 }
    }
}

/// A rectangle (normalized: x,y = top-left, w,h positive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// Left.
    pub x: i32,
    /// Top.
    pub y: i32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

impl Rect {
    /// Right edge.
    pub fn right(&self) -> i32 {
        self.x + self.width as i32
    }
    /// Bottom edge.
    pub fn bottom(&self) -> i32 {
        self.y + self.height as i32
    }
    /// Area.
    pub fn area(&self) -> u64 {
        self.width as u64 * self.height as u64
    }
    /// Center point.
    pub fn center(&self) -> Point {
        Point {
            x: self.x + self.width as i32 / 2,
            y: self.y + self.height as i32 / 2,
        }
    }
    /// Whether point is inside.
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x < self.right() && p.y >= self.y && p.y < self.bottom()
    }
    /// Intersection with another rect (None if disjoint).
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let r = self.right().min(other.right());
        let b = self.bottom().min(other.bottom());
        if r <= x || b <= y {
            None
        } else {
            Some(Rect {
                x,
                y,
                width: (r - x) as u32,
                height: (b - y) as u32,
            })
        }
    }
}

/// Build a rect from two corner points (any order).
pub fn rect_from_points(a: Point, b: Point) -> Rect {
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    Rect {
        x,
        y,
        width: (a.x - b.x).unsigned_abs(),
        height: (a.y - b.y).unsigned_abs(),
    }
}

/// A display monitor.
#[derive(Debug, Clone)]
pub struct Monitor {
    /// Monitor name/connector (`HDMI-A-1`).
    pub name: String,
    /// Global position.
    pub x: i32,
    /// Vertical position.
    pub y: i32,
    /// Size in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Scale factor.
    pub scale: f64,
}

impl Monitor {
    /// Monitor rect in global coords.
    pub fn rect(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
    /// Monitor containing a point.
    pub fn contains(&self, p: Point) -> bool {
        self.rect().contains(p)
    }
}

/// A capture region (rect + optional monitor association).
#[derive(Debug, Clone, Copy)]
pub struct Region {
    /// Pixel rect in global coords.
    pub rect: Rect,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect_intersect() {
        let a = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 100,
        };
        let b = Rect {
            x: 50,
            y: 50,
            width: 100,
            height: 100,
        };
        let i = a.intersect(&b).unwrap();
        assert_eq!(i.width, 50);
        assert_eq!(i.height, 50);
        assert!(a
            .intersect(&Rect {
                x: 200,
                y: 200,
                width: 10,
                height: 10
            })
            .is_none());
    }

    #[test]
    fn test_rect_from_points() {
        let r = rect_from_points(Point { x: 100, y: 50 }, Point { x: 20, y: 200 });
        assert_eq!(r.x, 20);
        assert_eq!(r.y, 50);
        assert_eq!(r.width, 80);
        assert_eq!(r.height, 150);
    }
}
