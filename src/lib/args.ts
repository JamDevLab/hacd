// Command-line style args: split on spaces, double quotes group, backslash escapes `"` and `\` inside quotes.

export function parseArgs(line: string): string[] {
  const out: string[] = [];
  let cur = "";
  let started = false; // an empty quoted pair "" still counts as an argument
  let quoted = false;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (quoted && ch === "\\" && i + 1 < line.length) {
      cur += line[++i];
    } else if (ch === '"') {
      quoted = !quoted;
      started = true;
    } else if (!quoted && /\s/.test(ch)) {
      if (started) out.push(cur);
      cur = "";
      started = false;
    } else {
      cur += ch;
      started = true;
    }
  }
  if (started) out.push(cur);
  return out;
}

export function joinArgs(args: string[]): string {
  return args
    .map((a) => (a === "" || /[\s"\\]/.test(a) ? `"${a.replace(/[\\"]/g, "\\$&")}"` : a))
    .join(" ");
}
