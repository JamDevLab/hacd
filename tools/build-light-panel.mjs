// Builds light-panel/ and copies it where Tauri's `externalBin` expects it:
// src-tauri/binaries/hacd-light-panel-<target triple>[.exe]. Usage: node tools/build-light-panel.mjs [triple]
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";

const host = /host: (\S+)/.exec(execFileSync("rustc", ["-vV"], { encoding: "utf8" }))[1];
const triple = process.argv[2] ?? host;
const windows = triple.includes("windows");
// Cross-building for Windows from Linux goes through cargo-xwin, like the app itself.
const cargo = windows && !host.includes("windows") ? ["xwin", "build"] : ["build"];

execFileSync("cargo", [...cargo, "--release", "--target", triple, "--manifest-path", "light-panel/Cargo.toml"], { stdio: "inherit" });

const ext = windows ? ".exe" : "";
mkdirSync("src-tauri/binaries", { recursive: true });
copyFileSync(`light-panel/target/${triple}/release/hacd-light-panel${ext}`, `src-tauri/binaries/hacd-light-panel-${triple}${ext}`);
