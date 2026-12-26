import { Buho } from "../src/index.ts"; // from another project: "buho-sdk"

const buho = new Buho("hello");
await buho.move("nod", 2);
await buho.message(3, { icon: "mail" });
