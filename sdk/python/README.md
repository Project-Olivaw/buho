# Python SDK

Python 3.9 or later, only the standard library. Works with the robot and with `buho sim`.

```python
from buho import Buho

buho = Buho("training")
with buho.during():      # busy, then happy or sad
    train()
```

It is not on PyPI yet. From a clone: `pip install ./sdk/python`, or copy the folder `buho`, it has no dependencies.

- **Report what happened:** `working`, `needs_you`, `done`, `failed`, `message(count)`, `idle`. The robot decides how that looks.
- **Or play:** `look`, `face`, `move`, `show`, `sound`, `draw(Drawing.of("#..#", "....", "####", scale=12))`, `stop`.
- **Listen:** `for e in buho.events(): if e["ev"] == "touch": ...`. It connects again by itself.
- **Nothing waits.** Every method gives `False` after 80 ms at most when nobody is there. Only a mistake in your command raises (`BuhoError`, with the field in `about`).

`PYTHONPATH=. python3 examples/hello.py`. Tests: `python3 -m unittest discover -s tests`.
