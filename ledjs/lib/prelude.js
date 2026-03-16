// ledjs standard library (prelude)
// Auto-included when using `ledjs push --lib` or `ledjs run --lib`
// All functions use integer math only (mquickjs has no floats)

// ============================================================
// Power & Brightness
// ============================================================

// Global brightness (0-255), applied by led() wrapper
var _brightness = 255;

// Max total RGB per LED (power limit, default 255)
var _maxPower = 255;

// Set global brightness (0-255)
function setBrightness(b) {
    if (b < 0) { b = 0; }
    if (b > 255) { b = 255; }
    _brightness = b;
}

// Set max RGB total per LED (power management)
// e.g. setMaxPower(255) means r+g+b <= 255
function setMaxPower(max) {
    if (max < 0) { max = 0; }
    if (max > 765) { max = 765; }
    _maxPower = max;
}

// Set LED with brightness and power limit applied
function led(i, r, g, b) {
    // Apply brightness
    r = (r * _brightness) / 255;
    g = (g * _brightness) / 255;
    b = (b * _brightness) / 255;

    // Apply power limit
    var total = r + g + b;
    if (total > _maxPower) {
        var scale = (_maxPower * 100) / total;
        r = (r * scale) / 100;
        g = (g * scale) / 100;
        b = (b * scale) / 100;
    }

    // Clamp
    if (r < 0) { r = 0; } if (r > 255) { r = 255; }
    if (g < 0) { g = 0; } if (g > 255) { g = 255; }
    if (b < 0) { b = 0; } if (b > 255) { b = 255; }

    setLed(i, r, g, b);
}

// Fill all LEDs with one color (brightness/power applied)
function fill(r, g, b) {
    var count = getLedCount();
    var i = 0;
    while (i < count) {
        led(i, r, g, b);
        i = i + 1;
    }
}

// Turn all LEDs off
function clear() {
    setAll(0, 0, 0);
}

// ============================================================
// Color Utilities (integer math)
// ============================================================

// HSV to RGB (h: 0-359, s: 0-255, v: 0-255)
// Returns array [r, g, b]
function hsvToRgb(h, s, v) {
    if (s == 0) { return [v, v, v]; }

    h = h % 360;
    if (h < 0) { h = h + 360; }

    var region = h / 60;
    var remainder = (h - (region * 60)) * 255 / 60;

    var p = (v * (255 - s)) / 255;
    var q = (v * (255 - (s * remainder) / 255)) / 255;
    var t = (v * (255 - (s * (255 - remainder)) / 255)) / 255;

    if (region == 0) { return [v, t, p]; }
    if (region == 1) { return [q, v, p]; }
    if (region == 2) { return [p, v, t]; }
    if (region == 3) { return [p, q, v]; }
    if (region == 4) { return [t, p, v]; }
    return [v, p, q];
}

// Color wheel (0-767) — smooth RGB transition
// Returns array [r, g, b]
function wheel(pos) {
    pos = pos % 768;
    if (pos < 0) { pos = pos + 768; }

    if (pos < 256) {
        return [255 - pos, pos, 0];
    }
    if (pos < 512) {
        pos = pos - 256;
        return [0, 255 - pos, pos];
    }
    pos = pos - 512;
    return [pos, 0, 255 - pos];
}

// Linear interpolation between two values (t: 0-255)
function lerp(a, b, t) {
    return a + ((b - a) * t) / 255;
}

// Lerp between two RGB colors (t: 0-255)
// Returns array [r, g, b]
function lerpColor(c1, c2, t) {
    return [
        lerp(c1[0], c2[0], t),
        lerp(c1[1], c2[1], t),
        lerp(c1[2], c2[2], t)
    ];
}

// ============================================================
// Timing Utilities (frame-based, ~60fps)
// ============================================================

// Global frame counter (auto-incremented by tick())
var _frame = 0;

// Call this at the start of update() to auto-increment frame counter
function tick() {
    _frame = _frame + 1;
    return _frame;
}

// Check if current frame is at interval (e.g. every 10 frames)
function every(interval) {
    return (_frame % interval) == 0;
}

// Convert milliseconds to frames (~60fps)
function msToFrames(ms) {
    return (ms * 60) / 1000;
}

// Check if N frames have passed since a given start frame
function elapsed(startFrame, durationFrames) {
    return (_frame - startFrame) >= durationFrames;
}

// Get progress (0-255) through a duration starting from startFrame
function progress(startFrame, durationFrames) {
    var p = ((_frame - startFrame) * 255) / durationFrames;
    if (p < 0) { p = 0; }
    if (p > 255) { p = 255; }
    return p;
}

// ============================================================
// Basic Effect Patterns
// ============================================================

// Solid color on all LEDs
function effectSolid(r, g, b) {
    fill(r, g, b);
}

// Chase effect — single dot moving along the strip
// speed: frames between steps
function effectChase(r, g, b, speed) {
    var count = getLedCount();
    var pos = (_frame / speed) % count;
    clear();
    led(pos, r, g, b);
}

// Rainbow cycle across all LEDs
// speed: color shift per frame
function effectRainbow(speed) {
    var count = getLedCount();
    var i = 0;
    while (i < count) {
        var c = wheel(_frame * speed + i * (768 / count));
        led(i, c[0], c[1], c[2]);
        i = i + 1;
    }
}

// Breathe/pulse effect — fade in and out
// period: total frames for one full cycle
// Returns brightness 0-255
function breathe(period) {
    var half = period / 2;
    var pos = _frame % period;
    if (pos < half) {
        return (pos * 255) / half;
    }
    return ((period - pos) * 255) / half;
}

// Blink effect — on/off at interval
// onFrames: frames on, offFrames: frames off
// Returns 1 or 0
function blink(onFrames, offFrames) {
    var cycle = onFrames + offFrames;
    var pos = _frame % cycle;
    if (pos < onFrames) { return 1; }
    return 0;
}

// Alternating pattern — split LEDs into groups
// groupSize: how many LEDs per group
// Returns 0 or 1 for group index at position i
function alternate(i, groupSize) {
    return ((i / groupSize) % 2);
}

// ============================================================
// Pseudo-random number generator (LCG)
// ============================================================

var _rngState = 42;

function seedRandom(s) {
    _rngState = s;
}

// Returns pseudo-random number 0 to max-1
function random(max) {
    _rngState = (_rngState * 1664525 + 1013904223) % 65536;
    if (_rngState < 0) { _rngState = 0 - _rngState; }
    return _rngState % max;
}
