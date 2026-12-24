// @ts-nocheck: uses node:assert, no @types/node in this project
// Run: node --experimental-strip-types src/lib/cards/printer.test.ts
import assert from "node:assert/strict";
import { duration, readPrint } from "./printer.ts";

assert.equal(duration(1.2, "h"), "1 h 12 min");
assert.equal(duration(5400, "s"), "1 h 30 min");
assert.equal(duration(0.5, undefined), "30 min");

const parts = { printer: "sensor.k", progress: "sensor.done", time_left: "sensor.left", nozzle: "sensor.n", nozzle_target: "number.n", webcam: "camera.w", thumbnail: "camera.t" };
const e = (entity_id, state, unit_of_measurement) => ({ entity_id, state, attrs: { unit_of_measurement } });
const read = (print, webcam, klipper = "ready") =>
  readPrint({ parts }, e("sensor.p", print), [e("sensor.k", klipper), e("sensor.done", "42.4", "%"), e("sensor.left", "1.2", "h"), e("sensor.n", "209.7", "°C"), e("number.n", "215.0", "°C"), e("camera.w", webcam), e("camera.t", "idle")]);

const printing = read("printing", "idle");
assert.equal(printing.progress, 42.4);
assert.equal(printing.left, "1 h 12 min");
assert.equal(printing.nozzle, "210 / 215 °C");
assert.equal(printing.camera.live, true);
const done = read("complete", "unavailable", "shutdown");
assert.equal(done.progress, undefined);
assert.equal(done.left, "");
assert.equal(done.camera.live, false);
assert.equal(done.trouble, "shutdown");
