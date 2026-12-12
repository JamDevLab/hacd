// @ts-nocheck: uses node:assert, no @types/node in this project
// Run: node --experimental-strip-types src/lib/cards/sparkline.test.ts
import assert from "node:assert/strict";
import { sparkline } from "./sparkline.ts";

assert.equal(sparkline([], 100, 20), "");
assert.equal(sparkline([[0, 1]], 100, 20), "");
assert.equal(sparkline([[0, 0], [10, 5]], 100, 20), "M0.0 18.0L100.0 2.0");
assert.equal(sparkline([[0, 3], [10, 3]], 100, 20), "M0.0 10.0L100.0 10.0");
console.log("sparkline ok");
