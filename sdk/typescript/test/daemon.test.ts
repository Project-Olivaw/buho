/** Against the real daemon with its simulated robot. Needs `cargo build`; without the program these tests are skipped, and say so. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import type { AddressInfo, Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { Buho, BuhoError } from "../src/index.ts";
import type { State } from "../src/index.ts";

const program = process.env["BUHO_BIN"] ?? fileURLToPath(new URL("../../../target/debug/buho", import.meta.url));
const home = mkdtempSync(join(tmpdir(), "buho-ts-"));
const hanging = new Set<Socket>();
const silent = createServer((s) => hanging.add(s)).listen(0, "127.0.0.1");
await new Promise((ready) => silent.once("listening", ready));
process.env["BUHO_HOME"] = home;
after(() => rmSync(home, { recursive: true }));

const buho = new Buho("test/ts");

async function until(ok: () => Promise<boolean>): Promise<void> {
  const end = Date.now() + 8000;
  while (!(await ok())) {
    assert.ok(Date.now() < end, "it did not happen in time");
    await new Promise((wake) => setTimeout(wake, 40));
  }
}

test("without a daemon nobody waits", async () => {
  process.env["BUHO_PORT"] = String((silent.address() as AddressInfo).port);
  for (const what of ["never used", "a daemon that hangs"]) {
    const start = performance.now();
    assert.equal(await buho.done(), false);
    assert.ok(performance.now() - start < 200, what); // the first request also loads the network code of Node
    writeFileSync(join(home, "token"), "0".repeat(64));
  }
  assert.equal(await buho.during(Promise.resolve(5)), 5);
  for (const s of hanging) s.destroy();
  silent.close();
});

test("from the SDK to the head", { skip: existsSync(program) ? false : `no ${program}` }, async () => {
  const free = createServer().listen(0, "127.0.0.1");
  await new Promise((ready) => free.once("listening", ready));
  process.env["BUHO_PORT"] = String((free.address() as AddressInfo).port);
  await new Promise((closed) => free.close(closed));
  const daemon = spawn(program, ["sim", "--no-open"], { stdio: "ignore" });
  const stop = new AbortController();
  try {
    await until(async () => (await buho.status())?.report != null);
    const shown = (state: State) => async () => (await buho.status())?.report?.state === state;
    const events: string[] = [];
    const listening = (async () => { for await (const e of buho.events(stop.signal)) events.push(e.ev); })();
    await until(async () => events.includes("status"));

    const job = buho.during(async () => { await until(shown("working")); throw new Error("mine"); });
    await assert.rejects(job, /mine/);
    await until(shown("failed"));
    assert.equal(await buho.needsYou(), true);
    await until(shown("needs_you"));
    await buho.seen();
    await until(async () => (await buho.status())?.states[0]?.seen === true);
    await buho.idle();
    assert.equal(await buho.look(30, 10), true);
    await until(async () => ((await buho.status())?.report?.yaw ?? 0) > 20);
    await assert.rejects(new Buho("Re: Your invoice").done(), (e) => e instanceof BuhoError && e.about === "source");
    assert.ok(events.includes("report"));
    stop.abort();
    await listening;
  } finally {
    stop.abort();
    daemon.kill();
  }
});
