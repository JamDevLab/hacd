// Ready-made script sensors. They only fill the form; the user sees and saves the program and its arguments.
// Double quotes are avoided inside the PowerShell text because Windows quotes the whole argument with them.

export type ScriptExample = { key: ExampleKey; program: string; args: string[]; interval_secs: number };
export type ExampleKey = "updates" | "restart" | "service" | "printJobs" | "uptime";

const powershell = (key: ExampleKey, interval_secs: number, script: string): ScriptExample => ({
  key,
  program: "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
  args: ["-NoProfile", "-NonInteractive", "-Command", script],
  interval_secs,
});

const WINDOWS: ScriptExample[] = [
  // Online = $false reads the result of the last Windows search; a new search takes longer than the 10 s limit.
  powershell("updates", 3600, "$s = (New-Object -ComObject Microsoft.Update.Session).CreateUpdateSearcher(); $s.Online = $false; $s.Search('IsInstalled=0 and IsHidden=0').Updates.Count"),
  powershell("restart", 600, "if (Test-Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WindowsUpdate\\Auto Update\\RebootRequired') { 'on' } else { 'off' }"),
  powershell("service", 60, "(Get-Service -Name 'Spooler').Status.ToString()"),
  powershell("printJobs", 60, "@(Get-CimInstance Win32_PrintJob).Count"),
];

const LINUX: ScriptExample[] = [
  { key: "updates", program: "/bin/sh", args: ["-c", "LC_ALL=C apt-get -s -o Debug::NoLocking=true upgrade | awk '/^Inst/ {n++} END {print n+0}'"], interval_secs: 3600 },
  { key: "restart", program: "/bin/sh", args: ["-c", "test -e /var/run/reboot-required && echo on || echo off"], interval_secs: 600 },
  { key: "service", program: "/usr/bin/systemctl", args: ["show", "--property=ActiveState", "--value", "cups.service"], interval_secs: 60 },
  { key: "uptime", program: "/usr/bin/awk", args: ["{print int($1/3600)}", "/proc/uptime"], interval_secs: 600 },
];

export const examplesFor = (userAgent: string): ScriptExample[] => (userAgent.includes("Windows") ? WINDOWS : LINUX);
