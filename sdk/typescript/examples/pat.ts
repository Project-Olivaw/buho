/** Laughs when you pat its head, and shows a drawing when you hold your hand there. */
import { Buho, Drawing } from "../src/index.ts";

const buho = new Buho("example/pat");
const smile = Drawing.from(["..#....#..", "..#....#..", "..........", "#........#", ".#......#.", "..######.."], 7);
for await (const event of buho.events()) {
  if (event.ev !== "touch") continue;
  await (event.touch === "pat" ? buho.move("giggle") : buho.draw(smile));
}
