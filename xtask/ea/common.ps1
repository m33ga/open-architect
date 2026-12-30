# Shared helpers of the Enterprise Architect reference harness scripts
# (`cargo xtask ea`, xtask/src/ea/mod.rs). Dot-source this file.
#
# Every script takes -Result <file> and writes its answer there as JSON
# (UTF-8 without a byte order mark). Progress goes to the host; errors are
# thrown, which makes PowerShell exit with a non-zero code and the message
# on standard error.

Set-StrictMode -Version 3.0
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# Enterprise Architect's options, which it reads when it starts.
$EaOptionsKey = 'HKCU:\Software\Sparx Systems\EA64\EA\OPTIONS'

# Opens the project at $Path in a new Enterprise Architect automation server
# (`EA.exe -Embedding`), runs $Body with the repository as its argument, and
# always closes the project, exits Enterprise Architect and releases the COM
# object, whatever happens. xtask kills the server if it is still running
# afterwards. $Options (DWORD option name to value, such as
# IMG_SCALE_FACTOR3) are set before Enterprise Architect starts, and the
# user's values are put back afterwards, whatever happens. xtask holds the
# heavy work lock around the whole script, so no other run sees them.
function Invoke-EaProject {
  param(
    [Parameter(Mandatory)][string]$Path,
    [Parameter(Mandatory)][scriptblock]$Body,
    [hashtable]$Options = @{}
  )
  $saved = @{}
  if ($Options.Count -gt 0 -and -not (Test-Path $EaOptionsKey)) {
    New-Item -Path $EaOptionsKey -Force | Out-Null
  }
  foreach ($name in $Options.Keys) {
    $current = Get-ItemProperty -Path $EaOptionsKey -Name $name -ErrorAction SilentlyContinue
    $saved[$name] = if ($null -eq $current) { $null } else { $current.$name }
  }
  try {
    foreach ($name in $Options.Keys) {
      New-ItemProperty -Path $EaOptionsKey -Name $name -PropertyType DWord -Value ([int]$Options[$name]) -Force | Out-Null
    }
    Invoke-EaRepository -Path $Path -Body $Body
  } finally {
    foreach ($name in $saved.Keys) {
      if ($null -eq $saved[$name]) {
        Remove-ItemProperty -Path $EaOptionsKey -Name $name -ErrorAction SilentlyContinue
      } else {
        New-ItemProperty -Path $EaOptionsKey -Name $name -PropertyType DWord -Value ([int]$saved[$name]) -Force | Out-Null
      }
    }
  }
}

function Invoke-EaRepository {
  param([Parameter(Mandatory)][string]$Path, [Parameter(Mandatory)][scriptblock]$Body)
  $repository = New-Object -ComObject EA.Repository
  try {
    $repository.SuppressEADialogs = $true
    if (-not $repository.OpenFile($Path)) {
      throw "Enterprise Architect could not open ${Path}: $($repository.GetLastError())"
    }
    & $Body $repository
  } finally {
    try { $repository.CloseFile() } catch { Write-Host "closing the project: $_" }
    try { $repository.Exit() } catch { Write-Host "exiting Enterprise Architect: $_" }
    [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($repository)
    $repository = $null
    [GC]::Collect()
    [GC]::WaitForPendingFinalizers()
  }
}

# Rows of an SQL query against the open project, as objects with one
# property per column (lower case column names, as Enterprise Architect
# returns them).
function Get-EaRows {
  param([Parameter(Mandatory)]$Repository, [Parameter(Mandatory)][string]$Sql)
  $xml = [xml]$Repository.SQLQuery($Sql)
  $data = $xml.EADATA.Dataset_0.Data
  if ($null -eq $data -or $data -is [string]) { return @() }
  return @($data.Row)
}

# Writes $Value as JSON to $Path.
function Write-EaResult {
  param([Parameter(Mandatory)][string]$Path, [Parameter(Mandatory)]$Value)
  $json = ConvertTo-Json -InputObject $Value -Depth 10 -Compress
  [IO.File]::WriteAllText($Path, $json, (New-Object Text.UTF8Encoding $false))
}
