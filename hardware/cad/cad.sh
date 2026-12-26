#!/usr/bin/env bash
# Rebuilds the CAD outputs from ../params.toml and checks them. Needs uv.
#   ./cad.sh          build, then check
#   ./cad.sh build    only build        ./cad.sh check    only check
# One heavy job at a time: guard.py waits for its turn and stops a job that eats the memory.
set -euo pipefail
cd "$(dirname "$0")"
run() { python3 ../print/olivaw_print/guard.py "$1" 900 uv run -q --python 3.12 --with cadquery --with fonttools --with shapely --with trimesh --with rtree --with scipy python "$2"; }
case "${1:-all}" in
  build) run 4 build.py ;;
  check) run 4 check.py ;;
  all) run 4 build.py; run 4 check.py ;;
  *) echo "usage: ./cad.sh [build|check]"; exit 1 ;;
esac
