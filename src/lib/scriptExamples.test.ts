// @ts-nocheck: uses node:assert, no @types/node in this project
import assert from "node:assert/strict";
import { test } from "node:test";
import { joinArgs, parseArgs } from "./args.ts";
import { examplesFor } from "./scriptExamples.ts";

test("examples survive the argument field and fit the limits of sensors/script.rs", () => {
  const list = examplesFor("X11; Linux");
  assert.ok(list.length > 0);
  for (const e of list) {
    assert.deepEqual(parseArgs(joinArgs(e.args)), e.args);
    assert.ok(e.args.every((a) => a.length <= 500) && e.interval_secs >= 10);
  }
  assert.deepEqual(examplesFor("Windows NT 10.0"), []);
});
