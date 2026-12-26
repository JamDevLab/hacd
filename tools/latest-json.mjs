// Builds the updater manifest `latest.json` for the release assets in the given directory.
// Usage: node tools/latest-json.mjs <version> <assets-dir> > latest.json
// Each updater bundle needs a `.sig` file next to it (created by `tauri build` when signing is on).
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const [version, dir] = process.argv.slice(2);
const base = `https://github.com/JamDevLab/hacd/releases/download/v${version}`;
const bundles = {
  "windows-x86_64": `hacd-${version}-windows-x64-setup.exe`,
  "linux-x86_64": `hacd-${version}-linux-x64.AppImage`,
  // An app installed from the .deb looks for this key first and cannot install an AppImage.
  "linux-x86_64-deb": `hacd-${version}-linux-x64.deb`,
};
const platforms = {};
for (const [target, file] of Object.entries(bundles)) {
  const sig = join(dir, `${file}.sig`);
  if (!existsSync(sig)) throw new Error(`missing signature ${sig}`);
  platforms[target] = { signature: readFileSync(sig, "utf8").trim(), url: `${base}/${file}` };
}
console.log(JSON.stringify({ version, pub_date: new Date().toISOString(), platforms }, null, 2));
