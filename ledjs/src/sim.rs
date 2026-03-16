//! LED effect simulation — compile-check and frame-by-frame execution.

use std::cell::{Cell, RefCell};

use mquickjs::vm::Interpreter;
use mquickjs::{Context, NativeFn, Value};

const DEFAULT_LED_COUNT: usize = 8;

thread_local! {
    static LED_BUF: RefCell<Vec<u8>> = RefCell::new(vec![0u8; DEFAULT_LED_COUNT * 3]);
    static LED_COUNT: Cell<usize> = Cell::new(DEFAULT_LED_COUNT);
}

fn native_set_led(
    _interp: &mut Interpreter,
    _this: Value,
    args: &[Value],
) -> Result<Value, String> {
    let idx = args.first().and_then(|v| v.to_i32()).unwrap_or(-1);
    let r = args.get(1).and_then(|v| v.to_i32()).unwrap_or(0) as u8;
    let g = args.get(2).and_then(|v| v.to_i32()).unwrap_or(0) as u8;
    let b = args.get(3).and_then(|v| v.to_i32()).unwrap_or(0) as u8;
    let count = LED_COUNT.with(|c| c.get());
    if idx < 0 || idx >= count as i32 {
        return Ok(Value::undefined());
    }
    LED_BUF.with(|buf| {
        let mut buf = buf.borrow_mut();
        let i = idx as usize;
        buf[i * 3] = r;
        buf[i * 3 + 1] = g;
        buf[i * 3 + 2] = b;
    });
    Ok(Value::undefined())
}

fn native_get_led_count(
    _interp: &mut Interpreter,
    _this: Value,
    _args: &[Value],
) -> Result<Value, String> {
    Ok(Value::int(LED_COUNT.with(|c| c.get()) as i32))
}

fn native_set_all(
    _interp: &mut Interpreter,
    _this: Value,
    args: &[Value],
) -> Result<Value, String> {
    let r = args.first().and_then(|v| v.to_i32()).unwrap_or(0) as u8;
    let g = args.get(1).and_then(|v| v.to_i32()).unwrap_or(0) as u8;
    let b = args.get(2).and_then(|v| v.to_i32()).unwrap_or(0) as u8;
    let count = LED_COUNT.with(|c| c.get());
    LED_BUF.with(|buf| {
        let mut buf = buf.borrow_mut();
        for i in 0..count {
            buf[i * 3] = r;
            buf[i * 3 + 1] = g;
            buf[i * 3 + 2] = b;
        }
    });
    Ok(Value::undefined())
}

fn init_led_buf(count: usize) {
    LED_COUNT.with(|c| c.set(count));
    LED_BUF.with(|buf| {
        let mut buf = buf.borrow_mut();
        buf.resize(count * 3, 0);
        buf.fill(0);
    });
}

fn create_context(led_count: usize) -> Context {
    init_led_buf(led_count);
    let mut ctx = Context::new(256 * 1024);
    ctx.register_native("setLed", native_set_led as NativeFn, 4);
    ctx.register_native("getLedCount", native_get_led_count as NativeFn, 0);
    ctx.register_native("setAll", native_set_all as NativeFn, 3);
    ctx
}

fn read_leds() -> Vec<[u8; 3]> {
    LED_BUF.with(|buf| {
        let buf = buf.borrow();
        let count = LED_COUNT.with(|c| c.get());
        let mut leds = Vec::with_capacity(count);
        for i in 0..count {
            leds.push([buf[i * 3], buf[i * 3 + 1], buf[i * 3 + 2]]);
        }
        leds
    })
}

/// Syntax check only — compile without executing.
/// Returns Ok(()) on success, Err(message) on compile error.
pub fn check(source: &str) -> Result<(), String> {
    let ctx = Context::new(256 * 1024);
    ctx.compile(source).map_err(|e| e.to_string())?;
    Ok(())
}

/// Simulate result after running N frames.
pub struct SimResult {
    pub frames: usize,
    pub led_count: usize,
    pub leds: Vec<[u8; 3]>,
    /// Snapshots at first, middle, and last frame
    pub snapshots: Vec<Snapshot>,
}

pub struct Snapshot {
    pub frame: usize,
    pub leds: Vec<[u8; 3]>,
}

/// Run the effect script for N frames. Evaluates the script (which should
/// define `update()`), then calls `update()` N times.
pub fn run_frames(source: &str, frames: usize, led_count: usize) -> Result<SimResult, String> {
    let mut ctx = create_context(led_count);

    // Evaluate script (defines update() and top-level state)
    ctx.eval(source).map_err(|e| e.to_string())?;

    // Compile the update() call once
    let call_update = ctx
        .compile("update();")
        .map_err(|e| format!("Failed to compile update(): {}", e))?;

    // Snapshot indices: first, middle, last
    let snapshot_indices: Vec<usize> = if frames <= 1 {
        vec![0]
    } else if frames <= 2 {
        vec![0, frames - 1]
    } else {
        vec![0, frames / 2, frames - 1]
    };
    let mut snapshots = Vec::new();

    for frame in 0..frames {
        if let Err(e) = ctx.execute(&call_update) {
            return Err(format!("Runtime error at frame {}: {}", frame, e));
        }

        if snapshot_indices.contains(&frame) {
            snapshots.push(Snapshot {
                frame,
                leds: read_leds(),
            });
        }
    }

    Ok(SimResult {
        frames,
        led_count,
        leds: read_leds(),
        snapshots,
    })
}

/// Quick functional test — compile, evaluate, and run 1 frame of update().
/// Returns Ok(()) if the script compiles and executes without error.
pub fn test_script(source: &str, led_count: usize) -> Result<(), String> {
    let mut ctx = create_context(led_count);
    ctx.eval(source).map_err(|e| e.to_string())?;
    let call_update = ctx
        .compile("update();")
        .map_err(|e| format!("update() not defined or invalid: {}", e))?;
    ctx.execute(&call_update)
        .map_err(|e| format!("Runtime error in update(): {}", e))?;
    Ok(())
}

/// Analyze effect snapshots and produce a human/LLM-readable summary.
pub fn analyze_effect(result: &SimResult) -> serde_json::Value {
    let led_count = result.led_count;

    // Check if all LEDs are black (off) in final frame
    let all_black = result.leds.iter().all(|l| l[0] == 0 && l[1] == 0 && l[2] == 0);

    // Check if all LEDs are the same color in final frame
    let all_same = result.leds.windows(2).all(|w| w[0] == w[1]);

    // Check if animation has changes between snapshots
    let has_animation = if result.snapshots.len() >= 2 {
        let first = &result.snapshots[0].leds;
        let last = &result.snapshots[result.snapshots.len() - 1].leds;
        first != last
    } else {
        false
    };

    // Count unique colors in final frame
    let mut unique_colors: Vec<[u8; 3]> = result.leds.clone();
    unique_colors.sort();
    unique_colors.dedup();
    let color_count = unique_colors.len();

    // Describe dominant colors
    let color_names: Vec<String> = unique_colors
        .iter()
        .filter(|c| c[0] > 0 || c[1] > 0 || c[2] > 0) // skip black
        .map(|c| describe_color(c[0], c[1], c[2]))
        .collect();

    // Count active (non-black) LEDs
    let active_leds = result.leds.iter().filter(|l| l[0] > 0 || l[1] > 0 || l[2] > 0).count();

    let mut warnings = Vec::new();
    if all_black {
        warnings.push("All LEDs are OFF (black) — script may not be producing visible output".to_string());
    }
    if !has_animation && result.frames > 1 {
        warnings.push("No animation detected — LED state is static across frames".to_string());
    }

    serde_json::json!({
        "led_count": led_count,
        "active_leds": active_leds,
        "all_same_color": all_same,
        "has_animation": has_animation,
        "unique_colors": color_count,
        "color_names": color_names,
        "warnings": warnings,
    })
}

/// Describe an RGB color in human-readable terms.
fn describe_color(r: u8, g: u8, b: u8) -> String {
    let max = r.max(g).max(b);
    if max == 0 {
        return "black".to_string();
    }

    // Pure or near-pure colors
    if r > 200 && g < 50 && b < 50 { return format!("red({})", r); }
    if g > 200 && r < 50 && b < 50 { return format!("green({})", g); }
    if b > 200 && r < 50 && g < 50 { return format!("blue({})", b); }
    if r > 200 && g > 200 && b < 50 { return "yellow".to_string(); }
    if r > 200 && g < 50 && b > 200 { return "magenta".to_string(); }
    if g > 200 && b > 200 && r < 50 { return "cyan".to_string(); }
    if r > 200 && g > 200 && b > 200 { return "white".to_string(); }
    if r > 150 && g > 50 && g < 150 && b < 50 { return "orange".to_string(); }

    format!("rgb({},{},{})", r, g, b)
}

/// Format LED array as JSON: [[r,g,b], ...]
pub fn leds_to_json(leds: &[[u8; 3]]) -> serde_json::Value {
    serde_json::Value::Array(
        leds.iter()
            .map(|led| serde_json::json!([led[0], led[1], led[2]]))
            .collect(),
    )
}

/// Format LED array as hex strings: ["#rrggbb", ...]
pub fn leds_to_hex(leds: &[[u8; 3]]) -> serde_json::Value {
    serde_json::Value::Array(
        leds.iter()
            .map(|led| serde_json::Value::String(format!("#{:02x}{:02x}{:02x}", led[0], led[1], led[2])))
            .collect(),
    )
}
