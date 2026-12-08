//! SVG export — render the annotation layer to scalable vector markup.
//!
//! Upstream omasnap flattens annotations into the screenshot; this port
//! exports the annotation layer as an SVG overlay (viewBox matching the
//! capture rect) so callers can composite it over the image.

use crate::annotate::{Annotation, AnnotationKind, AnnotationLayer};
use crate::region::Rect;

/// Render the annotation layer to SVG markup.
pub fn render_svg(layer: &AnnotationLayer, view: Rect) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\">\n",
        view.x, view.y, view.width, view.height, view.width, view.height
    ));
    for a in &layer.items {
        s.push_str(&render_annotation(a));
    }
    s.push_str("</svg>\n");
    s
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn color(c: (u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

fn render_annotation(a: &Annotation) -> String {
    let stroke = color(a.style.color);
    let sw = a.style.width.max(1.0);
    match a.kind {
        AnnotationKind::Arrow => {
            let (from, to) = (a.points[0], a.points[1]);
            format!(
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"{}\" marker-end=\"url(#arrow)\"/>\n",
                from.x, from.y, to.x, to.y, stroke, sw
            )
        }
        AnnotationKind::Rect => {
            let Some(r) = a.rect else {
                return String::new();
            };
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/>\n",
                r.x, r.y, r.width, r.height, stroke, sw
            )
        }
        AnnotationKind::RectFill => {
            let Some(r) = a.rect else {
                return String::new();
            };
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" fill-opacity=\"0.3\"/>\n",
                r.x, r.y, r.width, r.height, stroke
            )
        }
        AnnotationKind::Pen => {
            let pts: Vec<String> = a
                .points
                .iter()
                .map(|p| format!("{},{}", p.x, p.y))
                .collect();
            format!(
                "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>\n",
                pts.join(" "), stroke, sw
            )
        }
        AnnotationKind::Text => {
            let p = a.points[0];
            format!(
                "<text x=\"{}\" y=\"{}\" fill=\"{}\" font-size=\"16\" font-family=\"sans-serif\">{}</text>\n",
                p.x, p.y, color(a.style.color), esc(&a.text)
            )
        }
        AnnotationKind::Blur => {
            let Some(r) = a.rect else {
                return String::new();
            };
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#000\" fill-opacity=\"0.7\"/>\n",
                r.x, r.y, r.width, r.height
            )
        }
        AnnotationKind::Highlight => {
            let Some(r) = a.rect else {
                return String::new();
            };
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#ff0\" fill-opacity=\"0.3\"/>\n",
                r.x, r.y, r.width, r.height
            )
        }
        AnnotationKind::Badge => {
            let p = a.points[0];
            format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"12\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" fill=\"#fff\" font-size=\"14\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
                p.x, p.y, stroke, p.x, p.y + 5, esc(&a.text)
            )
        }
    }
}

/// Write SVG to a file.
pub fn write_svg(layer: &AnnotationLayer, view: Rect, path: &str) -> std::io::Result<()> {
    std::fs::write(path, render_svg(layer, view))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::annotate::Annotation;
    use crate::region::Point;

    #[test]
    fn test_render_arrow_and_rect() {
        let mut layer = AnnotationLayer::default();
        layer.add(Annotation::arrow(
            Point { x: 0, y: 0 },
            Point { x: 100, y: 100 },
        ));
        layer.add(Annotation::rect(
            Rect {
                x: 10,
                y: 10,
                width: 50,
                height: 50,
            },
            false,
        ));
        let svg = render_svg(
            &layer,
            Rect {
                x: 0,
                y: 0,
                width: 200,
                height: 200,
            },
        );
        assert!(svg.contains("<svg"));
        assert!(svg.contains("<line"));
        assert!(svg.contains("<rect"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn test_text_escaping() {
        let mut layer = AnnotationLayer::default();
        layer.add(Annotation::text_at(Point { x: 5, y: 5 }, "a<b>&\"c"));
        let svg = render_svg(
            &layer,
            Rect {
                x: 0,
                y: 0,
                width: 100,
                height: 100,
            },
        );
        assert!(svg.contains("a&lt;b&gt;&amp;&quot;c"));
    }
}
