<#
.SYNOPSIS
  Records one lab PC's hardware and software for the sandbox's phase 0 survey.

.DESCRIPTION
  Run once on every PC in the lab, from a USB stick or a shared folder:

      powershell -ExecutionPolicy Bypass -File survey.ps1 -Lab "Physics lab 1"

  Each run adds one row to lab-survey-<lab>.csv next to this script. The file
  records the machine, never a person: no user names, no files, no browsing data.
  Works on Windows PowerShell 5.1 (Windows 10 and 11) without admin rights.

.PARAMETER Lab
  A name for the room, so rows from several labs stay apart.

.PARAMETER Seat
  Optional seat or desk label, as the school numbers them.
#>
param(
  [Parameter(Mandatory = $true)][string]$Lab,
  [string]$Seat = ""
)

$ErrorActionPreference = "SilentlyContinue"

function Get-WebView2Version {
  # Evergreen WebView2 runtime, machine-wide then per-user.
  $guid = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
  $keys = @(
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$guid",
    "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$guid",
    "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$guid"
  )
  foreach ($k in $keys) {
    $v = (Get-ItemProperty -Path $k -Name pv).pv
    if ($v -and $v -ne "0.0.0.0") { return $v }
  }
  return "not installed"
}

function Test-Internet {
  # One TCP connection to an HTTPS host. No page is downloaded.
  try {
    $c = New-Object System.Net.Sockets.TcpClient
    $task = $c.ConnectAsync("github.com", 443)
    $ok = $task.Wait(4000) -and $c.Connected
    $c.Close()
    if ($ok) { return "yes" } else { return "no" }
  } catch { return "no" }
}

function Test-IsAdmin {
  $p = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
  if ($p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { return "yes" } else { return "no" }
}

function Test-UserInstall {
  # A per-user installer (NSIS, current user) writes under %LOCALAPPDATA%\Programs.
  # If that folder is writable, the game can install without admin rights.
  $dir = Join-Path $env:LOCALAPPDATA "Programs\sandbox-survey-probe"
  try {
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $f = Join-Path $dir "probe.txt"
    Set-Content -Path $f -Value "probe"
    Remove-Item -Recurse -Force $dir
    return "yes"
  } catch { return "no" }
}

$os = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$cs = Get-CimInstance Win32_ComputerSystem
$gpus = Get-CimInstance Win32_VideoController
$disk = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
$sys32 = Join-Path $env:WINDIR "System32"

$row = [ordered]@{
  lab              = $Lab
  seat             = $Seat
  surveyed         = (Get-Date -Format "yyyy-MM-dd")
  windows          = $os.Caption
  windows_build    = $os.BuildNumber
  architecture     = $os.OSArchitecture
  cpu              = ($cpu.Name -replace '\s+', ' ').Trim()
  cpu_cores        = $cpu.NumberOfCores
  cpu_threads      = $cpu.NumberOfLogicalProcessors
  ram_gb           = [math]::Round($cs.TotalPhysicalMemory / 1GB, 1)
  gpu              = (($gpus | ForEach-Object { $_.Name }) -join " + ")
  gpu_driver       = (($gpus | ForEach-Object { $_.DriverVersion }) -join " + ")
  screen           = (($gpus | Where-Object { $_.CurrentHorizontalResolution } | ForEach-Object { "$($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)" }) -join " + ")
  d3d12_present    = if (Test-Path (Join-Path $sys32 "d3d12.dll")) { "yes" } else { "no" }
  vulkan_present   = if (Test-Path (Join-Path $sys32 "vulkan-1.dll")) { "yes" } else { "no" }
  webview2         = Get-WebView2Version
  free_disk_gb     = [math]::Round($disk.FreeSpace / 1GB, 1)
  internet         = Test-Internet
  user_is_admin    = Test-IsAdmin
  per_user_install = Test-UserInstall
}

$safeLab = ($Lab -replace '[^A-Za-z0-9_-]', '-')
$out = Join-Path $PSScriptRoot "lab-survey-$safeLab.csv"
$obj = New-Object PSObject -Property $row
if (Test-Path $out) {
  $obj | Export-Csv -Path $out -NoTypeInformation -Append -Encoding UTF8
} else {
  $obj | Export-Csv -Path $out -NoTypeInformation -Encoding UTF8
}

Write-Host "Saved to $out"
$row.GetEnumerator() | ForEach-Object { Write-Host ("{0,-17} {1}" -f $_.Key, $_.Value) }
