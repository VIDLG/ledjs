// ledjs type declarations for TypeScript LED effects
// Use with: tsc --target ES5 -p tsconfig.led.json effect.ts

// ============================================================
// Native API (provided by mquickjs firmware)
// ============================================================

/** Set a single LED color by index (0-based). r/g/b: 0-255 */
declare function setLed(i: number, r: number, g: number, b: number): void;

/** Get the total number of LEDs on the strip */
declare function getLedCount(): number;

/** Set all LEDs to the same color */
declare function setAll(r: number, g: number, b: number): void;

// ============================================================
// Prelude standard library (included with --lib flag)
// ============================================================

// --- Power & Brightness ---

/** Set global brightness (0-255). Applied by led() wrapper. */
declare function setBrightness(b: number): void;

/** Set max RGB total per LED for power management. e.g. 255 means r+g+b <= 255 */
declare function setMaxPower(max: number): void;

/** Set LED with brightness and power limit applied */
declare function led(i: number, r: number, g: number, b: number): void;

/** Fill all LEDs with one color (brightness/power applied) */
declare function fill(r: number, g: number, b: number): void;

/** Turn all LEDs off */
declare function clear(): void;

// --- Color Utilities ---

/** HSV to RGB. h: 0-359, s: 0-255, v: 0-255. Returns [r, g, b] */
declare function hsvToRgb(h: number, s: number, v: number): [number, number, number];

/** Color wheel (0-767) — smooth RGB transition. Returns [r, g, b] */
declare function wheel(pos: number): [number, number, number];

/** Linear interpolation between two values (t: 0-255) */
declare function lerp(a: number, b: number, t: number): number;

/** Lerp between two RGB colors (t: 0-255). Returns [r, g, b] */
declare function lerpColor(
    c1: [number, number, number],
    c2: [number, number, number],
    t: number
): [number, number, number];

// --- Timing Utilities ---

/** Global frame counter (auto-incremented by tick()) */
declare var _frame: number;

/** Increment and return frame counter. Call at start of update(). */
declare function tick(): number;

/** Check if current frame is at interval (e.g. every 10 frames) */
declare function every(interval: number): boolean;

/** Convert milliseconds to frames (~60fps) */
declare function msToFrames(ms: number): number;

/** Check if N frames have passed since startFrame */
declare function elapsed(startFrame: number, durationFrames: number): boolean;

/** Get progress (0-255) through a duration starting from startFrame */
declare function progress(startFrame: number, durationFrames: number): number;

// --- Basic Effect Patterns ---

/** Solid color on all LEDs */
declare function effectSolid(r: number, g: number, b: number): void;

/** Chase effect — single dot moving along the strip. speed: frames between steps */
declare function effectChase(r: number, g: number, b: number, speed: number): void;

/** Rainbow cycle across all LEDs. speed: color shift per frame */
declare function effectRainbow(speed: number): void;

/** Breathe/pulse effect. period: total frames for one cycle. Returns brightness 0-255 */
declare function breathe(period: number): number;

/** Blink effect — on/off at interval. Returns 1 or 0 */
declare function blink(onFrames: number, offFrames: number): number;

/** Alternating pattern — returns 0 or 1 for group index at position i */
declare function alternate(i: number, groupSize: number): number;

// --- Random ---

/** Seed the pseudo-random number generator */
declare function seedRandom(s: number): void;

/** Returns pseudo-random number 0 to max-1 */
declare function random(max: number): number;
