#!/usr/bin/env pwsh
# TwoClient launcher benchmark harness (Windows).
# Measures process start -> first main window, then settled idle CPU/memory
# over a sampling window. Game FPS is NOT measured here; see docs/BENCHMARKS.md.
# Run on the target laptop for target numbers; label every output with -Label.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [string]$Label = "dev-host",
    [int]$IdleSeconds = 60,
    [int]$Samples = 12,
    [string]$OutDir = ""
)
$ErrorActionPreference = 'Stop'
# $PSScriptRoot is empty in some hosts when bound as a parameter default.
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $base = if ([string]::IsNullOrWhiteSpace($PSScriptRoot)) { (Get-Location).Path } else { $PSScriptRoot }
    $OutDir = Join-Path $base "results"
}
New-Item -ItemType Directory -Force $OutDir | Out-Null
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$out = Join-Path $OutDir "launcher-$($Label)-$stamp.json"

$hostInfo = [ordered]@{
    computer         = $env:COMPUTERNAME
    cpu              = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
    totalRamBytes    = (Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory
    gpu              = ((Get-CimInstance Win32_VideoController | Select-Object -First 1).Name)
    os               = [System.Environment]::OSVersion.VersionString
    diskFreeBytes    = (Get-PSDrive C).Free
    exe              = (Resolve-Path $Exe).Path
    exeSha256        = (Get-FileHash $Exe -Algorithm SHA256).Hash
    exeBytes         = (Get-Item $Exe).Length
    label            = $Label
    idleSeconds      = $IdleSeconds
}

$sw = [Diagnostics.Stopwatch]::StartNew()
$proc = Start-Process -FilePath $Exe -PassThru
$windowMs = $null
while ($sw.Elapsed.TotalSeconds -lt 30) {
    $proc.Refresh()
    if ($proc.MainWindowHandle -ne 0) { $windowMs = [math]::Round($sw.Elapsed.TotalMilliseconds); break }
    Start-Sleep -Milliseconds 100
}
$windowMs

# Settled idle: sample private memory + CPU delta.
Start-Sleep -Seconds 5
$rows = @()
$prevCpu = $null; $prevAt = $null
for ($i = 0; $i -lt $Samples; $i++) {
    Start-Sleep -Seconds ([math]::Ceiling($IdleSeconds / [math]::Max($Samples, 1)))
    $proc.Refresh()
    $cpuSec = $proc.TotalProcessorTime.TotalSeconds
    $cpuPct = $null
    if ($null -ne $prevCpu) {
        $dt = ([DateTime]::Now - $prevAt).TotalSeconds
        $cpuPct = [math]::Round(100 * ($cpuSec - $prevCpu) / $dt)
    }
    $prevCpu = $cpuSec; $prevAt = Get-Date
    $rows += [ordered]@{
        atSeconds       = [math]::Round($sw.Elapsed.TotalSeconds, 1)
        privateBytes    = $proc.PrivateMemorySize64
        workingSetBytes = $proc.WorkingSet64
        cpuPercent      = $cpuPct
        threads         = $proc.Threads.Count
        handles         = $proc.HandleCount
    }
}
$stopwatchTotal = $sw.Elapsed.TotalSeconds
Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue

$result = [ordered]@{
    host             = $hostInfo
    windowReadyMs    = $windowMs
    note             = 'Launcher readiness = process start to first non-zero main window handle (not Play-button usable). FPS/game numbers require docs/BENCHMARKS.md protocol on target hardware.'
    samples          = $rows
    measuredAt       = (Get-Date).ToString('o')
    samplingWallSec  = [math]::Round($stopwatchTotal, 1)
}
$result | ConvertTo-Json -Depth 5 | Set-Content $out -Encoding utf8
"wrote $out"
