//! Annotation model — arrows, rectangles, text, blur, highlight.

use crate::region::{Point, Rect};

/// Annotation kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationKind {
    /// Arrow from point A to B.
    Arrow,
    /// Rectangle outline.
    Rect,
    /// Filled rectangle.
    RectFill,
    /// Freehand stroke.
    Pen,
    /// Text label.
    Text,
    /// Blur/redact region.
    Blur,
    /// Highlight (semi-transparent yellow).
    Highlight,
    /// Numbered badge (step 1, 2, 3...).
    Badge,
}

/// Stroke/draw style.
#[derive(Debug, Clone, Copy)]
pub struct StrokeStyle {
    /// Stroke color RGB 0-255.
    pub color: (u8, u8, u8),
    /// Stroke width in pixels.
    pub width: f64,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self {
            color: (255, 80, 80),
            width: 3.0,
        }
    }
}

/// An annotation on the screenshot.
#[derive(Debug, Clone)]
pub struct Annotation {
    /// Kind.
    pub kind: AnnotationKind,
    /// Primary rect (for Rect/Blur/Highlight/Text bounds).
    pub rect: Option<Rect>,
    /// Points for Arrow (start,end) or Pen (path).
    pub points: Vec<Point>,
    /// Text content (Text/Badge).
    pub text: String,
    /// Style.
    pub style: StrokeStyle,
    /// Z-order (higher = on top).
    pub z: u32,
}

impl Annotation {
    /// Arrow annotation.
    pub fn arrow(from: Point, to: Point) -> Self {
        Self {
            kind: AnnotationKind::Arrow,
            rect: None,
            points: vec![from, to],
            text: String::new(),
            style: StrokeStyle::default(),
            z: 0,
        }
    }

    /// Rectangle annotation.
    pub fn rect(rect: Rect, filled: bool) -> Self {
        Self {
            kind: if filled {
                AnnotationKind::RectFill
            } else {
                AnnotationKind::Rect
            },
            rect: Some(rect),
            points: Vec::new(),
            text: String::new(),
            style: StrokeStyle::default(),
            z: 0,
        }
    }

    /// Text annotation at point.
    pub fn text_at(p: Point, content: impl Into<String>) -> Self {
        Self {
            kind: AnnotationKind::Text,
            rect: None,
            points: vec![p],
            text: content.into(),
            style: StrokeStyle {
                color: (255, 255, 255),
                width: 0.0,
            },
            z: 0,
        }
    }

    /// Blur/redact annotation over a rect.
    pub fn blur(rect: Rect) -> Self {
        Self {
            kind: AnnotationKind::Blur,
            rect: Some(rect),
            points: Vec::new(),
            text: String::new(),
            style: StrokeStyle {
                color: (0, 0, 0),
                width: 0.0,
            },
            z: 0,
        }
    }

    /// Hit-test: does this annotation contain point p?
    pub fn hit(&self, p: Point) -> bool {
        if let Some(r) = self.rect {
            if r.contains(p) {
                return true;
            }
        }
        // Check proximity to points (within style width + 4px).
        let tol = self.style.width + 4.0;
        self.points.iter().any(|q| {
            let dx = (q.x - p.x) as f64;
            let dy = (q.y - p.y) as f64;
            (dx * dx + dy * dy).sqrt() <= tol
        })
    }
}

/// Annotation list with z-order management.
#[derive(Debug, Default)]
pub struct AnnotationLayer {
    /// Annotations sorted by z.
    pub items: Vec<Annotation>,
}

impl AnnotationLayer {
    /// Add annotation on top.
    pub fn add(&mut self, a: Annotation) {
        let z = self.items.iter().map(|i| i.z).max().unwrap_or(0) + 1;
        let mut a = a;
        if a.z == 0 {
            a.z = z;
        }
        self.items.push(a);
        self.items.sort_by_key(|i| i.z);
    }

    /// Topmost annotation at point.
    pub fn top_at(&self, p: Point) -> Option<&Annotation> {
        self.items.iter().rev().find(|a| a.hit(p))
    }

    /// Remove annotation at index.
    pub fn remove(&mut self, idx: usize) -> Option<Annotation> {
        if idx < self.items.len() {
            Some(self.items.remove(idx))
        } else {
            None
        }
    }

    /// Count by kind.
    pub fn count(&self) -> usize {
        self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::{Point, Rect};

    #[test]
    fn test_arrow_annotation() {
        let a = Annotation::arrow(Point { x: 0, y: 0 }, Point { x: 10, y: 10 });
        assert_eq!(a.kind, AnnotationKind::Arrow);
        assert!(a.hit(Point { x: 0, y: 0 }));
        assert!(a.hit(Point { x: 10, y: 10 }));
    }

    #[test]
    fn test_rect_hit() {
        let a = Annotation::rect(
            Rect {
                x: 10,
                y: 10,
                width: 50,
                height: 50,
            },
            false,
        );
        assert!(a.hit(Point { x: 30, y: 30 }));
        assert!(!a.hit(Point { x: 100, y: 100 }));
    }

    #[test]
    fn test_z_order() {
        let mut layer = AnnotationLayer::default();
        layer.add(Annotation::text_at(Point { x: 0, y: 0 }, "first"));
        layer.add(Annotation::blur(Rect {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        }));
        assert_eq!(layer.items[0].text, "first");
        assert_eq!(layer.items[1].kind, AnnotationKind::Blur);
    }
}
