/** The words of the protocol, the same as in `fixtures/words.json` (a test compares them). Described in `docs/software/protocol.md`. */

export const STATES = ["idle", "working", "done", "message", "failed", "needs_you"] as const;
export const PRIORITIES = ["low", "normal", "high"] as const;
export const ICONS = ["mail", "chat", "bell", "check", "cross", "question", "gear", "clock", "cup", "code", "calendar", "heart", "bolt", "note"] as const;
export const MOVES = [
  "nod", "shake", "look_up", "happy", "sulk", "sleep", "wake", "peek", "glance", "startle", "scan", "giggle", "purr", "ask", "groove", "proud",
] as const;
export const SOUNDS = ["happy", "curious", "affirmative", "negative", "alarmed", "thinking", "greeting", "chatter"] as const;
export const FACES = [
  "happy", "curious", "affirmative", "negative", "alarmed", "thinking", "greeting", "boot", "shutdown", "low-battery", "dizzy", "focus",
  "chatter", "neutral", "sleepy", "sleep", "surprised", "angry", "love", "off",
] as const;

export type State = (typeof STATES)[number];
export type Priority = (typeof PRIORITIES)[number];
export type Icon = (typeof ICONS)[number];
export type Move = (typeof MOVES)[number];
export type Sound = (typeof SOUNDS)[number];
export type Face = (typeof FACES)[number];
export type Eye = "left" | "right";

/** Extras of a state. */
export interface StateOptions {
  /** `high` comes first, `low` moves only the eyes. */
  priority?: Priority;
  /** A number to show, for example of unread messages. Never the text. */
  count?: number;
  icon?: Icon;
  /** `working` ends by itself after this time, in case your program dies. Default: 30 minutes. */
  ttl_s?: number;
}

export type Command =
  | ({ do: "state"; state: State; source: string } & StateOptions)
  | { do: "clear"; source?: string }
  | { do: "seen" | "stop" }
  /** Degrees. Positive yaw looks to the robot's left, positive pitch up. `speed` is a share of the fastest, 0 to 1. */
  | { do: "look"; yaw?: number; pitch?: number; speed?: number; hold_ms?: number }
  | { do: "face"; face: Face; hold_ms?: number }
  | { do: "show"; icon?: Icon; count?: number; text?: string; drawing?: true; hold_ms?: number }
  | { do: "page"; eye: Eye; page: number; data: string }
  | { do: "move"; move: Move; times?: number }
  | { do: "sound"; sound: Sound };

export interface Report {
  ev: "report";
  /** What the robot shows. */
  state: State;
  source?: string;
  /** Sources that wait for an answer, seen or not. */
  waiting: number;
  asleep: boolean;
  yaw: number;
  pitch: number;
  /** False: the servos have let go, the head rests. */
  servos: boolean;
  mute: boolean;
  still: boolean;
  quiet: boolean;
  up_s: number;
}

/** A hand on the head. `seen` is the number of questions that this pat marked as seen. */
export interface Touch {
  ev: "touch";
  touch: "pat" | "hold";
  seen: number;
}

export type BuhoEvent =
  | Touch
  | Report
  /** The robot was plugged in or out. */
  | { ev: "robot"; connected: boolean }
  /** Always the first one: how things are. */
  | ({ ev: "status" } & Status);

export interface Status {
  version: string;
  protocol: number;
  connected: boolean;
  sim: boolean;
  report: Report | null;
  /** What stands now, of all programs. */
  states: { source: string; state: State; seen: boolean; since_s: number }[];
}

const KNOWN: readonly string[] = ["touch", "report", "robot", "status"];

/** Reads one line of the event stream. Events of a later version, and those only for tools, give `undefined`. */
export function parseEvent(line: string): BuhoEvent | undefined {
  const value: unknown = JSON.parse(line);
  const known = typeof value === "object" && value !== null && "ev" in value && typeof value.ev === "string" && KNOWN.includes(value.ev);
  return known ? (value as BuhoEvent) : undefined;
}
