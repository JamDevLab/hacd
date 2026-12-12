// @ts-nocheck: uses node:assert, no @types/node in this project
// Run: node --experimental-strip-types src/lib/args.test.ts
import assert from "node:assert/strict";
import { joinArgs, parseArgs } from "./args.ts";

assert.deepEqual(parseArgs('--title "my title" x'), ["--title", "my title", "x"]);
assert.deepEqual(parseArgs("  a   b "), ["a", "b"]);
assert.deepEqual(parseArgs('"" a'), ["", "a"]);
assert.deepEqual(parseArgs('"say \\"hi\\" \\\\"'), ['say "hi" \\']);
assert.deepEqual(parseArgs('"unclosed arg'), ["unclosed arg"]);
for (const args of [["a", "b c"], ["", "q\"uote", "back\\slash"], ["plain"], []]) {
  assert.deepEqual(parseArgs(joinArgs(args)), args);
}
console.log("args ok");
