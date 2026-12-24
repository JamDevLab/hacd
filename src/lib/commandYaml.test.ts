// @ts-nocheck: uses node:assert, no @types/node in this project
import assert from "node:assert/strict";
import { test } from "node:test";
import { commandYaml, hotkeyYaml } from "./commandYaml.ts";

test("a command only shows its own examples", () => {
  assert.deepEqual(commandYaml("notify.x", "command_lock", ""), ["action: notify.x\ndata:\n  message: command_lock"]);
  assert.equal(commandYaml("notify.x", "command_media_play_pause", "").length, 4);
  assert.match(commandYaml("notify.x", "command_run", "backup")[0], /    id: backup$/);
});

test("the event name is quoted, so special characters stay valid YAML", () => {
  assert.match(hotkeyYaml('a: "b" #1'), /      name: "a: \\"b\\" #1"/);
});
