param([int]$ProcessId = 0)
$ErrorActionPreference = "Stop"
if ($ProcessId -eq 0) {
    $ProcessId = (Get-Process -Name rayobar | Select-Object -First 1).Id
}
$initial = (Get-Process -Id $ProcessId).CPU
Start-Sleep -Seconds 5
$sample = Get-Process -Id $ProcessId
"PID {0} working set {1:N0} KiB, CPU {2:N2}% of one core over 5 s" -f $ProcessId, ($sample.WorkingSet64 / 1KB), (($sample.CPU - $initial) * 20)
