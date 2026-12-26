// A small WebGL renderer: flat triangles with a colour each, two glowing displays and a floor. Nothing is loaded from the network.

const RAD = Math.PI / 180;

/** 4 x 4 matrices as 16 numbers, column by column. */
export const m4 = {
  mul(a, b) {
    const o = new Float32Array(16);
    for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k];
    return o;
  },
  move: (x, y, z) => new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1]),
  /** Round z, against the clock seen from above. */
  yaw(deg) {
    const c = Math.cos(deg * RAD), s = Math.sin(deg * RAD);
    return new Float32Array([c, s, 0, 0, -s, c, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  },
  /** Positive looks up: x turns towards z. */
  pitch(deg) {
    const c = Math.cos(deg * RAD), s = Math.sin(deg * RAD);
    return new Float32Array([c, 0, s, 0, 0, 1, 0, 0, -s, 0, c, 0, 0, 0, 0, 1]);
  },
  view(eye, at) {
    const norm = (v) => { const l = Math.hypot(...v); return v.map((x) => x / l); };
    const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    const f = norm([at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]]), r = norm(cross(f, [0, 0, 1])), u = cross(r, f);
    return new Float32Array([r[0], u[0], -f[0], 0, r[1], u[1], -f[1], 0, r[2], u[2], -f[2], 0, -dot(r, eye), -dot(u, eye), dot(f, eye), 1]);
  },
  lens(fov, aspect, near, far) {
    const f = 1 / Math.tan(fov * RAD / 2);
    return new Float32Array([f / aspect, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, 2 * far * near / (near - far), 0]);
  },
};

const VERTEX = `
attribute vec3 pos, normal, colour;
uniform mat4 model, camera;
varying vec3 n, c, w;
varying vec2 uv;
void main() {
  vec4 p = model * vec4(pos, 1.0);
  w = p.xyz; n = mat3(model) * normal; c = colour; uv = colour.xy;
  gl_Position = camera * p;
}`;
const SOLID = `
precision mediump float;
varying vec3 n, c, w;
uniform vec3 eye;
uniform vec4 glow;
void main() {
  vec3 N = normalize(n), V = normalize(eye - w);
  float key = max(dot(N, normalize(vec3(0.55, -0.5, 0.75))), 0.0);
  float fill = max(dot(N, normalize(vec3(0.5, 0.9, 0.15))), 0.0);
  float rim = pow(1.0 - max(dot(N, V), 0.0), 3.0);
  float shine = pow(max(dot(N, normalize(V + normalize(vec3(0.55, -0.5, 0.75)))), 0.0), 40.0);
  vec3 light = mix(vec3(0.17, 0.15, 0.14), vec3(0.30, 0.31, 0.34), N.z * 0.5 + 0.5) + key * vec3(0.92, 0.88, 0.82) + fill * vec3(0.10, 0.20, 0.24);
  vec3 col = c * light + shine * 0.18 + rim * vec3(0.10, 0.12, 0.13);
  gl_FragColor = vec4(pow(col, vec3(0.4545)), 1.0);
}`;
const FLOOR = `
precision mediump float;
varying vec3 w;
void main() {
  float d = length(w.xy);
  float shade = 1.0 - 0.75 * smoothstep(64.0, 26.0, d);
  vec3 near = mix(vec3(0.23, 0.20, 0.17), vec3(0.16, 0.22, 0.25), smoothstep(-120.0, 160.0, w.y));
  vec3 col = near * shade * smoothstep(430.0, 60.0, d) + vec3(0.0070, 0.0062, 0.0046);
  gl_FragColor = vec4(pow(col, vec3(0.4545)), 1.0);
}`;
const SCREEN = `
precision mediump float;
varying vec2 uv;
uniform sampler2D dots;
uniform float light;
void main() {
  float on = texture2D(dots, uv).r * light;
  gl_FragColor = vec4(vec3(0.012, 0.013, 0.016) + on * vec3(0.90, 0.97, 1.0), 1.0);
}`;

export class Renderer {
  constructor(canvas) {
    this.canvas = canvas;
    const gl = this.gl = canvas.getContext("webgl", { antialias: true, preserveDrawingBuffer: true });
    if (!gl) throw new Error("this browser has no WebGL");
    this.solid = this.program(SOLID); this.floor = this.program(FLOOR); this.screen = this.program(SCREEN);
    this.ground = this.mesh(quad([-600, -600, 0], [1200, 0, 0], [0, 1200, 0]));
    this.textures = [0, 1].map(() => {
      const t = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
      for (const [k, v] of [["WRAP_S", "CLAMP_TO_EDGE"], ["WRAP_T", "CLAMP_TO_EDGE"], ["MIN_FILTER", "LINEAR"], ["MAG_FILTER", "LINEAR"]]) {
        gl.texParameteri(gl.TEXTURE_2D, gl[`TEXTURE_${k}`], gl[v]);
      }
      return t;
    });
    gl.enable(gl.DEPTH_TEST);
  }

  program(fragment) {
    const gl = this.gl, p = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, fragment]]) {
      const s = gl.createShader(type);
      gl.shaderSource(s, text); gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
      gl.attachShader(p, s);
    }
    ["pos", "normal", "colour"].forEach((name, i) => gl.bindAttribLocation(p, i, name));
    gl.linkProgram(p);
    return { p, at: (name) => gl.getUniformLocation(p, name) };
  }

  /** `data`: nine numbers for each corner: place, normal, colour. */
  mesh(data) {
    const gl = this.gl, buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(data), gl.STATIC_DRAW);
    return { buffer, n: data.length / 9 };
  }

  /** 128 x 64 bytes, 0 or 255, the first row on top. */
  picture(i, dots) {
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.textures[i]);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.LUMINANCE, 128, 64, 0, gl.LUMINANCE, gl.UNSIGNED_BYTE, dots);
  }

  /** `parts`: [mesh, matrix]; `screens`: [mesh, matrix, texture, light]. */
  draw(eye, at, parts, screens) {
    const gl = this.gl, ratio = Math.min(devicePixelRatio || 1, 2);
    const [w, h] = [this.canvas.clientWidth * ratio | 0, this.canvas.clientHeight * ratio | 0];
    if (this.canvas.width !== w || this.canvas.height !== h) [this.canvas.width, this.canvas.height] = [w, h];
    gl.viewport(0, 0, w, h);
    gl.clearColor(0.105, 0.098, 0.086, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    // A narrow window looks from further away, so that the ears stay inside.
    const camera = m4.mul(m4.lens(w < h ? 30 * h / w : 30, w / h, 20, 2000), m4.view(eye, at));
    const use = ({ p, at: uniform }) => { gl.useProgram(p); gl.uniformMatrix4fv(uniform("camera"), false, camera); return uniform; };
    let u = use(this.floor);
    this.one(this.ground, u, m4.move(0, 0, 0));
    u = use(this.solid);
    gl.uniform3fv(u("eye"), eye);
    for (const [mesh, matrix] of parts) this.one(mesh, u, matrix);
    u = use(this.screen);
    for (const [mesh, matrix, i, light] of screens) {
      gl.bindTexture(gl.TEXTURE_2D, this.textures[i]);
      gl.uniform1f(u("light"), light);
      this.one(mesh, u, matrix);
    }
  }

  one(mesh, uniform, matrix) {
    const gl = this.gl;
    gl.uniformMatrix4fv(uniform("model"), false, matrix);
    gl.bindBuffer(gl.ARRAY_BUFFER, mesh.buffer);
    for (let i = 0; i < 3; i++) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 36, i * 12); }
    gl.drawArrays(gl.TRIANGLES, 0, mesh.n);
  }
}

/** A rectangle whose colour is its place on a picture: (0, 0) is the corner at `o`. */
export function quad(o, a, b) {
  const corner = (u, v) => [0, 1, 2].map((i) => o[i] + a[i] * u + b[i] * v).concat([0, 0, 1], [u, v, 0]);
  return [[0, 0], [1, 0], [1, 1], [0, 0], [1, 1], [0, 1]].flatMap(([u, v]) => corner(u, v));
}
