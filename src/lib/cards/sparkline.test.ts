// @ts-nocheck: uses node:assert, no @types/node in this project
// Run: node --experimental-strip-types src/lib/cards/sparkline.test.ts
import assert from "node:assert/strict";
import { nearest, sparkline, withUnit } from "./sparkline.ts";

assert.equal(sparkline([], 100, 20), "");
assert.equal(sparkline([[0, 1]], 100, 20), "");
assert.equal(sparkline([[0, 0], [10, 5]], 100, 20), "M0.0 18.0L100.0 2.0");
assert.equal(sparkline([[0, 3], [10, 3]], 100, 20), "M0.0 10.0L100.0 10.0");
assert.equal(nearest([[0, 1], [10, 1], [30, 1]], 19), 1);
assert.equal(nearest([[0, 1], [10, 1], [30, 1]], 99), 2);
assert.equal(nearest([], 5), -1);
assert.equal(withUnit(21.456, "°C"), "21.46 °C");
assert.equal(withUnit(-0.001, ""), "0");
console.log("sparkline ok");
