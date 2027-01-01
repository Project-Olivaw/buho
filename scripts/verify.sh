#!/usr/bin/env bash
# Everything that can be checked without the robot.
#   scripts/verify.sh           all: about two minutes once everything was built before
#   scripts/verify.sh --quick   without the firmware and without the real programs (claude, an app with a badge)
set -euo pipefail
cd "$(dirname "$0")/.."
QUICK="${1:-}"
export PYTHONDONTWRITEBYTECODE=1

step() { printf '\n==> %s\n' "$*"; }
# One heavy job at a time, with a memory limit, on a Mac; elsewhere it runs as it is.
heavy() { if [[ "$(uname)" == Darwin ]]; then python3 hardware/print/olivaw_print/guard.py 4 1500 "$@"; else "$@"; fi; }

# Other bodies that run this software (docs/software/bodies.md), when they are checked out beside this repository.
BODIES=()
for body in ../vigia; do [[ -f "$body/hardware/params.toml" ]] && BODIES+=("$body"); done

step "one source of truth"
python3 - <<'PY'
import math, pathlib, re, sys, tomllib
read = lambda p: pathlib.Path(p).read_text()
revs = lambda text: set(re.findall(r'(olivaw-\w+)", rev = "(\w+)"', text))
problems = []
if revs(read("Cargo.toml")) != revs(read("firmware/Cargo.toml")):
    problems.append("Cargo.toml and firmware/Cargo.toml use different commits of olivaw-eyes or olivaw-voice")
# Where the page draws the displays, and where the CAD puts them.
layout, sim = read("hardware/cad/layout.py"), tomllib.loads(read("hardware/params.toml"))["sim"]
front = re.search(r"^FRAME_X = \(([\d.]+), ([\d.]+)\)", layout, re.M)
if front and not 0 < sim["glass_x_mm"] - float(front[2]) < 0.3:
    problems.append(f"[sim] glass_x_mm is {sim['glass_x_mm']}, the glass in the CAD is at {front[2]}")
z = re.search(r"^EYE_Z = EYE_BOARD_Z \+ ([\d.]+)", layout, re.M)
board = re.search(r"^EYE_BOARD_Z = ([-\d.]+)", layout, re.M)
if z and board and not math.isclose(sim["eye_z_mm"], float(z[1]) + float(board[1])):
    problems.append(f"[sim] eye_z_mm is {sim['eye_z_mm']}, in the CAD it is {float(z[1]) + float(board[1])}")
if problems:
    sys.exit("\n".join(problems))
PY

step "Rust: format, lints, tests (core, protocol, limits, daemon end to end)"
cargo fmt --check
heavy cargo clippy -q --all-targets -- -D warnings
heavy cargo test -q
for body in "${BODIES[@]}"; do
  step "the same lints and tests for the body in $body"
  BUHO_BODY="$body" heavy cargo clippy -q --all-targets -- -D warnings
  BUHO_BODY="$body" heavy cargo test -q
done
heavy cargo build -q

step "TypeScript SDK"
(cd sdk/typescript && { [[ -d node_modules ]] || pnpm install --frozen-lockfile; } && pnpm --silent verify)

step "Python SDK"
python3 -m unittest discover -s sdk/python/tests

step "integrations, each one to the simulated robot"
python3 -m unittest discover -s integrations/tests
bash -n scripts/*.sh

if [[ "$QUICK" != "--quick" ]]; then
  step "real programs: Claude Code with the plugin, a real Dock badge"
  if command -v claude >/dev/null; then claude plugin validate --strict integrations/claude-code/plugin >/dev/null; fi
  python3 integrations/tests/slow_test_real_programs.py
  if [[ -f ~/export-esp.sh ]]; then
    step "firmware for the ESP32-S2"
    # shellcheck disable=SC1090
    (source ~/export-esp.sh && cd firmware && cargo fmt --check)
    for body in "${BODIES[@]}"; do BUHO_BODY="$body" scripts/firmware.sh clippy --release -q -- -D warnings; done
    scripts/firmware.sh clippy --release -q -- -D warnings
    scripts/firmware.sh build --release -q
  else
    echo "(firmware skipped: no Xtensa toolchain)"
  fi
fi
step "all green"
