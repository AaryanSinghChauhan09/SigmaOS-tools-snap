//! sigmaos-tools-snap CLI — screenshot capture planning + SVG annotation export.
//!
//! Commands:
//!   capture [opts] <output>     validate a capture session (no Wayland needed)
//!   svg <spec-file> <out.svg>   render annotations described by spec-file to SVG
//!
//! Spec format (one annotation per line, `#` comments):
//!   arrow x1 y1 x2 y2
//!   rect x y w h [filled]
//!   text x y "content"
//!   blur x y w h
//!   view W H                      canvas size (default 1920x1080)

use sigmaos_tools_snap::annotate::AnnotationLayer;
use sigmaos_tools_snap::capture::{CaptureMode, CaptureSession, OutputFormat};
use sigmaos_tools_snap::export::write_svg;
use sigmaos_tools_snap::region::{Point, Rect};
use sigmaos_tools_snap::Annotation;
use std::process::ExitCode;

fn parse_point(x: &str, y: &str) -> Result<Point, String> {
    Ok(Point {
        x: x.parse().map_err(|_| format!("bad x: {x}"))?,
        y: y.parse().map_err(|_| format!("bad y: {y}"))?,
    })
}

fn parse_rect(x: &str, y: &str, w: &str, h: &str) -> Result<Rect, String> {
    Ok(Rect {
        x: x.parse().map_err(|_| format!("bad x: {x}"))?,
        y: y.parse().map_err(|_| format!("bad y: {y}"))?,
        width: w.parse().map_err(|_| format!("bad w: {w}"))?,
        height: h.parse().map_err(|_| format!("bad h: {h}"))?,
    })
}

fn build_layer(spec: &str) -> Result<(AnnotationLayer, Rect), String> {
    let mut layer = AnnotationLayer::default();
    let mut view = Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    for raw in spec.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let toks: Vec<&str> = line.split_whitespace().collect();
        match toks[0] {
            "view" => {
                if toks.len() != 3 {
                    return Err("view needs W H".into());
                }
                view.width = toks[1].parse().map_err(|_| "bad view w")?;
                view.height = toks[2].parse().map_err(|_| "bad view h")?;
            }
            "arrow" => {
                if toks.len() != 5 {
                    return Err("arrow needs x1 y1 x2 y2".into());
                }
                layer.add(Annotation::arrow(
                    parse_point(toks[1], toks[2])?,
                    parse_point(toks[3], toks[4])?,
                ));
            }
            "rect" => {
                if toks.len() < 5 {
                    return Err("rect needs x y w h [filled]".into());
                }
                let filled = toks.get(5) == Some(&"filled");
                layer.add(Annotation::rect(
                    parse_rect(toks[1], toks[2], toks[3], toks[4])?,
                    filled,
                ));
            }
            "text" => {
                if toks.len() < 4 {
                    return Err("text needs x y \"content\"".into());
                }
                // Re-join tokens 3.. to allow unquoted text with spaces.
                let content = toks[3..].join(" ").trim_matches('"').to_string();
                layer.add(Annotation::text_at(parse_point(toks[1], toks[2])?, content));
            }
            "blur" => {
                if toks.len() != 5 {
                    return Err("blur needs x y w h".into());
                }
                layer.add(Annotation::blur(parse_rect(
                    toks[1], toks[2], toks[3], toks[4],
                )?));
            }
            other => return Err(format!("unknown spec line: {other}")),
        }
    }
    Ok((layer, view))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("svg") => {
            let (Some(spec_path), Some(out)) = (args.get(1), args.get(2)) else {
                eprintln!("usage: sigmaos-tools-snap svg <spec-file> <out.svg>");
                return ExitCode::from(2);
            };
            let spec = match std::fs::read_to_string(spec_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("sigmaos-tools-snap: {spec_path}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let (layer, view) = match build_layer(&spec) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("sigmaos-tools-snap: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match write_svg(&layer, view, out) {
                Ok(()) => {
                    println!("wrote {out} ({} annotations)", layer.count());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-tools-snap: {out}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("capture") | None => {
            let rest: Vec<String> = if args.first().map(String::as_str) == Some("capture") {
                args[1..].to_vec()
            } else {
                args.clone()
            };
            let mut s = CaptureSession::fullscreen(CaptureSession::default_output("/tmp"));
            let mut positional = Vec::new();
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--region" => s.mode = CaptureMode::Region,
                    "--window" => s.mode = CaptureMode::Window,
                    "--delayed" => s.mode = CaptureMode::DelayedFullscreen,
                    "--jpeg" => s.format = OutputFormat::Jpeg,
                    "--webp" => s.format = OutputFormat::Webp,
                    "--output" => {
                        i += 1;
                        if let Some(v) = rest.get(i) {
                            s.output = v.clone();
                        }
                    }
                    other => positional.push(other.to_string()),
                }
                i += 1;
            }
            if let Some(p) = positional.first() {
                s.output = p.clone();
            }
            match s.validate() {
                Ok(()) => {
                    println!(
                        "sigmaos-tools-snap: capture plan → {} ({})",
                        s.output,
                        s.format.ext()
                    );
                    println!("note: live capture requires a Wayland session + grim");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-tools-snap: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(other) => {
            eprintln!("sigmaos-tools-snap: unknown command: {other}");
            eprintln!("usage: sigmaos-tools-snap <capture|svg> ...");
            ExitCode::from(2)
        }
    }
}
