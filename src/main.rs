//! sigmaos-tools-snap — screenshot capture CLI.

use sigmaos_tools_snap::{CaptureMode, CaptureSession, OutputFormat};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut s = CaptureSession::fullscreen(CaptureSession::default_output("/tmp"));
    for a in &args {
        match a.as_str() {
            "--region" => s.mode = CaptureMode::Region,
            "--window" => s.mode = CaptureMode::Window,
            "--jpeg" => s.format = OutputFormat::Jpeg,
            "--webp" => s.format = OutputFormat::Webp,
            _ => s.output = a.clone(),
        }
    }
    match s.validate() {
        Ok(()) => println!(
            "sigmaos-tools-snap: {} mode → {} ({})",
            match s.mode {
                CaptureMode::Fullscreen => "fullscreen",
                CaptureMode::Region => "region",
                CaptureMode::Window => "window",
                CaptureMode::DelayedFullscreen => "delayed",
            },
            s.output,
            s.format.ext()
        ),
        Err(e) => {
            eprintln!("sigmaos-tools-snap: {e}");
            std::process::exit(1);
        }
    }
}
