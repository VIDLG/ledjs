// Purple breathe/pulse effect — TypeScript LED effect example
// Usage: ledjs run examples/breathe.ts --lib --frames 120

function update(): void {
    tick();
    const b: number = breathe(120);
    fill(b, 0, b / 2);
}
