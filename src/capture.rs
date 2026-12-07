//! Capture session — what to capture, where it goes.

use crate::region::{Monitor, Region};
use crate::OmasnapError;

/// Capture mode (upstream omasnap shortcuts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureMode {
    /// Entire screen (all monitors combined or focused monitor).
    Fullscreen,
    /// User-drawn region.
    Region,
    /// Active window.
    Window,
    /// Delayed fullscreen (for opening menus).
    DelayedFullscreen,
}

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// PNG (lossless, default).
    Png,
    /// JPEG (lossy, smaller).
    Jpeg,
    /// WebP.
    Webp,
}

impl OutputFormat {
    /// File extension.
    pub fn ext(&self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }
    /// MIME type.
    pub fn mime(&self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// A capture session: mode + resolved region + output path.
#[derive(Debug, Clone)]
pub struct CaptureSession {
    /// Capture mode.
    pub mode: CaptureMode,
    /// Resolved region (set after user selects).
    pub region: Option<Region>,
    /// Target monitor (for Fullscreen on multi-monitor).
    pub monitor: Option<Monitor>,
    /// Output file path.
    pub output: String,
    /// Output format.
    pub format: OutputFormat,
    /// Delay before capture (seconds, for DelayedFullscreen).
    pub delay_secs: u32,
}

impl CaptureSession {
    /// Fullscreen capture to `output`.
    pub fn fullscreen(output: impl Into<String>) -> Self {
        Self {
            mode: CaptureMode::Fullscreen,
            region: None,
            monitor: None,
            output: output.into(),
            format: OutputFormat::Png,
            delay_secs: 0,
        }
    }

    /// Region capture.
    pub fn region(region: Region, output: impl Into<String>) -> Self {
        Self {
            mode: CaptureMode::Region,
            region: Some(region),
            monitor: None,
            output: output.into(),
            format: OutputFormat::Png,
            delay_secs: 0,
        }
    }

    /// Resolve the pixel rect to capture.
    pub fn capture_rect(&self) -> Result<crate::region::Rect, OmasnapError> {
        match self.mode {
            CaptureMode::Region => self
                .region
                .map(|r| r.rect)
                .ok_or(OmasnapError::InvalidRegion(
                    "region mode but no region set".into(),
                )),
            CaptureMode::Fullscreen => {
                self.monitor
                    .as_ref()
                    .map(|m| m.rect())
                    .ok_or(OmasnapError::InvalidRegion(
                        "fullscreen needs monitor info".into(),
                    ))
            }
            CaptureMode::Window | CaptureMode::DelayedFullscreen => {
                Err(OmasnapError::InvalidRegion(
                    "window/delayed capture requires compositor query".into(),
                ))
            }
        }
    }

    /// Validate the session.
    pub fn validate(&self) -> Result<(), OmasnapError> {
        if self.output.is_empty() {
            return Err(OmasnapError::InvalidRegion("empty output path".into()));
        }
        if self.mode == CaptureMode::Region {
            let r = self.capture_rect()?;
            if r.width == 0 || r.height == 0 {
                return Err(OmasnapError::InvalidRegion("empty region".into()));
            }
        }
        Ok(())
    }

    /// Default output filename: `Screenshot YYYY-MM-DD HH-MM-SS.png`.
    pub fn default_output(dir: &str) -> String {
        // Simple timestamp via SystemTime.
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("{dir}/screenshot-{secs}.png")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::{rect_from_points, Point, Rect};

    #[test]
    fn test_fullscreen_needs_monitor() {
        let s = CaptureSession::fullscreen("/tmp/x.png");
        assert!(s.capture_rect().is_err()); // no monitor set
        let mut s2 = s.clone();
        s2.monitor = Some(Monitor {
            name: "eDP-1".into(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
        });
        let r = s2.capture_rect().unwrap();
        assert_eq!(r.width, 1920);
    }

    #[test]
    fn test_region_capture() {
        let reg = Region {
            rect: rect_from_points(Point { x: 100, y: 100 }, Point { x: 500, y: 400 }),
        };
        let s = CaptureSession::region(reg, "/tmp/r.png");
        let r = s.capture_rect().unwrap();
        assert_eq!(r.width, 400);
        assert_eq!(r.height, 300);
        assert!(s.validate().is_ok());
    }

    #[test]
    fn test_format_ext() {
        assert_eq!(OutputFormat::Png.ext(), "png");
        assert_eq!(OutputFormat::Jpeg.mime(), "image/jpeg");
    }
}
