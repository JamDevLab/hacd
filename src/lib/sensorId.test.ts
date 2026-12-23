// @ts-nocheck: uses node:assert, no @types/node in this project
import assert from "node:assert/strict";
import { targetSlug } from "./sensorId.ts";

// Same cases as `slugs_are_stable_and_distinct` in sensors/extra.rs.
assert.equal(targetSlug("D:\\"), "d");
assert.equal(targetSlug("/mnt/data"), "mnt_data");
assert.equal(targetSlug("/"), "root");
assert.equal(targetSlug("Ethernet 2"), "ethernet_2");
assert.equal(targetSlug("Büro"), "bufcro");
