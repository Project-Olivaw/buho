import { Drawing } from "./drawing.ts";
import { findDaemon } from "./home.ts";
import { parseEvent } from "./protocol.ts";
import type { BuhoEvent, Command, Face, Icon, Move, Sound, State, StateOptions, Status } from "./protocol.ts";

/** The daemon understood the request and refused it: a mistake in the program. That nobody is there is not an error, see {@link Buho.send}. */
export class BuhoError extends Error {
  override name = "BuhoError";
  /** The field that is wrong, for example `source`. */
  readonly about: string | undefined;

  constructor(message: string, about?: string) {
    super(message);
    this.about = about;
  }
}

/** The rule for every integration: nobody waits for a robot. */
const POLITE_MS = 80;

/**
 * One source of events, for example `new Buho("deploy")`.
 *
 * Every method gives `true` when the daemon took it and `false` when there is no daemon or no robot, after 80 ms at most. You can ignore it.
 */
export class Buho {
  readonly source: string;

  /** Small letters, digits and `. _ - /`. The part before `/` groups: `clear("ci/")` forgets everything of `ci/...`. */
  constructor(source: string) {
    this.source = source;
  }

  /** Busy. Ends by itself after `ttl_s`, by default 30 minutes. */
  working(options?: StateOptions): Promise<boolean> {
    return this.state("working", options);
  }

  /** A person has to answer. Stays until another state of the same source, or a pat on the head. */
  needsYou(options?: StateOptions): Promise<boolean> {
    return this.state("needs_you", options);
  }

  /** Finished well. If `working` lasted less than ten seconds, only the eyes react. */
  done(options?: StateOptions): Promise<boolean> {
    return this.state("done", options);
  }

  failed(options?: StateOptions): Promise<boolean> {
    return this.state("failed", options);
  }

  /** Something arrived. Send how many, never what. */
  message(count?: number, options?: StateOptions): Promise<boolean> {
    return this.state("message", { ...options, ...(count === undefined ? {} : { count }) });
  }

  /** Nothing any more from this source. */
  idle(): Promise<boolean> {
    return this.state("idle");
  }

  state(state: State, options: StateOptions = {}): Promise<boolean> {
    return this.send({ do: "state", state, source: this.source, ...options });
  }

  /** Shows that a job runs, then how it ended. Gives and throws what the job gives and throws. */
  async during<T>(job: Promise<T> | (() => Promise<T>), options?: StateOptions): Promise<T> {
    void this.working(options);
    try {
      const result = await (typeof job === "function" ? job() : job);
      await this.done();
      return result;
    } catch (error) {
      await this.failed();
      throw error;
    }
  }

  /** Turns the head, in degrees. Positive yaw is the robot's left, positive pitch is up. The robot keeps its own limits. */
  look(yaw: number, pitch: number, options: { speed?: number; hold_ms?: number } = {}): Promise<boolean> {
    return this.send({ do: "look", yaw, pitch, ...options });
  }

  face(face: Face, hold_ms?: number): Promise<boolean> {
    return this.send({ do: "face", face, ...(hold_ms === undefined ? {} : { hold_ms }) });
  }

  move(move: Move, times = 1): Promise<boolean> {
    return this.send({ do: "move", move, times });
  }

  sound(sound: Sound): Promise<boolean> {
    return this.send({ do: "sound", sound });
  }

  /** An icon on one eye, a number or up to five characters on the other. */
  show(what: { icon?: Icon; count?: number; text?: string; hold_ms?: number }): Promise<boolean> {
    return this.send({ do: "show", ...what });
  }

  /** Your own pictures instead of the eyes. */
  draw(left: Drawing, right: Drawing = left, hold_ms = 4000): Promise<boolean> {
    return this.send([...left.pages("left"), ...right.pages("right"), { do: "show", drawing: true, hold_ms }]);
  }

  /** The same as a pat on the head. */
  seen(): Promise<boolean> {
    return this.send({ do: "seen" });
  }

  /** Ends what `look`, `face`, `show`, `draw` and `move` started. */
  stop(): Promise<boolean> {
    return this.send({ do: "stop" });
  }

  /** Any command of `docs/software/protocol.md`, or up to 32 of them. Throws {@link BuhoError} only for a mistake in the command. */
  async send(command: Command | Command[]): Promise<boolean> {
    let response: Response;
    let answer: { error?: string; about?: string; robot?: boolean };
    try {
      const daemon = await findDaemon();
      if (!daemon) return false;
      response = await fetch(`${daemon.base}/do`, {
        method: "POST",
        headers: { authorization: `Bearer ${daemon.token}`, "content-type": "application/json" },
        body: JSON.stringify(command),
        signal: AbortSignal.timeout(POLITE_MS),
      });
      answer = (await response.json()) as typeof answer;
    } catch {
      return false;
    }
    if (response.status === 400) throw new BuhoError(answer.error ?? "refused", answer.about);
    return response.ok;
  }

  /** How things are now, or `undefined` without a daemon. */
  async status(): Promise<Status | undefined> {
    try {
      const daemon = await findDaemon();
      if (!daemon) return undefined;
      const headers = { authorization: `Bearer ${daemon.token}` };
      const response = await fetch(`${daemon.base}/status`, { headers, signal: AbortSignal.timeout(3000) });
      return response.ok ? ((await response.json()) as Status) : undefined;
    } catch {
      return undefined;
    }
  }

  /**
   * Pats, reports and plugs, for ever: `for await (const e of buho.events()) if (e.ev === "touch") ...`
   * Waits for a daemon that is not there yet, and connects again when it was away. End it with `break` or with the signal.
   */
  async *events(signal?: AbortSignal): AsyncGenerator<BuhoEvent, void, undefined> {
    while (!signal?.aborted) {
      try {
        const daemon = await findDaemon();
        if (daemon) {
          const init = { headers: { authorization: `Bearer ${daemon.token}` }, ...(signal ? { signal } : {}) };
          const response = await fetch(`${daemon.base}/events`, init);
          if (response.ok && response.body) for await (const line of lines(response.body)) {
            const event = parseEvent(line);
            if (event) yield event;
          }
        }
      } catch {
        // The daemon stopped. It may come back.
      }
      if (!signal?.aborted) await new Promise((wake) => setTimeout(wake, 1000));
    }
  }
}

async function* lines(body: ReadableStream<Uint8Array>): AsyncGenerator<string, void, undefined> {
  const decoder = new TextDecoder();
  let rest = "";
  for await (const bytes of body) {
    const parts = (rest + decoder.decode(bytes, { stream: true })).split("\n");
    rest = parts.pop() ?? "";
    yield* parts.filter((p) => p !== "");
  }
}

