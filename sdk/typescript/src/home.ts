import { readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

export const DEFAULT_PORT = 47174;

/** Where the daemon is. It writes its token to a file that only you can read; that is what keeps web pages out. */
export async function findDaemon(): Promise<{ base: string; token: string } | undefined> {
  const home = process.env["BUHO_HOME"] || join(homedir(), ".config", "buho");
  const port = Number(process.env["BUHO_PORT"]) || DEFAULT_PORT;
  try {
    return { base: `http://127.0.0.1:${port}/v1`, token: (await readFile(join(home, "token"), "utf8")).trim() };
  } catch {
    return undefined; // the daemon never ran on this computer
  }
}
