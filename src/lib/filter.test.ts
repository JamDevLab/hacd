// @ts-nocheck: uses node:assert, no @types/node in this project
import assert from "node:assert/strict";
import { matches } from "./filter.ts";

assert.ok(matches("", "CPU"));
assert.ok(matches("  ", "CPU"));
assert.ok(matches("TTS", "Sound", "command_tts"));
assert.ok(matches("netz empf ", "Netzwerk empfangen"));
assert.ok(matches("LAUTSTÄRKE", "Lautstärke"));
assert.ok(!matches("cpu gpu", "CPU-Auslastung"));
