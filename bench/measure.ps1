# Measures memory/CPU of three YouTube Music clients by process tree.
param([int]$Seconds = 60, [int]$Interval = 5)

function Get-Tree([int[]]$roots) {
  $all = Get-CimInstance Win32_Process
  $set = New-Object 'System.Collections.Generic.HashSet[int]'
  $queue = New-Object System.Collections.Queue
  foreach ($r in $roots) { [void]$set.Add($r); $queue.Enqueue($r) }
  while ($queue.Count) { $p = $queue.Dequeue(); foreach ($c in $all | Where-Object ParentProcessId -eq $p) { if ($set.Add([int]$c.ProcessId)) { $queue.Enqueue([int]$c.ProcessId) } } }
  $all | Where-Object { $set.Contains([int]$_.ProcessId) }
}

function Get-Apps {
  $chromeMain = Get-CimInstance Win32_Process -Filter "Name='chrome.exe'" | Where-Object { $_.CommandLine -notmatch '--type=' } | Select-Object -First 1
  $pear = Get-CimInstance Win32_Process | Where-Object { $_.Name -like 'YouTube-Music-*.exe' -or $_.Name -like 'Pear*' } | Select-Object -First 1
  $ours = Get-Process 'Youtube Music Desktop' | Select-Object -First 1
  [ordered]@{
    'Youtube Music Desktop' = @(Get-Tree @($ours.Id))
    'YouTube Music PWA (Chrome)' = @(Get-Tree @([int]$chromeMain.ProcessId))
    'Pear Desktop 3.12.1' = @(Get-Tree @([int]$pear.ProcessId))
  }
}

$apps = Get-Apps
$cores = [Environment]::ProcessorCount
$stats = @{}
foreach ($k in $apps.Keys) { $stats[$k] = @{ priv = @(); ws = @(); ext = @(); cpu0 = 0.0; cpu1 = 0.0 } }

function Snap($procs) {
  $priv = 0; $ws = 0; $cpu = 0.0; $ext = 0
  foreach ($c in $procs) { $p = Get-Process -Id $c.ProcessId -ErrorAction SilentlyContinue; if ($p) { $priv += $p.PrivateMemorySize64; $ws += $p.WorkingSet64; $cpu += $p.TotalProcessorTime.TotalSeconds; if ($c.CommandLine -match '--extension-process') { $ext += $p.PrivateMemorySize64 } } }
  @($priv, $ws, $cpu, $ext)
}

$t0 = Get-Date
foreach ($k in $apps.Keys) { $s = Snap $apps[$k]; $stats[$k].cpu0 = $s[2] }
$n = [Math]::Floor($Seconds / $Interval)
for ($i = 0; $i -lt $n; $i++) {
  Start-Sleep $Interval
  foreach ($k in $apps.Keys) { $s = Snap $apps[$k]; $stats[$k].priv += $s[0]; $stats[$k].ws += $s[1]; $stats[$k].ext += $s[3]; $stats[$k].cpu1 = $s[2] }
}
$elapsed = ((Get-Date) - $t0).TotalSeconds

foreach ($k in $apps.Keys) {
  $st = $stats[$k]
  [pscustomobject]@{
    App = $k
    Processes = $apps[$k].Count
    PrivateMB = [Math]::Round(($st.priv | Measure-Object -Average).Average / 1MB)
    ExtensionsMB = [Math]::Round(($st.ext | Measure-Object -Average).Average / 1MB)
    WorkingSetMB = [Math]::Round(($st.ws | Measure-Object -Average).Average / 1MB)
    CpuPct = [Math]::Round(100 * ($st.cpu1 - $st.cpu0) / ($elapsed * $cores), 2)
  }
}
