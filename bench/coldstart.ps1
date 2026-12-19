# Cold-start benchmark: closes all three YouTube Music clients, then starts each
# one alone, records time until its window appears, lets the page settle and
# samples memory/CPU while idle on the home page. Results go to bench\results-idle.json.
#
# Example:
#   .\coldstart.ps1 -Ours "$env:LOCALAPPDATA\Youtube Music Desktop\Youtube Music Desktop.exe" `
#                   -Pear "C:\Downloads\YouTube-Music-3.12.1.exe" -PwaAppId cinhimbnkkaeohfgghhklpknlkffjgod
# The PWA app id is in the Start menu shortcut of the installed YouTube Music PWA.
param(
  [Parameter(Mandatory)] [string]$Ours,
  [Parameter(Mandatory)] [string]$Pear,
  [Parameter(Mandatory)] [string]$PwaAppId,
  [int]$Settle = 45,
  [int]$Sample = 30
)

$ours = $Ours
$pear = $Pear
$chromeProxy = 'C:\Program Files\Google\Chrome\Application\chrome_proxy.exe'
$pwaArgs = "--profile-directory=Default --app-id=$PwaAppId"

function Get-Tree([int]$root) {
  $all = Get-CimInstance Win32_Process
  $set = New-Object 'System.Collections.Generic.HashSet[int]'; [void]$set.Add($root)
  $q = New-Object System.Collections.Queue; $q.Enqueue($root)
  while ($q.Count) { $p = $q.Dequeue(); foreach ($c in $all | Where-Object ParentProcessId -eq $p) { if ($set.Add([int]$c.ProcessId)) { $q.Enqueue([int]$c.ProcessId) } } }
  $all | Where-Object { $set.Contains([int]$_.ProcessId) }
}

function Stop-All {
  Get-Process 'Youtube Music Desktop', 'YouTube Music', 'chrome' -ErrorAction SilentlyContinue | Stop-Process -Force
  Get-CimInstance Win32_Process | Where-Object Name -like 'YouTube-Music-*.exe' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  Start-Sleep 5
}

function Wait-Window([scriptblock]$find, [datetime]$t0) {
  while (((Get-Date) - $t0).TotalSeconds -lt 60) {
    $w = & $find
    if ($w) { return ((Get-Date) - $t0).TotalSeconds }
    Start-Sleep -Milliseconds 100
  }
  return $null
}

function Measure-Idle([scriptblock]$root, [int]$seconds) {
  $cores = [Environment]::ProcessorCount
  $procs = Get-Tree (& $root)
  $cpu = { param($ps) ($ps | ForEach-Object { (Get-Process -Id $_.ProcessId -EA SilentlyContinue).TotalProcessorTime.TotalSeconds } | Measure-Object -Sum).Sum }
  $c0 = & $cpu $procs; $t0 = Get-Date; $priv = @(); $ext = @()
  for ($i = 0; $i -lt $seconds / 5; $i++) {
    Start-Sleep 5
    $procs = Get-Tree (& $root)
    $sum = 0; $extSum = 0
    foreach ($p in $procs) {
      $gp = Get-Process -Id $p.ProcessId -EA SilentlyContinue; if (-not $gp) { continue }
      $sum += $gp.PrivateMemorySize64
      if ($p.CommandLine -match '--extension-process') { $extSum += $gp.PrivateMemorySize64 }
    }
    $priv += $sum; $ext += $extSum
  }
  $c1 = & $cpu $procs; $el = ((Get-Date) - $t0).TotalSeconds
  [ordered]@{
    processes = $procs.Count
    extensionProcesses = @($procs | Where-Object { $_.CommandLine -match '--extension-process' }).Count
    privateMB = [Math]::Round(($priv | Measure-Object -Average).Average / 1MB)
    extensionsMB = [Math]::Round(($ext | Measure-Object -Average).Average / 1MB)
    cpuPct = [Math]::Round(100 * ($c1 - $c0) / ($el * $cores), 2)
  }
}

$apps = [ordered]@{
  'Youtube Music Desktop' = @{
    start = { Start-Process $ours }
    window = { Get-Process 'Youtube Music Desktop' -EA SilentlyContinue | Where-Object { $_.MainWindowTitle -eq 'Youtube Music Desktop' } }
    root = { (Get-Process 'Youtube Music Desktop' | Select-Object -First 1).Id }
  }
  'YouTube Music PWA (Chrome)' = @{
    start = { Start-Process $chromeProxy -ArgumentList $pwaArgs }
    window = { Get-Process chrome -EA SilentlyContinue | Where-Object { $_.MainWindowTitle -like '*YouTube Music*' } }
    root = { [int](Get-CimInstance Win32_Process -Filter "Name='chrome.exe'" | Where-Object { $_.CommandLine -notmatch '--type=' } | Select-Object -First 1).ProcessId }
  }
  'Pear Desktop 3.12.1' = @{
    start = { Start-Process $pear }
    window = { Get-Process 'YouTube Music' -EA SilentlyContinue | Where-Object { $_.MainWindowTitle } }
    root = { [int](Get-CimInstance Win32_Process | Where-Object Name -like 'YouTube-Music-*.exe' | Select-Object -First 1).ProcessId }
  }
}

Stop-All
$results = [ordered]@{}
foreach ($name in $apps.Keys) {
  $a = $apps[$name]
  $t0 = Get-Date
  & $a.start
  $startup = Wait-Window $a.window $t0
  Start-Sleep $Settle
  $m = Measure-Idle $a.root $Sample
  $m.startupSec = if ($startup) { [Math]::Round($startup, 1) } else { $null }
  $results[$name] = $m
  "{0}: window {1}s, {2} MB, {3} procs, CPU {4}%" -f $name, $m.startupSec, $m.privateMB, $m.processes, $m.cpuPct
}
$results | ConvertTo-Json | Set-Content -Encoding utf8 (Join-Path $PSScriptRoot 'results-idle.json')
