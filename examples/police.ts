// Red-blue police lights — TypeScript LED effect example
// Usage: ledjs run examples/police.ts --lib --frames 60

function update(): void {
    tick();
    const count: number = getLedCount();
    const half: number = count / 2;
    const phase: number = (_frame / 15) % 2;
    let i: number = 0;
    while (i < count) {
        if (i < half) {
            if (phase === 0) {
                led(i, 255, 0, 0);
            } else {
                led(i, 0, 0, 255);
            }
        } else {
            if (phase === 0) {
                led(i, 0, 0, 255);
            } else {
                led(i, 255, 0, 0);
            }
        }
        i++;
    }
}
