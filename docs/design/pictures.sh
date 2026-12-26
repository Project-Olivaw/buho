#!/usr/bin/env bash
# The rendered pictures of docs/design/img. Needs uv and Blender; one job at a time, on the CPU.
#   ./pictures.sh concepts   the sheet with the three concepts
#   ./pictures.sh owl        the chosen design, from hardware/cad
set -euo pipefail
cd "$(dirname "$0")"
WORK="${WORK:-$(mktemp -d)}"
PY=(uv run -q --python 3.12 --with cadquery --with fonttools --with shapely python)
PIL=(uv run -q --python 3.12 --with pillow python)
mkdir -p img
case "${1:-owl}" in
  concepts)
    for c in a b c; do
      (cd concepts && "${PY[@]}" make.py "$c" "$WORK/$c")
      python3 jobs.py concept "$WORK" "$c" > "$WORK/$c.json"
      concepts/shoot.sh "$WORK/$c.json"
    done
    "${PIL[@]}" concepts/sheet.py "$WORK" img/concepts.jpg ;;
  owl)
    (cd ../../hardware/cad && "${PY[@]}" picture_meshes.py "$WORK/owl")
    for shot in hero views poses; do
      python3 jobs.py "$shot" "$WORK" > "$WORK/$shot.json"
      concepts/shoot.sh "$WORK/$shot.json"
    done
    "${PIL[@]}" jobs.py join "$WORK" img ;;
esac
