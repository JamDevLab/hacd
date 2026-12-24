// Writes the three winget manifest files for a released version.
// Usage: node tools/winget-manifest.mjs <version> <SHA256SUMS.txt> <output-dir>
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [version, sums, out] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+$/.test(version ?? "") || !sums || !out) throw new Error("usage: <version> <SHA256SUMS.txt> <output-dir>");
const id = "JamDevLab.HACompanionDesktop";
const repo = "https://github.com/JamDevLab/hacd";
const file = `hacd-${version}-windows-x64-setup.exe`;
const sha = readFileSync(sums, "utf8").split("\n").map((l) => l.trim().split(/\s+\*?/)).find(([, name]) => name === file)?.[0];
if (!/^[0-9a-f]{64}$/i.test(sha ?? "")) throw new Error(`no SHA-256 for ${file} in ${sums}`);

const manifest = (type, body) => `# yaml-language-server: $schema=https://aka.ms/winget-manifest.${type}.1.10.0.schema.json
PackageIdentifier: ${id}
PackageVersion: ${version}
${body}
ManifestType: ${type}
ManifestVersion: 1.10.0
`;
const files = {
  [`${id}.yaml`]: manifest("version", "DefaultLocale: en-US"),
  [`${id}.installer.yaml`]: manifest(
    "installer",
    `InstallerType: nullsoft
Scope: user
Installers:
- Architecture: x64
  InstallerUrl: ${repo}/releases/download/v${version}/${file}
  InstallerSha256: ${sha.toUpperCase()}
  ProductCode: HA Companion Desktop`,
  ),
  [`${id}.locale.en-US.yaml`]: manifest(
    "defaultLocale",
    `PackageLocale: en-US
Publisher: JamDevLab
PublisherUrl: https://github.com/JamDevLab
PackageName: HA Companion Desktop
PackageUrl: ${repo}
License: Apache-2.0
LicenseUrl: ${repo}/blob/main/LICENSE
ShortDescription: Unofficial tray app that connects a PC to Home Assistant with sensors, notifications, quick actions and PC commands.
Moniker: hacd
Tags:
- home-assistant
- smart-home
- tray
ReleaseNotesUrl: ${repo}/releases/tag/v${version}`,
  ),
};
const dir = join(out, "manifests", "j", "JamDevLab", "HACompanionDesktop", version);
mkdirSync(dir, { recursive: true });
for (const [name, text] of Object.entries(files)) writeFileSync(join(dir, name), text);
console.log(dir);
