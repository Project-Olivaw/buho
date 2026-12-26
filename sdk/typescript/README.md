# TypeScript SDK

Node 22.18 or later, no dependencies. Works with the robot and with `buho sim`.

```ts
import { Buho } from "buho-sdk";

const buho = new Buho("deploy");
await buho.during(async () => deploy());   // busy, then happy or sad
await buho.needsYou();                     // looks at you until you pat it
```

It is not on npm yet. From a clone: `pnpm install && pnpm build` here, then `pnpm add ../buho/sdk/typescript` in your project.

- **Report what happened:** `working`, `needsYou`, `done`, `failed`, `message(count)`, `idle`. The robot decides how that looks.
- **Or play:** `look`, `face`, `move`, `show`, `sound`, `draw(Drawing.from([...], 7))`, `stop`.
- **Listen:** `for await (const e of buho.events()) if (e.ev === "touch") ...`. It connects again by itself.
- **Nothing waits.** Every method gives `false` after 80 ms at most when nobody is there. Only a mistake in your command throws (`BuhoError`, with the field in `about`).

`node examples/hello.ts`, `node examples/pat.ts`. `pnpm verify` checks types, tests against [`fixtures/`](../../fixtures) and against the real daemon with a simulated robot.
