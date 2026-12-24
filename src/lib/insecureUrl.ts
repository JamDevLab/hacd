/** Plain http is fine on this machine; anywhere else the token travels unencrypted. */
export function insecureUrl(url: string): boolean {
  try {
    const u = new URL(url.trim());
    return u.protocol === "http:" && !["localhost", "127.0.0.1", "[::1]"].includes(u.hostname);
  } catch {
    return false;
  }
}
