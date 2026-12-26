/** Against the same files as the Rust and the Python side. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { Buho, Drawing, FACES, ICONS, MOVES, PRIORITIES, SOUNDS, STATES, parseEvent } from "../src/index.ts";
import type { Command } from "../src/index.ts";

const fixture = (name: string): string => readFileSync(new URL(`../../../fixtures/${name}`, import.meta.url), "utf8");
const jsonl = (name: string): { says: string; line: Record<string, unknown> }[] =>
  fixture(name).trim().split("\n").map((l) => JSON.parse(l) as { says: string; line: Record<string, unknown> });

/** Keeps what it would send. */
class Paper extends Buho {
  sent: Command[] = [];
  override send(command: Command | Command[]): Promise<boolean> {
    this.sent.push(...[command].flat());
    return Promise.resolve(true);
  }
}

test("the lists of words are the ones of the robot", () => {
  const words = JSON.parse(fixture("words.json")) as Record<string, unknown>;
  assert.deepEqual([STATES, PRIORITIES, ICONS, FACES, MOVES, SOUNDS], ["states", "priorities", "icons", "faces", "moves", "sounds"].map((k) => words[k]));
});

test("the methods write the lines of the fixtures", async () => {
  const said: [says: string, source: string, call: (b: Buho) => Promise<unknown>][] = [
    ["A job runs", "run/build", (b) => b.working()],
    ["A job runs and may take two hours", "run/render", (b) => b.working({ ttl_s: 7200 })],
    ["Three unread messages", "mail", (b) => b.message(3, { icon: "mail" })],
    ["Finished", "run/build", (b) => b.done()],
    ["Finished badly", "run/build", (b) => b.failed({ count: 2, icon: "cross" })],
    ["Forget this source", "run/build", (b) => b.idle()],
    ["The same as a pat", "x", (b) => b.seen()],
    ["Look half left and a little up", "x", (b) => b.look(40, 10, { speed: 0.5, hold_ms: 2000 })],
    ["An expression", "x", (b) => b.face("love", 4000)],
    ["A picture and a number", "x", (b) => b.show({ icon: "mail", count: 12, hold_ms: 2500 })],
    ["A short text", "x", (b) => b.show({ icon: "clock", text: "24:59", hold_ms: 2500 })],
    ["Nod twice", "x", (b) => b.move("nod", 2)],
    ["A sound", "x", (b) => b.sound("greeting")],
    ["Stop and let go", "x", (b) => b.stop()],
  ];
  const fixtures = new Map(jsonl("commands.jsonl").map((f) => [f.says, f.line]));
  for (const [says, source, call] of said) {
    const paper = new Paper(source);
    await call(paper);
    assert.deepEqual(paper.sent, [fixtures.get(says)], says);
  }
});

test("a drawing becomes the strips of the fixture", () => {
  const strip = jsonl("commands.jsonl").find((f) => f.line["do"] === "page")?.line;
  const bytes = Buffer.from(String(strip?.["data"]), "base64");
  const d = new Drawing();
  bytes.forEach((b, x) => { for (let y = 0; y < 8; y++) d.set(x, y, (b & (1 << y)) !== 0); });
  assert.deepEqual(d.pages("left")[0], strip);
  assert.equal(d.pages("right").length, 8);
  d.set(-1, 0).set(500, 500).set(0.5, 0); // nothing happens
});

test("every event of the fixtures can be read", () => {
  const known = jsonl("events.jsonl").map((f) => parseEvent(JSON.stringify(f.line))?.ev);
  assert.deepEqual([...new Set(known.filter(Boolean))].sort(), ["report", "touch"]);
  assert.equal(parseEvent('{"ev":"from the future"}'), undefined);
});
