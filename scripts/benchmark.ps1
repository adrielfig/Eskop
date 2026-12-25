<#
.SYNOPSIS
  Measures the processor and memory use of Eskop with the window open and in the system tray.
.DESCRIPTION
  Counts processor cycles, which is far more precise than the usual CPU time (that one only moves
  in steps of about 16 ms). The window is drawn by WebView2, the browser engine of Windows, and its
  processes are counted too. Close Eskop first. Takes about 80 seconds.
.EXAMPLE
  .\scripts\benchmark.ps1 -Folder "C:\Apps\Eskop"
#>
#Requires -Version 7
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\eskop.exe",
    # Where eskop.db is, to measure with your accounts.
    [string]$Folder = (Split-Path $Exe),
    [int]$Seconds = 12
)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Native {
    [DllImport("kernel32.dll")] static extern bool QueryProcessCycleTime(IntPtr process, out ulong cycles);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string cls, string title);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr window, uint msg, IntPtr w, IntPtr l);
    public static ulong Cycles(IntPtr process) { ulong c; QueryProcessCycleTime(process, out c); return c; }
}
'@

if (Get-Process eskop -ErrorAction SilentlyContinue) { throw 'Close Eskop first.' }
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$cores = [Environment]::ProcessorCount
$hz = 1e6 * (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').'~MHz'

# Eskop and the processes that it started.
function Get-Family {
    $all = Get-CimInstance Win32_Process
    $ids = @($app.Id)
    do {
        $count = $ids.Count
        $ids += $all | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids } |
            ForEach-Object { [int]$_.ProcessId }
    } while ($ids.Count -gt $count)
    Get-Process -Id $ids
}

function Measure-State([string]$State) {
    $family = @(Get-Family)
    $handles = $family.Handle
    $before = $handles | ForEach-Object { [Native]::Cycles($_) }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    Start-Sleep $Seconds
    $after = $handles | ForEach-Object { [Native]::Cycles($_) }
    $cycles = ($after | Measure-Object -Sum).Sum - ($before | Measure-Object -Sum).Sum
    $used = $cycles / $hz / $clock.Elapsed.TotalSeconds * 100
    $family | ForEach-Object Refresh
    [pscustomobject]@{
        State            = $State
        'CPU, one core'  = '{0:N2}%' -f $used
        'CPU, whole PC'  = '{0:N2}%' -f ($used / $cores)
        'Private memory' = '{0:N1} MB' -f (($family | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB)
        'Of Eskop alone' = '{0:N1} MB' -f ($family[0].PrivateMemorySize64 / 1MB)
        Processes        = $family.Count
    }
}

$app = Start-Process $Exe -ArgumentList '--folder', "`"$Folder`"" -PassThru
try {
    Start-Sleep 15
    $rows = @(Measure-State 'Window open')
    $window = [Native]::FindWindowW('EskopWindow', 'Eskop')
    [void][Native]::PostMessageW($window, 0x10, 0, 0) # the close button
    Start-Sleep 35 # the page is put away after 30 seconds
    $rows += Measure-State 'In the tray'
}
finally {
    if (-not $app.HasExited) { Stop-Process -Id $app.Id }
}
"$($cpu.Name.Trim()), $cores threads, $((Get-CimInstance Win32_OperatingSystem).Caption)"
$rows | Format-Table -AutoSize | Out-String
