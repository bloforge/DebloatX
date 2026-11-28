// Checks that the browser builds the same .reg text as the Rust program.
// Run with: node site/test/build-reg.test.js

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { regText, presetTweaks, encodeUtf16Le } from "../app.js";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
const tweaks = JSON.parse(readFileSync(join(here, "..", "data", "catalog.json"), "utf8"));

/** Decodes a UTF-16LE file with a byte order mark, the way regedit writes them. */
function readRegFile(path) {
  const bytes = readFileSync(path);
  if (bytes[0] !== 0xff || bytes[1] !== 0xfe) {
    throw new Error(`${path} has no UTF-16LE byte order mark`);
  }
  return bytes.subarray(2).toString("utf16le");
}

let failures = 0;

function check(name, actual, expected) {
  if (actual === expected) {
    console.log(`ok   ${name}`);
  } else {
    failures += 1;
    console.log(`FAIL ${name}`);
    console.log("  expected:\n" + expected);
    console.log("  actual:\n" + actual);
  }
}

check(
  "safe preset matches patches/safe.reg",
  regText(presetTweaks(tweaks, "safe")),
  readRegFile(join(root, "patches", "safe.reg"))
);

check(
  "all preset matches patches/all.reg",
  regText(presetTweaks(tweaks, "all")),
  readRegFile(join(root, "patches", "all.reg"))
);

const bytes = encodeUtf16Le("ab");
check(
  "UTF-16LE output starts with the byte order mark",
  `${bytes[0]},${bytes[1]}`,
  "255,254"
);
check(
  "UTF-16LE output stores each character low byte first",
  `${bytes[2]},${bytes[3]},${bytes[4]},${bytes[5]}`,
  "97,0,98,0"
);

if (failures > 0) {
  console.log(`${failures} check(s) failed`);
  process.exit(1);
}
console.log("all checks passed");
