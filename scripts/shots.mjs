// Pictures of the simulator for the README: a contact sheet of the states and a short animation.
//
//   node scripts/shots.mjs            all of it, into docs/software/img/
//   node scripts/shots.mjs --page     only one picture of the whole page
//
// For another body (docs/software/bodies.md): build for it, then run this with the same BUHO_BODY. The pictures go into that body's
// docs/software/img/, and the animation has the robot's name.
//
// Needs Google Chrome and ffmpeg. Starts its own simulator on its own port with its own folder, and stops both at the end.
import { spawn, execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const root = new URL("..", import.meta.url).pathname, body = resolve(root, process.env.BUHO_BODY || ".");
const out = join(body, "docs/software/img");
const robot = /^\[robot\][^[]*?^name\s*=\s*"([a-z]+)"/ms.exec(readFileSync(join(body, "hardware/params.toml"), "utf8"))?.[1] ?? "buho";
const work = mkdtempSync(join(tmpdir(), "buho-shots-")), port = 47_391, debug = 47_392;
const env = { ...process.env, BUHO_HOME: join(work, "home"), BUHO_PORT: String(port) };
const buho = join(root, "target/debug/buho");
const chrome = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const say = (...args) => execFileSync(buho, args, { env });

mkdirSync(out, { recursive: true });
const children = [];
const start = (...args) => { const c = spawn(...args); children.push(c); return c; };

async function until(what, f) {
  for (let i = 0; i < 100; i++) { try { const v = await f(); if (v) return v; } catch { /* not yet */ } await sleep(100); }
  throw new Error(`${what} did not start`);
}

/** The few words of the Chrome debugging protocol that are needed. */
async function browser(url, width, height) {
  start(chrome, ["--headless=new", `--remote-debugging-port=${debug}`, `--user-data-dir=${join(work, "chrome")}`, "--no-first-run", "--hide-scrollbars",
    "--use-angle=metal", `--window-size=${width},${height}`, "about:blank"], { stdio: "ignore" });
  const page = await until("Chrome", async () => (await (await fetch(`http://127.0.0.1:${debug}/json`)).json()).find((t) => t.type === "page"));
  const socket = new WebSocket(page.webSocketDebuggerUrl), waiting = new Map(), errors = [];
  await new Promise((r) => { socket.onopen = r; });
  let id = 0;
  socket.onmessage = (m) => {
    const d = JSON.parse(m.data);
    if (d.id) waiting.get(d.id)?.(d.result ?? d);
    if (d.method === "Runtime.exceptionThrown") errors.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
    if (d.method === "Log.entryAdded" && d.params.entry.level === "error") errors.push(`${d.params.entry.text} ${d.params.entry.url ?? ""}`);
  };
  const call = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); socket.send(JSON.stringify({ id, method, params })); });
  await call("Runtime.enable"); await call("Log.enable"); await call("Page.enable");
  await call("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await call("Page.navigate", { url });
  const shot = async (file) => writeFileSync(file, Buffer.from((await call("Page.captureScreenshot", { format: "png" })).data, "base64"));
  return { shot, call, errors };
}

const ff = (...args) => execFileSync("ffmpeg", ["-y", "-loglevel", "error", ...args]);

try {
  start(buho, ["sim", "--no-open"], { env, stdio: "ignore" });
  await until("the simulator", async () => (await fetch(`http://127.0.0.1:${port}/`)).ok);
  const token = readFileSync(join(work, "home/token"), "utf8").trim(), url = `http://127.0.0.1:${port}/#${token}`;
  if (process.argv.includes("--page")) {
    const b = await browser(url, 1400, 860);
    await sleep(6500);
    say("state", "needs_you", "--source", "claude/1a2b3c4d", "--icon", "question");
    await sleep(900);
    await b.shot(join(out, "simulator.png"));
    console.log("errors on the page:", b.errors);
  } else {
    const b = await browser(`${url}&shot`, 640, 640);
    await sleep(8000);
    // [name, commands, when to look, in milliseconds]
    const scenes = [
      ["idle", [], 300],
      ["working", [["state", "working", "--source", "run/build"]], 2600],
      ["needs-you", [["clear"], ["state", "needs_you", "--source", "claude/1a2b3c4d"]], 850],
      ["needs-you-waits", [], 4500],
      ["message", [["clear"], ["state", "message", "--source", "mail", "--icon", "mail", "--count", "3"]], 900],
      ["done", [["state", "done", "--source", "run/other"]], 420],
      ["failed", [["state", "failed", "--source", "run/tests"]], 1300],
      ["asleep", [["clear"], ["set", "--quiet-hours", "00:00-23:59"], ["set", "--bright", "100"]], 5200],
    ];
    const files = [];
    for (const [name, commands, wait] of scenes) {
      if (name === "done" || name === "failed") await sleep(4200);
      for (const c of commands) say(...c);
      await sleep(wait);
      files.push(join(work, `${name}.png`));
      await b.shot(files.at(-1));
    }
    ff(...files.flatMap((f) => ["-i", f]), "-filter_complex",
      `${files.map((_, i) => `[${i}]scale=480:-1:flags=lanczos,crop=480:440:0:4[s${i}]`).join(";")};${files.map((_, i) => `[s${i}]`).join("")}xstack=inputs=8:layout=0_0|w0_0|w0+w1_0|w0+w1+w2_0|0_h0|w0_h0|w0+w1_h0|w0+w1+w2_h0`,
      "-frames:v", "1", "-q:v", "3", join(out, "states.jpg"));

    // The animation: working, a question, a pat, done.
    say("set", "--quiet-hours", "off"); say("clear");
    await sleep(6000);
    const plan = [[200, ["state", "working", "--source", "run/build"]], [2600, ["state", "needs_you", "--source", "claude/1a2b3c4d"]], [7000, ["seen"]],
      [9300, ["state", "message", "--source", "mail", "--icon", "mail", "--count", "3"]], [12_800, ["move", "happy"]], [12_810, ["face", "happy", "--hold", "2"]]];
    const begin = Date.now(), frames = [];
    while (Date.now() - begin < 15_200) {
      while (plan.length && Date.now() - begin >= plan[0][0]) say(...plan.shift()[1]);
      const file = join(work, `f${String(frames.length).padStart(4, "0")}.png`);
      frames.push([file, Date.now() - begin]);
      await b.shot(file);
    }
    const list = frames.map(([f, t], i) => `file '${f}'\nduration ${(((frames[i + 1]?.[1] ?? t + 80) - t) / 1000).toFixed(3)}`).join("\n");
    writeFileSync(join(work, "list.txt"), list);
    ff("-f", "concat", "-safe", "0", "-i", join(work, "list.txt"), "-vf",
      "fps=14,crop=600:600:4:0,scale=420:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse=dither=bayer:bayer_scale=4", join(out, `${robot}.gif`));
    console.log(`${frames.length} frames; errors on the page:`, b.errors);
  }
} finally {
  for (const c of children) c.kill();
  await sleep(700);
  rmSync(work, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
