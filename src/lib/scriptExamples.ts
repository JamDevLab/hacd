// Ready-made script sensors. They only fill the form; the user sees and saves the program and its arguments.
// None for Windows: Defender takes an app that starts a hidden PowerShell for malware. The same values are
// built-in sensors there (os/upkeep.rs).

export type ScriptExample = { key: ExampleKey; program: string; args: string[]; interval_secs: number };
export type ExampleKey = "updates" | "restart" | "service" | "uptime";

const LINUX: ScriptExample[] = [
  { key: "updates", program: "/bin/sh", args: ["-c", "LC_ALL=C apt-get -s -o Debug::NoLocking=true upgrade | awk '/^Inst/ {n++} END {print n+0}'"], interval_secs: 3600 },
  { key: "restart", program: "/bin/sh", args: ["-c", "test -e /var/run/reboot-required && echo on || echo off"], interval_secs: 600 },
  { key: "service", program: "/usr/bin/systemctl", args: ["show", "--property=ActiveState", "--value", "cups.service"], interval_secs: 60 },
  { key: "uptime", program: "/usr/bin/awk", args: ["{print int($1/3600)}", "/proc/uptime"], interval_secs: 600 },
];

export const examplesFor = (userAgent: string): ScriptExample[] => (userAgent.includes("Windows") ? [] : LINUX);
