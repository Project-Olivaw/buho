// The simulator page: draws what the simulated robot sends, and talks to the daemon like any other program.

import { body } from "./body.js";
import { Renderer, m4, quad } from "./gl.js";

const $ = (id) => document.getElementById(id);
const [token, ...flags] = location.hash.slice(1).split("&");
if (flags.includes("shot")) document.body.classList.add("shot");

/** Programs that a button plays: what they would send. */
const STATES = {
  working: { state: "working", source: "run/build" },
  needs_you: { state: "needs_you", source: "claude/1a2b3c4d", icon: "question" },
  message: { state: "message", source: "mail", icon: "mail", count: 3 },
  done: { state: "done", source: "run/build" },
  failed: { state: "failed", source: "run/build", icon: "cross", count: 2 },
  idle: null,
};
const SAYS = {
  working: "Busy", needs_you: "Needs you", message: "A message", done: "Done", failed: "Failed", idle: "Nothing to do",
};

function connect(path, on) {
  const socket = new WebSocket(`ws://${location.host}${path}`, ["buho.v1", `token.${token}`]);
  socket.binaryType = "arraybuffer";
  socket.onmessage = (m) => on(typeof m.data === "string" ? JSON.parse(m.data) : m.data);
  socket.onclose = () => {
    $("showing").textContent = "No connection";
    $("detail").textContent = "Start buho sim and open the address it prints.";
    setTimeout(() => connect(path, on), 1500);
  };
  return socket;
}

async function post(path, value) {
  const answer = await fetch(path, { method: "POST", headers: { authorization: `Bearer ${token}`, "content-type": "application/json" }, body: JSON.stringify(value) });
  return answer.json();
}

const send = (command, typed) => { log(typed, true); return post("/v1/do", command); };

function log(text, strong) {
  const line = document.createElement(strong ? "b" : "span");
  line.textContent = `${text}\n`;
  $("log").append(line);
  while ($("log").childNodes.length > 60) $("log").firstChild.remove();
  $("log").scrollTop = $("log").scrollHeight;
}

function controls(scene) {
  for (const [name, report] of Object.entries(STATES)) {
    const key = document.createElement("button");
    key.textContent = SAYS[name] === "Nothing to do" ? "Clear all" : SAYS[name];
    key.dataset.state = name;
    const extra = report ? Object.entries(report).filter(([k]) => k !== "state").map(([k, v]) => ` --${k} ${v}`).join("") : "";
    key.onclick = () => report ? send({ do: "state", ...report }, `buho state ${name}${extra}`) : send({ do: "clear" }, "buho clear");
    $("states").append(key);
  }
  for (const axis of ["yaw", "pitch"]) {
    [$(axis).min, $(axis).max] = scene[axis];
    const show = () => { $(`${axis}out`).textContent = `${$(axis).value}\u00b0`; };
    show();
    $(axis).oninput = show;
    $(axis).onchange = () => {
      const [yaw, pitch] = [Number($("yaw").value), Number($("pitch").value)];
      send({ do: "look", yaw, pitch, hold_ms: 5000 }, `buho look ${yaw} ${pitch} --hold 5`);
    };
  }
  for (const [id, names] of [["face", scene.faces], ["move", scene.moves]]) {
    $(id).append(new Option(id === "face" ? "expression" : "move", ""), ...names.map((n) => new Option(n)));
    $(id).onchange = () => {
      const name = $(id).value;
      if (name) send({ do: id, [id]: name }, `buho ${id} ${name}`);
      $(id).value = "";
    };
  }
  $("mute").onclick = () => {
    const on = $("mute").getAttribute("aria-pressed") !== "true";
    if (on) speaker ??= new AudioContext();
    $("mute").setAttribute("aria-pressed", on);
    log(`buho set --mute ${on ? "off" : "on"}`, true);
    post("/v1/settings", { mute: !on });
  };
}

let speaker;
/** The buzzer: a square wave whose pitch changes every few milliseconds. */
function play(steps) {
  if (!speaker || speaker.state !== "running") return;
  const tone = speaker.createOscillator(), gain = speaker.createGain();
  tone.type = "square";
  tone.connect(gain).connect(speaker.destination);
  let t = speaker.currentTime + 0.02;
  tone.start(t);
  for (const [hz, us, duty] of steps) {
    if (hz) tone.frequency.setValueAtTime(hz, t);
    gain.gain.setValueAtTime(hz ? 0.05 * duty / 500 : 0, t);
    t += us / 1e6;
  }
  tone.stop(t);
}

function heard(event) {
  if (event.ev === "status") {
    $("mute").setAttribute("aria-pressed", !event.settings.mute);
    if (event.report) heard(event.report);
    return;
  }
  if (event.ev === "report") {
    $("showing").textContent = event.asleep ? "Asleep" : SAYS[event.state];
    $("detail").textContent = event.source ?? (event.waiting ? `${event.waiting} seen, still open` : "");
  }
  if (event.ev !== "answer") log(JSON.stringify(event));
}

/** Two pictures of 1024 bytes, as an SSD1306 gets them. */
function dots(bytes) {
  const out = new Uint8Array(128 * 64);
  for (let page = 0; page < 8; page++) for (let x = 0; x < 128; x++) for (let b = 0; b < 8; b++) {
    if (bytes[page * 128 + x] >> b & 1) out[(page * 8 + b) * 128 + x] = 255;
  }
  return out;
}

function flatPicture(canvas, lit) {
  const context = canvas.getContext("2d"), image = context.createImageData(128, 64);
  lit.forEach((v, i) => image.data.set([v * 0.92, v * 0.97, v, 255], i * 4));
  context.putImageData(image, 0, 0);
}

async function start() {
  const scene = await (await fetch("scene.json")).json();
  controls(scene);
  const renderer = new Renderer($("view"));
  const parts = await body(scene);
  const mesh = Object.fromEntries(Object.entries(parts).map(([k, v]) => [k, renderer.mesh(v)]));
  const [w, h] = scene.lit;
  // The first row of a picture is on top, its first column on the left of the person who looks at the robot.
  const display = (side) => renderer.mesh(quad([scene.glass_x, side * scene.eye_spacing / 2 - w / 2, scene.eye_z + h / 2], [0, w, 0], [0, 0, -h]));
  // A body with one display has it in the middle, and it gets the left picture.
  const one = scene.displays === 1;
  const displays = one ? [display(0)] : [display(1), display(-1)];
  if (one) {
    $("right").parentElement.hidden = true;
    $("left").nextElementSibling.textContent = "its face";
  }
  let pose = [0, 0], light = 1;
  // Where the person sits. How far away and how high it looks are the body's own numbers; a picture for the README is taken from nearer.
  const orbit = { turn: flags.includes("shot") ? -18 : -24, up: 9 }, reach = scene.view[0] * (flags.includes("shot") ? 6 / 7 : 1);
  const draw = () => {
    const [a, e, far] = [orbit.turn * Math.PI / 180, orbit.up * Math.PI / 180, reach], at = [0, 0, scene.view[1]];
    const eye = [far * Math.cos(e) * Math.cos(a), far * Math.cos(e) * Math.sin(a), at[2] + far * Math.sin(e)];
    const neck = m4.mul(m4.move(0, 0, scene.axis_z), m4.yaw(pose[0])), head = m4.mul(neck, m4.pitch(pose[1]));
    renderer.draw(eye, at, [[mesh.base, m4.move(0, 0, 0)], [mesh.neck, neck], [mesh.head, head]], displays.map((d, i) => [d, head, i, light]));
  };
  connect("/v1/sim/ws", (data) => {
    if (!(data instanceof ArrayBuffer)) return play(data.sound);
    const view = new DataView(data), bytes = new Uint8Array(data);
    pose = [view.getFloat32(4, true), view.getFloat32(8, true)];
    light = 0.45 + 0.55 * Math.sqrt(bytes[2] / 255);
    (one ? ["left"] : ["left", "right"]).forEach((side, i) => {
      const lit = dots(bytes.subarray(12 + i * 1024, 12 + (i + 1) * 1024));
      renderer.picture(i, lit);
      flatPicture($(side), lit);
    });
    draw();
  });
  connect("/v1/ws", heard);
  hands(orbit);
}

/** Press on the robot: a hand on its head. Move while pressing: walk around it. */
function hands(orbit) {
  const view = $("view");
  let from = null, wait = 0;
  const hand = (down) => post("/v1/sim/touch", { down });
  view.onpointerdown = (e) => {
    from = { x: e.clientX, y: e.clientY, ...orbit };
    view.setPointerCapture(e.pointerId);
    // Not at once: it could become a walk.
    wait = setTimeout(() => { from.hand = true; hand(true); }, 130);
  };
  view.onpointermove = (e) => {
    if (!from || from.hand) return;
    const [dx, dy] = [e.clientX - from.x, e.clientY - from.y];
    if (!from.walk && Math.hypot(dx, dy) < 5) return;
    from.walk = true;
    clearTimeout(wait);
    orbit.turn = from.turn - dx * 0.4;
    orbit.up = Math.min(60, Math.max(-2, from.up + dy * 0.3));
  };
  view.onpointerup = view.onpointercancel = async () => {
    clearTimeout(wait);
    const short = from && !from.hand && !from.walk, held = from?.hand;
    from = null;
    if (short) { await hand(true); setTimeout(() => hand(false), 160); }
    if (held) hand(false);
  };
}

start().catch((e) => { $("showing").textContent = "This page cannot start"; $("detail").textContent = e.message; });
