// Every file in vectors/ through the built package: the same cases
// the engine's own test runs.
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import init, { judge, version } from "../pkg/eight_bells.js";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));
await init({ module_or_path: readFileSync(here("../pkg/eight_bells_bg.wasm")) });

// the same whatever the order of the keys
const plain = (value) =>
  Array.isArray(value)
    ? value.map(plain)
    : value && typeof value === "object"
      ? Object.fromEntries(Object.keys(value).sort().map((key) => [key, plain(value[key])]))
      : value;

const folder = here("../../../vectors");
const failed = [];
let count = 0;
for (const name of readdirSync(folder).filter((n) => n.endsWith(".json")).sort()) {
  const vector = JSON.parse(readFileSync(`${folder}/${name}`, "utf8"));
  let got;
  try {
    got = JSON.parse(judge(JSON.stringify(vector.input)));
  } catch (error) {
    got = { error: error.message };
  }
  count += 1;
  if (JSON.stringify(plain(got)) !== JSON.stringify(plain(vector.expected))) failed.push(name);
}
if (failed.length || count === 0) {
  console.error(`wasm: ${failed.length} of ${count} vectors differ: ${failed.join(", ")}`);
  process.exit(1);
}
console.log(`wasm ${version()}: ${count} vectors agree`);
