"""python make.py <a|b|c> <folder>: writes the concept's meshes."""
import importlib
import sys

from common import servo_yaw, write

name, out = sys.argv[1], sys.argv[2]
parts = importlib.import_module(f"concept_{name}").parts()
bad = [k for k, (s, _) in parts.items() if not s.isValid() or s.Volume() <= 0]
if bad:
    print("bad solids:", bad)
write(parts, out)
_ = servo_yaw
