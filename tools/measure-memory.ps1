# Memory of hacd including its WebView2 child processes. Run in PowerShell while hacd is running:
#   powershell -ExecutionPolicy Bypass -File tools\measure-memory.ps1
# It asks you to bring the app into each state and prints one line per state.

function Get-Tree([int]$root) {
    $all = Get-CimInstance Win32_Process
    $ids = @($root)
    do {
        $new = $all | Where-Object { $ids -contains $_.ParentProcessId -and $ids -notcontains $_.ProcessId } | ForEach-Object ProcessId
        $ids += $new
    } while ($new)
    $ids
}

$app = Get-Process hacd -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $app) { Write-Error "hacd is not running"; exit 1 }

foreach ($state in @(
    "Tray only: close every hacd window",
    "Quick panel open (click the tray icon)",
    "Toast on screen (send a notification from HA)",
    "Everything closed again, wait 10 seconds")) {
    Read-Host "`n$state, then press Enter"
    $procs = Get-Process -Id (Get-Tree $app.Id) -ErrorAction SilentlyContinue
    $ws = ($procs | Measure-Object WorkingSet64 -Sum).Sum / 1MB
    $priv = ($procs | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
    $own = ($procs | Where-Object Id -eq $app.Id).WorkingSet64 / 1MB
    "{0,-48} {1,4} processes  working set {2,5:N0} MB  private {3,5:N0} MB  (hacd.exe alone {4:N0} MB)" -f $state, $procs.Count, $ws, $priv, $own
}
