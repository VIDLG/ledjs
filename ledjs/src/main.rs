//! ledjs — LED effect CLI
//!
//! Validate, simulate, and send JS scripts to UAVLED devices.
//!
//! Usage: ledjs <command> [options]
//!
//! Commands:
//!   check  <file|-e EXPR>              Syntax check (JSON output)
//!   run    <file|-e EXPR> [options]    Simulate N frames
//!   scan   [--timeout SEC]             Scan for BLE devices
//!   send   <file|-e EXPR> [--device ADDR]  Send script via BLE
//!   read   [--device ADDR]             Read current script from device
//!   push   <file|-e EXPR> [--device ADDR]  check + test + run + send

mod ble;
mod sim;
mod ts;

use std::process;

/// Standard library (prelude.js) embedded at compile time
const PRELUDE: &str = include_str!("../lib/prelude.js");

/// Prepend the standard library to user source code
fn with_lib(source: &str) -> String {
    let mut combined = String::with_capacity(PRELUDE.len() + source.len() + 2);
    combined.push_str(PRELUDE);
    combined.push('\n');
    combined.push_str(source);
    combined
}

/// Check if args contain --lib flag
fn has_lib_flag(args: &[String]) -> bool {
    args.iter().any(|a| a == "--lib")
}

/// Check if args contain --ts flag
fn has_ts_flag(args: &[String]) -> bool {
    args.iter().any(|a| a == "--ts")
}

/// Filter out --lib and --ts from args
fn strip_flags(args: &[String]) -> Vec<String> {
    args.iter()
        .filter(|a| !matches!(a.as_str(), "--lib" | "--ts"))
        .cloned()
        .collect()
}

fn print_help() {
    println!("ledjs — LED effect CLI");
    println!();
    println!("Usage: ledjs <command> [options]");
    println!();
    println!("Commands:");
    println!("  check  <file|-e EXPR>                 Syntax check (JSON output)");
    println!("  run    <file|-e EXPR> [--frames N]    Simulate N frames (default: 5)");
    println!("         [--led-count N]                LED count (default: 8)");
    println!("  scan   [--timeout SEC]                Scan for BLE devices");
    println!("  send   <file|-e EXPR> [--device ADDR] Send script via BLE");
    println!("  read   [--device ADDR]                Read current script from device");
    println!("  push   <file|-e EXPR> [--device ADDR] check → test → run → send");
    println!();
    println!("Options:");
    println!("  -e EXPR       Evaluate inline expression");
    println!("  --lib         Include standard library (brightness, power limit, effects)");
    println!("  -h, --help    Show this help");
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < '\x20' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Source resolution result.
struct SourceResult {
    source: String,
    /// Original file path (if loaded from file), used to detect .ts extension.
    file_path: Option<String>,
}

/// Get source code from args: either -e EXPR or a file path.
fn get_source(args: &[String], start: usize) -> Result<(SourceResult, usize), String> {
    let mut i = start;
    while i < args.len() {
        match args[i].as_str() {
            "-e" | "--eval" => {
                i += 1;
                if i >= args.len() {
                    return Err("-e requires an expression".to_string());
                }
                return Ok((
                    SourceResult { source: args[i].clone(), file_path: None },
                    i + 1,
                ));
            }
            s if !s.starts_with('-') => {
                let source = std::fs::read_to_string(s)
                    .map_err(|e| format!("Error reading {}: {}", s, e))?;
                return Ok((
                    SourceResult { source, file_path: Some(s.to_string()) },
                    i + 1,
                ));
            }
            _ => i += 1,
        }
    }
    Err("No source provided. Use -e EXPR or specify a file.".to_string())
}

/// Process source code: strip TS types if needed, prepend prelude if --lib.
fn process_source(result: &SourceResult, is_ts: bool, use_lib: bool) -> String {
    let is_ts = is_ts
        || result
            .file_path
            .as_ref()
            .map_or(false, |p| p.ends_with(".ts"));

    let source = if is_ts {
        ts::strip_types(&result.source)
    } else {
        result.source.clone()
    };

    if use_lib { with_lib(&source) } else { source }
}

fn cmd_check(args: &[String]) {
    let use_lib = has_lib_flag(args);
    let is_ts = has_ts_flag(args);
    let args = strip_flags(args);
    let result = match get_source(&args, 0) {
        Ok((r, _)) => r,
        Err(e) => {
            eprintln!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&e));
            process::exit(1);
        }
    };
    let source = process_source(&result, is_ts, use_lib);

    match sim::check(&source) {
        Ok(()) => {
            println!("{{\"ok\":true}}");
        }
        Err(e) => {
            eprintln!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&e));
            process::exit(1);
        }
    }
}

fn cmd_run(args: &[String]) {
    let use_lib = has_lib_flag(args);
    let is_ts = has_ts_flag(args);
    let mut frames: usize = 5;
    let mut led_count: usize = 8;
    let mut src_result: Option<SourceResult> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("{{\"error\":\"--frames requires a number\"}}");
                    process::exit(1);
                }
                frames = args[i].parse().unwrap_or(5);
            }
            "--led-count" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("{{\"error\":\"--led-count requires a number\"}}");
                    process::exit(1);
                }
                led_count = args[i].parse().unwrap_or(8);
            }
            "-e" | "--eval" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("{{\"error\":\"-e requires an expression\"}}");
                    process::exit(1);
                }
                src_result = Some(SourceResult {
                    source: args[i].clone(),
                    file_path: None,
                });
            }
            "--lib" | "--ts" => {} // handled above
            s if !s.starts_with('-') && src_result.is_none() => {
                match std::fs::read_to_string(s) {
                    Ok(content) => {
                        src_result = Some(SourceResult {
                            source: content,
                            file_path: Some(s.to_string()),
                        });
                    }
                    Err(e) => {
                        let json = serde_json::json!({"error": format!("Error reading {}: {}", args[i], e)});
                        eprintln!("{}", json);
                        process::exit(1);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }

    let src_result = match src_result {
        Some(r) => r,
        None => {
            eprintln!("{{\"error\":\"No source provided. Use -e EXPR or specify a file.\"}}");
            process::exit(1);
        }
    };

    let source = process_source(&src_result, is_ts, use_lib);

    match sim::run_frames(&source, frames, led_count) {
        Ok(result) => {
            let summary = sim::analyze_effect(&result);
            let snapshots: Vec<serde_json::Value> = result
                .snapshots
                .iter()
                .map(|s| {
                    serde_json::json!({
                        "frame": s.frame,
                        "leds": sim::leds_to_json(&s.leds),
                    })
                })
                .collect();

            let json = serde_json::json!({
                "success": true,
                "frames": result.frames,
                "led_count": result.led_count,
                "leds": sim::leds_to_json(&result.leds),
                "leds_hex": sim::leds_to_hex(&result.leds),
                "snapshots": snapshots,
                "summary": summary,
            });
            println!("{}", json);
        }
        Err(e) => {
            let json = serde_json::json!({"success": false, "error": e});
            eprintln!("{}", json);
            process::exit(1);
        }
    }
}

fn cmd_scan(args: &[String]) {
    let mut timeout_secs: u64 = 5;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--timeout" {
            i += 1;
            if i < args.len() {
                timeout_secs = args[i].parse().unwrap_or(5);
            }
        }
        i += 1;
    }

    let rt = tokio::runtime::Runtime::new().unwrap();
    let result = rt.block_on(async {
        ble::scan(Some(std::time::Duration::from_secs(timeout_secs))).await
    });

    match result {
        Ok(devices) => {
            if devices.is_empty() {
                let json = serde_json::json!({"found": false, "devices": []});
                println!("{}", json);
            } else {
                let device_list: Vec<serde_json::Value> = devices
                    .iter()
                    .map(|d| serde_json::json!({"name": d.name, "address": d.address}))
                    .collect();
                let json = serde_json::json!({
                    "found": true,
                    "devices": device_list,
                });
                println!("{}", json);
            }
        }
        Err(e) => {
            let json = serde_json::json!({"found": false, "error": e});
            eprintln!("{}", json);
            process::exit(1);
        }
    }
}

fn cmd_send(args: &[String]) {
    let use_lib = has_lib_flag(args);
    let is_ts = has_ts_flag(args);
    let mut device_addr: Option<String> = None;
    let mut src_result: Option<SourceResult> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--device" => {
                i += 1;
                if i < args.len() {
                    device_addr = Some(args[i].clone());
                }
            }
            "-e" | "--eval" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("{{\"success\":false,\"error\":\"-e requires an expression\"}}");
                    process::exit(1);
                }
                src_result = Some(SourceResult {
                    source: args[i].clone(),
                    file_path: None,
                });
            }
            "--lib" | "--ts" => {}
            s if !s.starts_with('-') && src_result.is_none() => {
                match std::fs::read_to_string(s) {
                    Ok(content) => {
                        src_result = Some(SourceResult {
                            source: content,
                            file_path: Some(s.to_string()),
                        });
                    }
                    Err(e) => {
                        let json = serde_json::json!({"success": false, "error": format!("{}", e)});
                        eprintln!("{}", json);
                        process::exit(1);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }

    let src_result = match src_result {
        Some(r) => r,
        None => {
            eprintln!("{{\"success\":false,\"error\":\"No source provided\"}}");
            process::exit(1);
        }
    };

    let source = process_source(&src_result, is_ts, use_lib);

    let rt = tokio::runtime::Runtime::new().unwrap();
    let result = rt.block_on(async {
        ble::send_to_device(&source, device_addr.as_deref()).await
    });

    match result {
        Ok(r) => {
            let json = serde_json::json!({
                "success": true,
                "bytes_sent": r.bytes_sent,
                "chunks": r.chunks,
            });
            println!("{}", json);
        }
        Err(e) => {
            let json = serde_json::json!({"success": false, "error": e});
            eprintln!("{}", json);
            process::exit(1);
        }
    }
}

fn cmd_read(args: &[String]) {
    let mut device_addr: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--device" {
            i += 1;
            if i < args.len() {
                device_addr = Some(args[i].clone());
            }
        }
        i += 1;
    }

    let rt = tokio::runtime::Runtime::new().unwrap();
    let result = rt.block_on(async {
        ble::read_from_device(device_addr.as_deref()).await
    });

    match result {
        Ok(data) => {
            let json = serde_json::json!({
                "success": true,
                "data": data,
            });
            println!("{}", json);
        }
        Err(e) => {
            let json = serde_json::json!({"success": false, "error": e});
            eprintln!("{}", json);
            process::exit(1);
        }
    }
}

fn cmd_push(args: &[String]) {
    let use_lib = has_lib_flag(args);
    let is_ts = has_ts_flag(args);
    let mut device_addr: Option<String> = None;
    let mut src_result: Option<SourceResult> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--device" => {
                i += 1;
                if i < args.len() {
                    device_addr = Some(args[i].clone());
                }
            }
            "-e" | "--eval" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("{{\"success\":false,\"error\":\"-e requires an expression\"}}");
                    process::exit(1);
                }
                src_result = Some(SourceResult {
                    source: args[i].clone(),
                    file_path: None,
                });
            }
            "--lib" | "--ts" => {}
            s if !s.starts_with('-') && src_result.is_none() => {
                match std::fs::read_to_string(s) {
                    Ok(content) => {
                        src_result = Some(SourceResult {
                            source: content,
                            file_path: Some(s.to_string()),
                        });
                    }
                    Err(e) => {
                        let json = serde_json::json!({"success": false, "error": format!("{}", e)});
                        eprintln!("{}", json);
                        process::exit(1);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }

    let src_result = match src_result {
        Some(r) => r,
        None => {
            eprintln!("{{\"success\":false,\"error\":\"No source provided\"}}");
            process::exit(1);
        }
    };

    let source = process_source(&src_result, is_ts, use_lib);

    // Step 1: Check syntax
    eprint!("Step 1/4: Checking syntax... ");
    if let Err(e) = sim::check(&source) {
        let json = serde_json::json!({"success": false, "step": "check", "error": e});
        eprintln!("\n{}", json);
        process::exit(1);
    }
    eprintln!("OK");

    // Step 2: Functional test (1 frame — catches runtime errors)
    eprint!("Step 2/4: Testing update()... ");
    if let Err(e) = sim::test_script(&source, 8) {
        let json = serde_json::json!({"success": false, "step": "test", "error": e});
        eprintln!("\n{}", json);
        process::exit(1);
    }
    eprintln!("OK");

    // Step 3: Simulate and analyze effect
    eprint!("Step 3/4: Simulating effect (10 frames)... ");
    match sim::run_frames(&source, 10, 8) {
        Ok(result) => {
            let summary = sim::analyze_effect(&result);
            eprintln!("OK");
            eprintln!(
                "  Final LEDs: {}",
                result
                    .leds
                    .iter()
                    .map(|l| format!("#{:02x}{:02x}{:02x}", l[0], l[1], l[2]))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            if let Some(colors) = summary.get("color_names").and_then(|v| v.as_array()) {
                if !colors.is_empty() {
                    let names: Vec<&str> = colors.iter().filter_map(|v| v.as_str()).collect();
                    eprintln!("  Colors: {}", names.join(", "));
                }
            }
            if let Some(anim) = summary.get("has_animation").and_then(|v| v.as_bool()) {
                eprintln!("  Animation: {}", if anim { "yes" } else { "static" });
            }
            if let Some(warnings) = summary.get("warnings").and_then(|v| v.as_array()) {
                for w in warnings {
                    if let Some(msg) = w.as_str() {
                        eprintln!("  WARNING: {}", msg);
                    }
                }
            }
        }
        Err(e) => {
            let json = serde_json::json!({"success": false, "step": "run", "error": e});
            eprintln!("\n{}", json);
            process::exit(1);
        }
    }

    // Step 4: Send to device
    eprint!("Step 4/4: Sending to device... ");
    let rt = tokio::runtime::Runtime::new().unwrap();
    let result = rt.block_on(async {
        ble::send_to_device(&source, device_addr.as_deref()).await
    });

    match result {
        Ok(r) => {
            eprintln!("OK");
            let json = serde_json::json!({
                "success": true,
                "bytes_sent": r.bytes_sent,
                "chunks": r.chunks,
            });
            println!("{}", json);
        }
        Err(e) => {
            let json = serde_json::json!({"success": false, "step": "send", "error": e});
            eprintln!("\n{}", json);
            process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        print_help();
        process::exit(0);
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
        }
        "check" => cmd_check(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "scan" => cmd_scan(&args[1..]),
        "send" => cmd_send(&args[1..]),
        "read" => cmd_read(&args[1..]),
        "push" => cmd_push(&args[1..]),
        other => {
            eprintln!("Unknown command: {}", other);
            eprintln!("Run 'ledjs --help' for usage.");
            process::exit(1);
        }
    }
}
