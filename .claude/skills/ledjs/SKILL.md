# ledjs — LED Effect Device Control CLI

LED 灯效控制命令行工具。验证、模拟、发送 TypeScript/JavaScript 灯效脚本到 UAVLED ESP32-C3 设备。

**原生支持 .ts 文件** — 自动剥离类型注解，无需 Node.js/tsc。

## CLI Reference

所有需要源码的命令支持：
- **文件**: `ledjs check effect.ts`（.ts 自动类型剥离）
- **内联**: `ledjs check -e 'CODE'`（加 `--ts` 启用类型剥离）
- **`--lib`**: 注入标准库（brightness、颜色工具、基础灯效）

### `ledjs check` — 语法检查

```bash
ledjs check effect.ts --lib
ledjs check -e 'function update() { setAll(255,0,0); }'
```

**stdout** (成功): `{"ok":true}`
**stderr** (失败): `{"ok":false,"error":"..."}`

### `ledjs run` — 模拟运行

```bash
ledjs run effect.ts --lib --frames 10 --led-count 8
```

**参数**:
- `--frames N` — 模拟帧数（默认 5）
- `--led-count N` — LED 数量（默认 8）

**stdout**: JSON 含 `leds_hex`、`snapshots`、`summary`

**关键字段**:
- `summary.color_names` — 确认颜色匹配用户意图
- `summary.has_animation` — 确认是否有动画
- `summary.warnings` — 检查全黑、无动画等警告
- `leds_hex` — 最终 LED 颜色（十六进制）

### `ledjs scan` — BLE 设备扫描

```bash
ledjs scan --timeout 10
```

### `ledjs send` — BLE 发送

```bash
ledjs send effect.ts --lib --device DC:06:75:F7:70:18
```

### `ledjs push` — 一键验证+发送

```bash
ledjs push effect.ts --lib
```

流水线：check → test(1帧) → run(10帧+摘要) → send

## TypeScript 效果开发

### 脚本模板

```typescript
// effect.ts — 使用 --lib 时可直接调用标准库函数
let frame: number = 0;

function update(): void {
    tick();
    const count: number = getLedCount();
    let i: number = 0;
    while (i < count) {
        const [r, g, b]: [number, number, number] = hsvToRgb(
            (frame * 2 + i * 45) % 360, 255, 255
        );
        led(i, r, g, b);
        i++;
    }
    frame++;
}
```

### 支持的语法

| 语法 | 示例 |
|------|------|
| `let` / `const` | `let x: number = 0;` |
| `for` 循环 | `for (let i = 0; i < n; i++)` |
| `for...of` | `for (const x of arr)` |
| `i++` / `i--` | `i++; count--;` |
| `+=` `-=` `*=` | `x += 1;` |
| 数组解构 | `const [r, g, b] = hsvToRgb(...)` |
| 浮点数 | `let x = 3.14;` |
| `===` / `!==` | `if (x === 0)` |
| 三元运算符 | `let v = x > 0 ? x : 0;` |
| 类型注解 | `: number`, `: void`, `: [number, number, number]` |

### 不支持的语法（避免使用）

| 不支持 | 替代写法 |
|--------|----------|
| 箭头函数 `=>` | `function` 声明 |
| 模板字符串 `` ` `` | 字符串 `+` 拼接 |
| `class` | 普通函数 + 对象 |
| `import` / `export` | 所有函数全局可用 |
| `async` / `await` | 同步编程 |

### 原生 API

| 函数 | 说明 |
|------|------|
| `setLed(i, r, g, b)` | 设置单个 LED（index, r/g/b: 0-255） |
| `getLedCount()` | 返回 LED 数量 |
| `setAll(r, g, b)` | 所有 LED 设为同色 |

### 标准库函数（需 `--lib`）

**亮度/功率**:
- `setBrightness(b)` — 全局亮度 (0-255)
- `setMaxPower(max)` — 最大 RGB 总和（功率限制）
- `led(i, r, g, b)` — 带亮度/功率限制的 setLed
- `fill(r, g, b)` — 填充所有 LED
- `clear()` — 关闭所有 LED

**颜色**:
- `hsvToRgb(h, s, v)` → `[r, g, b]` (h: 0-359, s/v: 0-255)
- `wheel(pos)` → `[r, g, b]` (pos: 0-767, 平滑 RGB 过渡)
- `lerp(a, b, t)` — 线性插值 (t: 0-255)
- `lerpColor(c1, c2, t)` → `[r, g, b]` — 颜色插值

**时序**:
- `tick()` — 递增帧计数器，在 update() 开头调用
- `every(interval)` — 每 N 帧为 true
- `breathe(period)` → 0-255 呼吸波形
- `blink(on, off)` → 0 或 1

**随机**:
- `random(max)` → 0 到 max-1
- `seedRandom(s)` — 设置随机种子

## 典型工作流

1. **生成 .ts 脚本**: 根据用户描述生成 TypeScript 灯效脚本
2. **写入文件**: 将脚本写入 `effect.ts`
3. **语法检查**: `ledjs check effect.ts --lib`
4. **效果模拟**: `ledjs run effect.ts --lib --frames 30`
   - 确认 `summary.color_names` 匹配用户要求
   - 确认 `summary.has_animation` 匹配是否需要动画
   - 确认 `summary.warnings` 为空
5. **如有问题**: 修复脚本，回到步骤 3
6. **发送设备**: `ledjs push effect.ts --lib`

## 示例

### 彩虹流动 (rainbow.ts)
```typescript
function update(): void {
    tick();
    const count: number = getLedCount();
    let i: number = 0;
    while (i < count) {
        const [r, g, b] = wheel(_frame * 3 + i * (768 / count));
        led(i, r, g, b);
        i++;
    }
}
```

### 红蓝警灯 (police.ts)
```typescript
function update(): void {
    tick();
    const count: number = getLedCount();
    const half: number = count / 2;
    const phase: number = (_frame / 15) % 2;
    let i: number = 0;
    while (i < count) {
        if (i < half) {
            led(i, phase === 0 ? 255 : 0, 0, phase === 0 ? 0 : 255);
        } else {
            led(i, phase === 0 ? 0 : 255, 0, phase === 0 ? 255 : 0);
        }
        i++;
    }
}
```

### 呼吸灯 (breathe.ts)
```typescript
function update(): void {
    tick();
    const b: number = breathe(120);
    fill(b, 0, b / 2);
}
```
