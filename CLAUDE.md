# CLAUDE.md

## Project Overview

ledjs 是 PC 端 LED 灯效控制的统一 CLI 工具。原生支持 TypeScript (.ts) 和 JavaScript (.js) 灯效脚本。核心功能：验证脚本语法、模拟 LED 效果、通过 BLE 发送到 ESP32-C3 设备。

## Monorepo Structure

- **`ledjs/`** — Rust CLI binary（check/run/scan/send/push 命令）
  - `src/main.rs` — CLI 入口
  - `src/sim.rs` — LED 效果模拟（mquickjs 引擎）
  - `src/ble.rs` — BLE 通信（btleplug）
  - `src/ts.rs` — TypeScript 类型剥离器
  - `lib/prelude.js` — 标准库（亮度、颜色、时序、基础灯效）
  - `lib/ledjs.d.ts` — TypeScript 类型声明
- **`mcp/`** — Python MCP Server，委托给 ledjs CLI
- **`examples/`** — TypeScript 灯效示例
- **`.claude/skills/`** — Claude Code skill 文档

## Build & Run

```sh
cargo build --release          # 构建 ledjs CLI
cargo build                    # Debug 构建
```

## CLI Commands

```sh
ledjs check effect.ts --lib    # 语法检查 (.ts 自动类型剥离)
ledjs run effect.ts --lib --frames 30  # 模拟 → JSON stdout
ledjs scan [--timeout SEC]     # BLE 设备扫描
ledjs send effect.ts --lib     # BLE 发送
ledjs push effect.ts --lib     # check → test → run → send 流水线
```

**标志**:
- `--lib` — 注入标准库（brightness、颜色工具、基础灯效）
- `--ts` — 对 `-e` 内联代码启用 TypeScript 类型剥离
- `.ts` 文件后缀自动启用类型剥离

所有命令的正式结果输出到 stdout（JSON），进度/错误信息输出到 stderr。

## TypeScript 效果开发

**默认使用 TypeScript 生成灯效脚本。** 脚本必须定义 `function update(): void { ... }`，固件以 ~60fps 调用。

支持的语法：`let`/`const`、`for` 循环、`for...of`、`i++`、数组解构 `[r,g,b]`、浮点数、`===`、三元运算符、类型注解。

不支持：箭头函数 `=>`、模板字符串、class、import/export、async/await。

## Dependencies

- `mquickjs-rs` — JS 引擎（路径依赖 D:/projects/mquickjs-rs）
- `btleplug` — BLE 通信
- `tokio` — 异步运行时
- `serde_json` — JSON 序列化

## Skills

- `ledjs` — LED 设备控制 CLI 及 TypeScript 效果开发指南。参见 `.claude/skills/ledjs/SKILL.md`

## Git

Commit messages follow Conventional Commits: `feat`, `fix`, `docs`, `refactor`, `chore`.
