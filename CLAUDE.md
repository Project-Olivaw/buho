# B.U.H.O.

A USB desk robot head that shows software events as body language. Read `docs/spec.md` first: decisions, behaviour rules, frames, and who owns which folder.

- Numbers only in `hardware/params.toml`, with their tag. Generated files say so in their first line and are never edited by hand.
- Files marked "Olivaw makerkit file" are changed only in `../olivaw-makerkit/kit`.
- The software serves more than one robot (`docs/software/bodies.md`). A change of behaviour must pass for every body: `scripts/verify.sh` runs them.
- Logic in small `no_std` crates that are tested on the computer; hardware only in `firmware/`. No big files.
- The esp-* crates are one pinned set, the same as `../lazaro/firmware`. Never bump one alone.
- True only: designed, simulated, printed, flashed and measured are five different words.
- No message content in events, logs or tests. The daemon stays on 127.0.0.1.
- 16 GB Mac: heavy jobs one at a time through `hardware/print/olivaw_print/guard.py <GB> <seconds> <command>`.
- English, plain words, no emojis. pnpm and strict TypeScript. Commits as Youngermaster on `master`, no AI lines or trailers, only when asked.
