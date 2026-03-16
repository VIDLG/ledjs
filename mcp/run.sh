#!/bin/bash
# UAVLED Agent — 用自然语言控制灯效
# 直接调用本地 claude CLI，无需额外 API Key

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
CLAUDE="/c/Users/clf20/scoop/shims/claude"

cd ~ && "$CLAUDE" \
  --mcp-config "$SCRIPT_DIR/mcp.json" \
  --append-system-prompt-file "$SCRIPT_DIR/system_prompt.txt" \
  --allowedTools "mcp__uavled__validate_js" "mcp__uavled__simulate_effect" "mcp__uavled__send_to_device" "mcp__uavled__scan_devices"
