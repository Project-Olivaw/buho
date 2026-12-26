#!/usr/bin/env bash
# Builds the firmware and puts it on the robot.   scripts/flash.sh [--check]
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
if [[ "${1:-}" == "--check" ]]; then
  exec uv run --quiet --no-project --with pyserial==3.5 python scripts/flash_s2.py --check
fi
scripts/firmware.sh build --release
exec uv run --quiet --no-project --with pyserial==3.5 python scripts/flash_s2.py firmware/target/xtensa-esp32s2-none-elf/release/buho-fw
