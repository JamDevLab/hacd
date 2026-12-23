/** Mirrors `slug` (sensors/extra.rs): the part of a `unique_id` that names the drive, adapter, program or service. */
export function targetSlug(name: string): string {
  let out = "";
  for (const c of name.toLowerCase()) {
    if (/[a-z0-9]/.test(c)) out += c;
    else if (/[\p{Alphabetic}\p{N}]/u.test(c)) out += `u${c.codePointAt(0)!.toString(16)}`;
    else if (out && !out.endsWith("_")) out += "_";
  }
  return out.replace(/_+$/, "") || "root";
}
