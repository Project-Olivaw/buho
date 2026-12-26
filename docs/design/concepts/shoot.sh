#!/usr/bin/env bash
# ./shoot.sh <job.json>: one Blender run under the memory guard. A file with "many" jobs is drawn one after the other.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GUARD="${HERE}/../../../hardware/print/olivaw_print/guard.py"
BLENDER="${BLENDER:-/Applications/Blender.app/Contents/MacOS/Blender}"
one() {
  python3 "${GUARD}" 5 1200 "${BLENDER}" -b --factory-startup -P "${HERE}/render_blender.py" -- "$1" > "${1%.json}.log" 2>&1 || { tail -20 "${1%.json}.log"; exit 1; }
}
n="$(python3 -c 'import json,sys; print(len(json.load(open(sys.argv[1])).get("many", [])))' "$1")"
[[ "$n" == 0 ]] && { one "$1"; exit 0; }
for ((i = 0; i < n; i++)); do
  python3 -c 'import json,sys; json.dump(json.load(open(sys.argv[1]))["many"][int(sys.argv[2])], open(sys.argv[3], "w"))' "$1" "$i" "${1%.json}-$i.json"
  one "${1%.json}-$i.json"
done
