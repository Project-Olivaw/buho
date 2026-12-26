#!/usr/bin/env bash
# cargo for the firmware, with the Xtensa toolchain and a memory limit.   scripts/firmware.sh build --release
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ! -f ~/export-esp.sh ]]; then
  echo "The Xtensa toolchain is missing. Once:  cargo install espup espflash --locked && espup install" >&2
  exit 1
fi
# shellcheck disable=SC1090
source ~/export-esp.sh
cd firmware
if [[ "$(uname)" == Darwin && -z "${OLIVAW_GUARD:-}" ]]; then
  exec python3 ../hardware/print/olivaw_print/guard.py 5 1500 cargo "$@"
fi
exec cargo "$@"
