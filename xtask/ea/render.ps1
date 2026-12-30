# Exports every diagram of a project as a PNG with Enterprise Architect's
# own image export, and lists them.
#
#   render.ps1 -Project <file> -Out <dir> -Progress <file> -Result <file>
#              [-Diagram <guid>,...] [-Types <type>,...] [-Sample <n>]
#
# -Diagram keeps only the diagrams with those GUIDs, -Types only those of
# the given diagram types (Logical, Sequence, ...), and -Sample at most n
# diagrams of each type, spread evenly over the type's diagrams in diagram
# order.
#
# Progress is a JSON lines file: first { plan: [{ id, guid, type, path },
# ...] } with the diagrams to export in order, then one line per diagram, either
# { id, guid, name, type, path, file, extent } or { id, guid, type, path,
# error }.
# Diagrams already in the file are skipped, so a run that Enterprise
# Architect broke off can be resumed. `path` is the browser path as Open
# Architect writes it (packages, then owning elements, then the diagram
# name, joined with `/`), and `extent` is [left, top, right, bottom] of the
# diagram's objects, with y growing downwards, or null for a diagram
# without objects. The result is the number of diagrams exported by this
# run.
param(
  [int]$ImageScale = 137,
  [int]$ImageFrame = 1,
  [Parameter(Mandatory)][string]$Project,
  [Parameter(Mandatory)][string]$Out,
  [Parameter(Mandatory)][string]$Progress,
  [Parameter(Mandatory)][string]$Result,
  [string[]]$Diagram = @(),
  [string[]]$Types = @(),
  [int]$Sample = 0
)
. (Join-Path $PSScriptRoot 'common.ps1')

New-Item -ItemType Directory -Force $Out | Out-Null

function Add-Progress($value) {
  $line = (ConvertTo-Json -InputObject $value -Depth 10 -Compress) + "`n"
  [IO.File]::AppendAllText($Progress, $line, (New-Object Text.UTF8Encoding $false))
}
$options = @{ IMG_SCALE_FACTOR3 = $ImageScale; SAVE_IMAGE_FRAME = $ImageFrame }
Invoke-EaProject -Path $Project -Options $options -Body {
  param($repository)
  $packages = @{}
  foreach ($p in Get-EaRows $repository 'SELECT Package_ID, Parent_ID, Name FROM t_package') {
    $packages[[int]$p.Package_ID] = $p
  }
  $objects = @{}
  foreach ($o in Get-EaRows $repository 'SELECT Object_ID, ParentID, Package_ID, Name FROM t_object') {
    $objects[[int]$o.Object_ID] = $o
  }
  function PackagePath([int]$id) {
    $names = @()
    $guard = 0
    while ($packages.ContainsKey($id) -and $guard -lt 10000) {
      $p = $packages[$id]
      $names = , $p.Name + $names
      $id = [int]$p.Parent_ID
      $guard++
    }
    return ($names -join '/')
  }
  function ElementPath([int]$id) {
    $names = @()
    $package = 0
    $guard = 0
    while ($objects.ContainsKey($id) -and $guard -lt 10000) {
      $o = $objects[$id]
      $names = , $o.Name + $names
      $package = [int]$o.Package_ID
      $id = [int]$o.ParentID
      $guard++
    }
    return ((@(PackagePath $package) + $names) -join '/')
  }

  function DiagramPath($row) {
    $owner = if ([int]$row.ParentID -ne 0) { ElementPath ([int]$row.ParentID) } else { PackagePath ([int]$row.Package_ID) }
    return "$owner/$($row.Name)"
  }

  $extents = @{}
  $extentQuery = 'SELECT Diagram_ID, MIN(RectLeft) AS l, MIN(ABS(RectTop)) AS t, MAX(RectRight) AS r, MAX(ABS(RectBottom)) AS b FROM t_diagramobjects GROUP BY Diagram_ID'
  foreach ($e in Get-EaRows $repository $extentQuery) {
    $extents[[int]$e.Diagram_ID] = @([int]$e.l, [int]$e.t, [int]$e.r, [int]$e.b)
  }

  $project = $repository.GetProjectInterface()
  $rows = Get-EaRows $repository 'SELECT Diagram_ID, ea_guid, Name, Diagram_Type, Package_ID, ParentID FROM t_diagram ORDER BY Diagram_ID'
  $wanted = @{}
  foreach ($g in @($Diagram | ForEach-Object { $_ -split ',' } | Where-Object { $_ })) { $wanted[$g.ToUpperInvariant()] = $true }
  $rows = @($rows | Where-Object { $wanted.Count -eq 0 -or $wanted.ContainsKey($_.ea_guid.ToUpperInvariant()) })
  $kinds = @{}
  foreach ($t in @($Types | ForEach-Object { $_ -split ',' } | Where-Object { $_ })) { $kinds[$t.Trim().ToUpperInvariant()] = $true }
  if ($kinds.Count -gt 0) {
    $rows = @($rows | Where-Object { $kinds.ContainsKey(([string]$_.Diagram_Type).ToUpperInvariant()) })
  }
  if ($Sample -gt 0) {
    $keep = @{}
    foreach ($group in ($rows | Group-Object Diagram_Type)) {
      $members = @($group.Group)
      $n = [Math]::Min($Sample, $members.Count)
      for ($i = 0; $i -lt $n; $i++) {
        $at = if ($n -eq 1) { 0 } else { [int][Math]::Round($i * ($members.Count - 1) / ($n - 1)) }
        $keep[$members[$at].ea_guid] = $true
      }
    }
    $rows = @($rows | Where-Object { $keep.ContainsKey($_.ea_guid) })
  }
  $handled = @{}
  if (Test-Path $Progress) {
    foreach ($line in Get-Content $Progress) {
      $entry = $line | ConvertFrom-Json
      if ($entry.PSObject.Properties.Name -contains 'guid') { $handled[$entry.guid] = $true }
    }
  } else {
    Add-Progress ([ordered]@{ plan = @($rows | ForEach-Object { [ordered]@{ id = [int]$_.Diagram_ID; guid = $_.ea_guid; type = $_.Diagram_Type; path = (DiagramPath $_) } }) })
  }
  $count = 0
  foreach ($row in $rows) {
    if ($handled.ContainsKey($row.ea_guid)) { continue }
    $file = Join-Path $Out ('d{0}.png' -f $row.Diagram_ID)
    $path = DiagramPath $row
    if (Test-Path $file) { Remove-Item $file }
    $exported = $false
    $failure = ''
    $broken = $false
    try {
      $exported = $project.PutDiagramImageToFile($row.ea_guid, $file, 1)
      if (-not $exported) { $failure = "$($project.GetLastError())" }
    } catch {
      $failure = "$_"
      $broken = $true
    }
    if (-not $exported -or -not (Test-Path $file)) {
      if (-not $failure) { $failure = 'no image written' }
      Add-Progress ([ordered]@{ id = [int]$row.Diagram_ID; guid = $row.ea_guid; type = $row.Diagram_Type; path = $path; error = $failure })
      Write-Host ('failed   {0} {1}: {2}' -f $row.Diagram_Type, $path, $failure)
      # After an export threw, Enterprise Architect fails every export
      # that follows: end this run; xtask resumes in a new one.
      if ($broken) { throw "Enterprise Architect broke off on $path" }
      continue
    }
    Add-Progress ([ordered]@{
        id = [int]$row.Diagram_ID
        guid = $row.ea_guid
        name = $row.Name
        type = $row.Diagram_Type
        path = $path
        file = $file
        extent = $extents[[int]$row.Diagram_ID]
      })
    $count++
    Write-Host ('exported {0} {1}' -f $row.Diagram_Type, $path)
  }
  Write-EaResult -Path $Result -Value $count
}
