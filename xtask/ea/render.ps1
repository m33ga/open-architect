# Exports every diagram of a project as a PNG with Enterprise Architect's
# own image export, and lists them.
#
#   render.ps1 -Project <file> -Out <dir> -Result <file> [-Diagram <guid>,...]
#
# The result is an array of { id, guid, name, type, path, file } in diagram
# order; `path` is the browser path as Open Architect writes it (packages,
# then owning elements, then the diagram name, joined with `/`).
param(
  [Parameter(Mandatory)][string]$Project,
  [Parameter(Mandatory)][string]$Out,
  [Parameter(Mandatory)][string]$Result,
  [string[]]$Diagram = @()
)
. (Join-Path $PSScriptRoot 'common.ps1')

New-Item -ItemType Directory -Force $Out | Out-Null
Invoke-EaProject -Path $Project -Body {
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

  $project = $repository.GetProjectInterface()
  $rows = Get-EaRows $repository 'SELECT Diagram_ID, ea_guid, Name, Diagram_Type, Package_ID, ParentID FROM t_diagram ORDER BY Diagram_ID'
  $wanted = @{}
  foreach ($g in @($Diagram | ForEach-Object { $_ -split ',' } | Where-Object { $_ })) { $wanted[$g.ToUpperInvariant()] = $true }
  $list = New-Object Collections.ArrayList
  foreach ($row in $rows) {
    if ($wanted.Count -gt 0 -and -not $wanted.ContainsKey($row.ea_guid.ToUpperInvariant())) { continue }
    $owner = if ([int]$row.ParentID -ne 0) { ElementPath ([int]$row.ParentID) } else { PackagePath ([int]$row.Package_ID) }
    $file = Join-Path $Out ('d{0}.png' -f $row.Diagram_ID)
    if (Test-Path $file) { Remove-Item $file }
    if (-not $project.PutDiagramImageToFile($row.ea_guid, $file, 1)) {
      throw "Enterprise Architect could not export diagram $($row.ea_guid): $($project.GetLastError())"
    }
    [void]$list.Add([ordered]@{
        id = [int]$row.Diagram_ID
        guid = $row.ea_guid
        name = $row.Name
        type = $row.Diagram_Type
        path = "$owner/$($row.Name)"
        file = $file
      })
    Write-Host ('exported {0} {1}' -f $row.Diagram_Type, "$owner/$($row.Name)")
  }
  Write-EaResult -Path $Result -Value @($list)
}
