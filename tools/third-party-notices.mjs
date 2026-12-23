// Renews the crate table in THIRD-PARTY-NOTICES.md from the lock files of the app and the light
// panel; the text around it is written by hand. Usage: node tools/third-party-notices.mjs
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';

const FILE = new URL('../THIRD-PARTY-NOTICES.md', import.meta.url);
const TARGETS = ['x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu'];
const OWN = ['hacd', 'hacd-light-panel'];

const crates = new Map();
for (const dir of ['../src-tauri/', '../light-panel/']) {
  for (const target of TARGETS) {
    const args = ['tree', '--locked', '-e', 'normal', '--target', target, '--prefix', 'none', '-f', '{p}|{l}|{r}'];
    const out = execFileSync('cargo', args, { cwd: new URL(dir, import.meta.url), encoding: 'utf8', maxBuffer: 1e8 });
    for (const line of out.trim().split('\n')) {
      const [crate, license, repo] = line.replace(/ \(\*\)$/, '').split('|');
      const [name, version] = crate.split(' ');
      if (OWN.includes(name)) continue;
      if (!license) throw new Error(`${name} declares no license`);
      const source = repo || `https://crates.io/crates/${name}`;
      crates.set(`${name} ${version}`, `| ${name} | ${version.slice(1)} | ${license} | <${source}> |`);
    }
  }
}
const rows = [...crates.keys()].sort().map((k) => crates.get(k));
const text = fs.readFileSync(FILE, 'utf8');
const table = /(## Rust crates\n\n\|.*\n\|.*\n)[^]*?(\n## )/;
if (!table.test(text)) throw new Error('crate table not found');
fs.writeFileSync(FILE, text.replace(table, (_, head, tail) => head + rows.join('\n') + '\n' + tail));
console.log(`${rows.length} crates`);
