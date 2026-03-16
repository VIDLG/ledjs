// Rainbow cycle effect — TypeScript LED effect example
// Usage: ledjs run examples/rainbow.ts --lib --frames 60

let frame: number = 0;

function update(): void {
    tick();
    const count: number = getLedCount();
    let i: number = 0;
    while (i < count) {
        const [r, g, b]: [number, number, number] = wheel(frame * 3 + i * (768 / count));
        led(i, r, g, b);
        i++;
    }
    frame++;
}
