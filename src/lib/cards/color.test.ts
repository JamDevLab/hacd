// @ts-nocheck: uses node:assert, no @types/node in this project
// Run: node --experimental-strip-types src/lib/cards/color.test.ts
import assert from "node:assert/strict";
import { hsOf } from "./color.ts";

assert.deepEqual(hsOf({ hs_color: [210, 60] }), [210, 60]);
assert.deepEqual(hsOf({ rgb_color: [255, 0, 0] }), [0, 100]);
assert.deepEqual(hsOf({ rgb_color: [0, 255, 0] }), [120, 100]);
assert.deepEqual(hsOf({ rgb_color: [0, 0, 255] }), [240, 100]);
assert.deepEqual(hsOf({ rgb_color: [255, 255, 255] }), [0, 0]);
assert.deepEqual(hsOf({ hs_color: ["x"] }), [0, 100]);
assert.deepEqual(hsOf({}), [0, 100]);
console.log("ok");
