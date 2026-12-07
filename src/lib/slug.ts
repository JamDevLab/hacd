// Like HA's slugify of the registered device name; shortcut: rare characters may differ, the HA action list is authoritative.
export function slug(deviceName: string): string {
  return (
    deviceName
      .normalize("NFKD")
      .replace(/[̀-ͯ]/g, "")
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "_")
      .replace(/^_|_$/g, "") || "device"
  );
}
