"""The words of the protocol, the same as in `fixtures/words.json` (a test compares them). For menus and checks."""

STATES = ("idle", "working", "done", "message", "failed", "needs_you")
PRIORITIES = ("low", "normal", "high")
ICONS = ("mail", "chat", "bell", "check", "cross", "question", "gear", "clock", "cup", "code", "calendar", "heart", "bolt", "note")
FACES = (
    "happy", "curious", "affirmative", "negative", "alarmed", "thinking", "greeting", "boot", "shutdown", "low-battery", "dizzy",
    "focus", "chatter", "neutral", "sleepy", "sleep", "surprised", "angry", "love", "off",
)
MOVES = (
    "nod", "shake", "look_up", "happy", "sulk", "sleep", "wake", "peek", "glance", "startle", "scan", "giggle", "purr", "ask", "groove",
    "proud",
)
SOUNDS = ("happy", "curious", "affirmative", "negative", "alarmed", "thinking", "greeting", "chatter")
