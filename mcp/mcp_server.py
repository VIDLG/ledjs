#!/usr/bin/env python3
"""UAVLED MCP Server — 为 Claude CLI 提供灯效工具。

所有功能委托给 ledjs CLI (Rust):
  ledjs check  — 语法检查
  ledjs run    — 模拟运行
  ledjs send   — BLE 发送
  ledjs scan   — BLE 扫描
"""

import json
import subprocess
import os
import sys
import asyncio

from mcp.server import Server
from mcp.server.stdio import stdio_server
from mcp.types import Tool, TextContent

# ledjs binary path — workspace root is parent of mcp/
REPO_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LEDJS_BIN = os.path.join(REPO_DIR, "target", "release", "ledjs")
if os.name == "nt":
    LEDJS_BIN += ".exe"

# Fallback to debug build
if not os.path.exists(LEDJS_BIN):
    LEDJS_BIN = os.path.join(REPO_DIR, "target", "debug", "ledjs")
    if os.name == "nt":
        LEDJS_BIN += ".exe"

server = Server("uavled")


@server.list_tools()
async def list_tools():
    return [
        Tool(
            name="validate_js",
            description="验证 JavaScript 灯效脚本是否符合 mquickjs 语法。编译并执行一帧 update() 以确认脚本正确。",
            inputSchema={
                "type": "object",
                "properties": {
                    "code": {
                        "type": "string",
                        "description": "要验证的 JavaScript 灯效脚本完整源码",
                    }
                },
                "required": ["code"],
            },
        ),
        Tool(
            name="simulate_effect",
            description="模拟运行灯效脚本若干帧，返回关键帧的 LED RGB 颜色快照。用于预览效果。",
            inputSchema={
                "type": "object",
                "properties": {
                    "code": {
                        "type": "string",
                        "description": "JavaScript 灯效脚本完整源码",
                    },
                    "frames": {
                        "type": "integer",
                        "description": "模拟帧数，默认 120（约2秒）",
                        "default": 120,
                    },
                },
                "required": ["code"],
            },
        ),
        Tool(
            name="send_to_device",
            description="通过 BLE 将 JS 灯效脚本发送到 UAVLED 设备。自动扫描连接。",
            inputSchema={
                "type": "object",
                "properties": {
                    "code": {
                        "type": "string",
                        "description": "要发送的 JavaScript 灯效脚本完整源码",
                    }
                },
                "required": ["code"],
            },
        ),
        Tool(
            name="scan_devices",
            description="扫描附近 BLE 设备，查找 UAVLED 是否在线。",
            inputSchema={
                "type": "object",
                "properties": {},
            },
        ),
    ]


@server.call_tool()
async def call_tool(name: str, arguments: dict):
    if name == "validate_js":
        result = _validate_js(arguments["code"])
    elif name == "simulate_effect":
        result = _simulate_effect(arguments["code"], arguments.get("frames", 120))
    elif name == "send_to_device":
        result = _send_to_device(arguments["code"])
    elif name == "scan_devices":
        result = _scan_devices()
    else:
        result = {"error": f"Unknown tool: {name}"}
    return [TextContent(type="text", text=json.dumps(result, ensure_ascii=False))]


def _validate_js(code: str) -> dict:
    try:
        result = subprocess.run(
            [LEDJS_BIN, "check", "-e", code],
            capture_output=True,
            text=True,
            timeout=10,
        )
        # check outputs JSON to stdout on success, stderr on failure
        output = result.stdout.strip() or result.stderr.strip()
        if output:
            data = json.loads(output)
            # Normalize to validate_js format
            if "ok" in data:
                return {"valid": data["ok"], "error": data.get("error")}
            return data
        return {"valid": result.returncode == 0}
    except FileNotFoundError:
        return {"valid": False, "error": f"ledjs not found at {LEDJS_BIN}"}
    except Exception as e:
        return {"valid": False, "error": str(e)}


def _simulate_effect(code: str, frames: int = 120) -> dict:
    try:
        result = subprocess.run(
            [LEDJS_BIN, "run", "-e", code, "--frames", str(frames)],
            capture_output=True,
            text=True,
            timeout=30,
        )
        output = result.stdout.strip() or result.stderr.strip()
        if output:
            return json.loads(output)
        if result.returncode != 0:
            return {"success": False, "error": f"Process error: {result.stderr}"}
        return {"success": False, "error": "No output"}
    except FileNotFoundError:
        return {"success": False, "error": f"ledjs not found at {LEDJS_BIN}"}
    except Exception as e:
        return {"success": False, "error": str(e)}


def _scan_devices() -> dict:
    try:
        result = subprocess.run(
            [LEDJS_BIN, "scan"],
            capture_output=True,
            text=True,
            timeout=15,
        )
        output = result.stdout.strip() or result.stderr.strip()
        if output:
            return json.loads(output)
        return {"found": False, "error": "No output"}
    except FileNotFoundError:
        return {"found": False, "error": f"ledjs not found at {LEDJS_BIN}"}
    except Exception as e:
        return {"found": False, "error": str(e)}


def _send_to_device(code: str) -> dict:
    try:
        result = subprocess.run(
            [LEDJS_BIN, "send", "-e", code],
            capture_output=True,
            text=True,
            timeout=30,
        )
        output = result.stdout.strip() or result.stderr.strip()
        if output:
            return json.loads(output)
        if result.returncode != 0:
            return {"success": False, "error": f"Process error: {result.stderr}"}
        return {"success": False, "error": "No output"}
    except FileNotFoundError:
        return {"success": False, "error": f"ledjs not found at {LEDJS_BIN}"}
    except Exception as e:
        return {"success": False, "error": str(e)}


async def main():
    async with stdio_server() as streams:
        await server.run(
            streams[0], streams[1], server.create_initialization_options()
        )


if __name__ == "__main__":
    asyncio.run(main())
