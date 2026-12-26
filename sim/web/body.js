// The body: the meshes of `sim/assets/` when they are there, otherwise a simple faceted one made here. Millimetres; x forward, y left, z up.

const WHITE = [0.86, 0.85, 0.82], ORANGE = [0.95, 0.13, 0.02], DARK = [0.035, 0.035, 0.038], YELLOW = [0.95, 0.55, 0.02], BLACK = [0.008, 0.008, 0.01];

/** One flat triangle: nine numbers for each corner. */
function triangle(out, a, b, c, colour) {
  const u = b.map((x, i) => x - a[i]), v = c.map((x, i) => x - a[i]);
  const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l = Math.hypot(...n);
  if (l < 1e-9) return;
  for (const p of [a, b, c]) out.push(...p, n[0] / l, n[1] / l, n[2] / l, ...colour);
}

/** Joins rings of corners. The rings go against the clock, seen from where the next ring is. */
function loft(out, rings, colour, caps = true) {
  for (let r = 0; r + 1 < rings.length; r++) {
    const [a, b] = [rings[r], rings[r + 1]];
    a.forEach((p, i) => { const j = (i + 1) % a.length; triangle(out, p, a[j], b[j], colour); triangle(out, p, b[j], b[i], colour); });
  }
  if (!caps) return;
  const [first, last] = [rings[0], rings[rings.length - 1]];
  for (let i = 1; i + 1 < first.length; i++) { triangle(out, first[0], first[i + 1], first[i], colour); triangle(out, last[0], last[i], last[i + 1], colour); }
}

const round = (n, turn, f) => Array.from({ length: n }, (_, i) => f(2 * Math.PI * (i + turn) / n));
/** A ring lying flat at height z. */
const flat = (r, z, n = 8) => round(n, 0.5, (a) => [r * Math.cos(a), r * Math.sin(a), z]);
/** A ring standing at depth x, facing forward. */
const upright = (r, x, y, z, n = 6, turn = 0) => round(n, turn, (a) => [x, y + r * Math.cos(a), z + r * Math.sin(a)]);
const box = (out, x0, x1, y0, y1, z0, z1, colour) =>
  loft(out, [z0, z1].map((z) => [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]), colour);

function simple({ axis_z: axis, eye_spacing: spacing, eye_z: eyeZ, glass_x: glass }) {
  const base = [], neck = [], head = [];
  const roof = axis - 46;
  loft(base, [flat(43, 0), flat(43, 5)], DARK);
  loft(base, [flat(43, 5), flat(47, 24), flat(42, roof)], WHITE);
  loft(base, [flat(40, roof, 24), flat(40, roof + 4, 24), flat(36, roof + 7, 24)], ORANGE);
  loft(neck, [flat(31, -39, 24), flat(31, -37, 24)], DARK);
  box(neck, -10, 11, -40, 40, -38, -31, DARK);
  for (const s of [-1, 1]) {
    const [a, b] = s > 0 ? [33, 40] : [-40, -33];
    loft(neck, [[-10, 11, -33], [-14, 15, -10], [-10, 11, 9]].map(([x0, x1, z]) => [[x0, a, z], [x1, a, z], [x1, b, z], [x0, b, z]]), DARK);
    const [y0, y1] = s > 0 ? [40, 43] : [-43, -40];
    const disc = (r, y) => round(12, 0, (t) => [r * Math.sin(t) * 1, y, r * Math.cos(t)]);
    loft(neck, [disc(9, y0), disc(8, y1)], s > 0 ? ORANGE : ORANGE);
  }
  // Skull: eight corners, wide in the middle.
  const slice = (x, w, h, c) => [[x, -w + c, -h], [x, w - c, -h], [x, w, -h + c], [x, w, h - c], [x, w - c, h], [x, -w + c, h], [x, -w, h - c], [x, -w, -h + c]];
  loft(head, [slice(-29, 19, 14, 6), slice(-18, 30, 22, 11), slice(9, 31, 23, 11), slice(glass - 1, 29, 21, 10)], WHITE);
  for (const s of [-1, 1]) {
    const y = s * spacing / 2;
    loft(head, [upright(14.5, glass - 2, y, eyeZ), upright(14.5, glass - 0.6, y, eyeZ)], BLACK);
    // A white frame round each display, open in the middle.
    const [o0, o1, i1, i0] = [upright(17, glass - 2, y, eyeZ), upright(16.2, glass + 7, y, eyeZ), upright(14, glass + 7, y, eyeZ), upright(13.4, glass - 0.4, y, eyeZ)];
    loft(head, [o0, o1, i1, i0], WHITE, false);
    // Brow blades that end in ears: three pieces, [y, lower z, upper z] at each joint.
    const brow = [[2, 5, 10], [15, 14, 20], [26, 23, 31], [33, 38, 40]];
    for (let i = 0; i < 3; i++) {
      const [[y0, l0, u0], [y1, l1, u1]] = [brow[i], brow[i + 1]];
      const ring = (x, up) => { const r = [[x, s * y0, l0 + up], [x, s * y1, l1 + up], [x, s * y1, u1 + up], [x, s * y0, u0 + up]]; return s > 0 ? r : r.toReversed(); };
      loft(head, [ring(glass + 1, 1), ring(glass + 9, 0)], ORANGE);
    }
  }
  loft(head, [upright(5.5, glass, 0, -7, 4, 0), upright(2, glass + 13, 0, -11, 4, 0)], YELLOW);
  return { base, neck, head };
}

/** Binary STL. Colours in the two spare bytes of a triangle are used when they are there: red, green, blue with 5 bits each under the highest bit. */
function readStl(buffer, colour) {
  const view = new DataView(buffer), n = view.getUint32(80, true), out = [];
  if (buffer.byteLength < 84 + n * 50) throw new Error("not a binary STL");
  for (let i = 0, at = 84; i < n; i++, at += 50) {
    const p = [0, 1, 2].map((k) => [0, 4, 8].map((o) => view.getFloat32(at + 12 + k * 12 + o, true)));
    const bits = view.getUint16(at + 48, true);
    const own = bits & 0x8000 ? [bits >> 10 & 31, bits >> 5 & 31, bits & 31].map((c) => (c / 31) ** 2.2) : colour;
    triangle(out, ...p, own);
  }
  return out;
}

/** Numbers for `Renderer.mesh`, one list for each joint frame. */
export async function body(scene) {
  if (!scene.meshes) return simple(scene);
  const colours = { base: WHITE, neck: DARK, head: WHITE };
  const load = async (name) => [name, readStl(await (await fetch(`assets/${name}.stl`)).arrayBuffer(), colours[name])];
  return Object.fromEntries(await Promise.all(Object.keys(colours).map(load)));
}
