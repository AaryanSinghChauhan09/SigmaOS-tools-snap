//! SigmaOS tools-sigmaos-tools-snap component.
//!
//! Rust implementation of `AaryanSinghChauhan09/omasnap`: native Wayland screenshot and
//! annotation editor for SigmaOS/Hyprland (upstream: C++/Quickshell).
//!
//! This port implements the capture + annotation domain model: screen
//! geometry, capture regions/modes, annotation objects (arrow, rect,
//! text, blur, highlight), and export planning — the logic upstream's
//! QML editor keeps in C++ models.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod annotate;
pub mod capture;
pub mod error;
pub mod export;
pub mod region;

pub use annotate::{Annotation, AnnotationKind, AnnotationLayer, StrokeStyle};
pub use capture::{CaptureMode, CaptureSession, OutputFormat};
pub use error::OmasnapError;
pub use export::{render_svg, write_svg};
pub use region::{Monitor, Point, Rect, Region};
