// @ts-nocheck: uses node:assert, no @types/node in this project
import assert from "node:assert/strict";
import { test } from "node:test";
import { joinArgs, parseArgs } from "./args.ts";
import { examplesFor } from "./scriptExamples.ts";

test("examples survive the argument field and fit the limits of sensors/script.rs", () => {
  for (const os of ["Windows NT 10.0", "X11; Linux"]) {
    const list = examplesFor(os);
    assert.ok(list.length > 0);
    for (const e of list) {
      assert.deepEqual(parseArgs(joinArgs(e.args)), e.args);
      assert.ok(e.args.every((a) => a.length <= 500) && e.interval_secs >= 10);
    }
  }
});
