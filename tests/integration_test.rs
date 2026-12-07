//! Integration tests for sigmaos-tools-omasnap.

use sigmaos_tools_omasnap::*;

#[test]
fn test_capture_session_full() {
    let mut s = CaptureSession::fullscreen("/tmp/shot.png");
    s.monitor = Some(Monitor {
        name: "DP-1".into(),
        x: 0,
        y: 0,
        width: 2560,
        height: 1440,
        scale: 1.0,
    });
    assert_eq!(s.capture_rect().unwrap().width, 2560);
    assert!(s.validate().is_ok());
}

#[test]
fn test_annotation_workflow() {
    let mut layer = AnnotationLayer::default();
    layer.add(Annotation::rect(
        Rect {
            x: 10,
            y: 10,
            width: 100,
            height: 80,
        },
        false,
    ));
    layer.add(Annotation::arrow(
        Point { x: 0, y: 0 },
        Point { x: 50, y: 50 },
    ));
    layer.add(Annotation::text_at(Point { x: 20, y: 20 }, "note"));
    assert_eq!(layer.count(), 3);
    // Topmost at (20,20) is the text or rect — check it hits something.
    assert!(layer.top_at(Point { x: 20, y: 20 }).is_some());
}

#[test]
fn test_monitor_hit() {
    let m = Monitor {
        name: "HDMI".into(),
        x: 1920,
        y: 0,
        width: 1920,
        height: 1080,
        scale: 1.0,
    };
    assert!(m.contains(Point { x: 2000, y: 500 }));
    assert!(!m.contains(Point { x: 100, y: 500 }));
}
