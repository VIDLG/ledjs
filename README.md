# ledjs

PC 端 LED 灯效控制工具。通过命令行验证、模拟、发送 JavaScript 灯效脚本到 UAVLED 设备。

## 架构

```
Claude Code / LLM
    │
    ├─ 直接调用 ledjs CLI（通过 skill）
    │   └─ ledjs check/run/scan/send/push
    │
    └─ 通过 MCP Server（mcp/mcp_server.py）
        └─ validate_js / simulate_effect / send_to_device / scan_devices
            └─ 内部委托给 ledjs CLI
                    │ BLE (btleplug)
                    ▼
            ESP32-C3 (UAVLED)
            mquickjs → RMT → SK6812 LED
```

## 目录结构

```
ledjs/
├── Cargo.toml              # Workspace root
├── ledjs/                  # Rust CLI binary
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs         # CLI 入口（check/run/scan/send/push）
│       ├── ble.rs          # BLE 通信（btleplug）
│       └── sim.rs          # LED 模拟（mquickjs）
├── mcp/                    # MCP Server（Python）
│   ├── mcp_server.py       # MCP 工具服务
│   ├── mcp.json            # Claude Code MCP 配置
│   ├── system_prompt.txt   # LLM 系统提示词
│   └── pyproject.toml
├── .claude/
│   └── skills/ledjs/       # Claude Code skill 文档
└── CLAUDE.md
```

## 快速开始

### 构建

```bash
cargo build --release
```

### CLI 用法

```bash
# 语法检查
ledjs check -e 'function update() { setAll(255,0,0); }'

# 模拟运行 10 帧
ledjs run -e 'var i=0; function update() { setLed(i%8, 255,0,0); i=i+1; }' --frames 10

# 扫描 BLE 设备
ledjs scan

# 发送脚本到设备
ledjs send -e 'function update() { setAll(0,255,0); }'

# 一键流程：检查 → 模拟 → 发送
ledjs push effect.js
```

### MCP Server

```bash
cd mcp
pip install mcp
python mcp_server.py
```

## 依赖

| 组件 | 语言 | 用途 |
|------|------|------|
| mquickjs-rs | Rust | JS 引擎（语法检查、模拟执行） |
| btleplug | Rust | BLE 通信（设备扫描、脚本发送） |
| mcp (Python) | Python | MCP 协议 SDK |

## BLE 协议

| 属性 | 值 |
|------|----|
| 设备名 | `UAVLED` |
| Service UUID | `a0e4f5e0-1234-4b56-9abc-def012345678` |
| Characteristic UUID | `a0e4f5e1-1234-4b56-9abc-def012345678` |
| 分包大小 | 18 字节 |
| 结束标记 | `\0` (0x00) |

## 相关项目

- [uavled](../uavled/) — ESP32-C3 固件
- [mquickjs-rs](D:/projects/mquickjs-rs) — 轻量级 JS 引擎
- [webfly](../webfly/) — Flutter 手机 APP
