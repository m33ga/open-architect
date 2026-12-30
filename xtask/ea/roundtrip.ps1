# The Enterprise Architect half of `cargo xtask ea roundtrip`: opens a
# project written by Open Architect, loads and saves every item through
# the automation interface, adds one new item of each main kind, and saves.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File roundtrip.ps1 -Project <copy> -Result <file>
#
# The log lists every error Enterprise Architect reported (on open, on
# `Update()` of an item, on saving a diagram), what was added, and what
# the automation interface offers to validate a project.

param(
  [Parameter(Mandatory)][string]$Project,
  [Parameter(Mandatory)][string]$Result
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'compat.ps1')

$log = [ordered]@{
  project = $Project; openError = ''; errors = (New-List); counts = [ordered]@{}; added = (New-List)
  validation = [ordered]@{ members = (New-List); results = (New-List) }
}
function Fail([string]$what, $err) { [void]$log.errors.Add([ordered]@{ item = $what; error = [string]$err }) }

function Touch($item, [string]$what) {
  try {
    if (-not $item.Update()) { Fail $what $item.GetLastError() }
  } catch { Fail $what $_ }
}

Invoke-EaProject -Path $Project -Body {
  param($repo)
try {
  try { $repo.EnableUIUpdates = $false } catch { }
  $log.openError = [string]$repo.GetLastError()

  $n = @{ elements = 0; attributes = 0; operations = 0; parameters = 0; connectors = 0; diagrams = 0; objects = 0; links = 0; packages = 0 }
  foreach ($row in (Sql $repo 'SELECT Package_ID FROM t_package')) {
    $p = $repo.GetPackageByID([int]$row.Package_ID)
    if (-not $p) { Fail "package $($row.Package_ID)" 'not loaded'; continue }
    Touch $p "package $($p.Name)"; $n.packages++
  }
  foreach ($row in (Sql $repo "SELECT Object_ID FROM t_object WHERE Object_Type <> 'Package'")) {
    $e = $repo.GetElementByID([int]$row.Object_ID)
    if (-not $e) { Fail "element $($row.Object_ID)" 'not loaded'; continue }
    foreach ($a in (Each $e.Attributes)) { Touch $a "attribute $($e.Name).$($a.Name)"; $n.attributes++ }
    foreach ($m in (Each $e.Methods)) {
      foreach ($p in (Each $m.Parameters)) { Touch $p "parameter $($e.Name).$($m.Name).$($p.Name)"; $n.parameters++ }
      Touch $m "operation $($e.Name).$($m.Name)"; $n.operations++
    }
    Touch $e "element $($e.Type) $($e.Name)"; $n.elements++
  }
  foreach ($row in (Sql $repo 'SELECT Connector_ID FROM t_connector')) {
    $c = $repo.GetConnectorByID([int]$row.Connector_ID)
    if (-not $c) { Fail "connector $($row.Connector_ID)" 'not loaded'; continue }
    Touch $c "connector $($c.Type) $($c.Name)"; $n.connectors++
  }
  $diagramIds = @()
  foreach ($row in (Sql $repo 'SELECT Diagram_ID FROM t_diagram')) {
    $d = $repo.GetDiagramByID([int]$row.Diagram_ID)
    if (-not $d) { Fail "diagram $($row.Diagram_ID)" 'not loaded'; continue }
    foreach ($o in (Each $d.DiagramObjects)) { Touch $o "diagram object $($o.ElementID) on $($d.Name)"; $n.objects++ }
    foreach ($l in (Each $d.DiagramLinks)) { Touch $l "diagram link $($l.ConnectorID) on $($d.Name)"; $n.links++ }
    Touch $d "diagram $($d.Name)"; $n.diagrams++
    $diagramIds += $d.DiagramID
  }
  foreach ($id in $diagramIds) {
    try { $repo.OpenDiagram($id); $repo.SaveDiagram($id); $repo.CloseDiagram($id) } catch { Fail "open and save diagram $id" $_ }
  }
  $log.counts = $n

  # One new item of each main kind.
  $root = $repo.Models.GetAt(0)
  $pkg = $root.Packages.AddNew('Added by Enterprise Architect', 'Package'); Touch $pkg 'new package'; [void]$root.Packages.Refresh()
  $a = $pkg.Elements.AddNew('EA class A', 'Class'); Touch $a 'new class A'
  $b = $pkg.Elements.AddNew('EA class B', 'Interface'); Touch $b 'new interface B'
  $att = $a.Attributes.AddNew('eaAttribute', 'int'); Touch $att 'new attribute'
  $op = $a.Methods.AddNew('eaOperation', 'void'); Touch $op 'new operation'
  $par = $op.Parameters.AddNew('eaParameter', 'String'); Touch $par 'new parameter'
  $tv = $a.TaggedValues.AddNew('eaTag', 'value'); Touch $tv 'new tagged value'
  $con = $a.Connectors.AddNew('eaAssociation', 'Association'); $con.SupplierID = $b.ElementID; Touch $con 'new connector'
  $real = $a.Connectors.AddNew('', 'Realisation'); $real.SupplierID = $b.ElementID; Touch $real 'new realization'
  $d = $pkg.Diagrams.AddNew('EA diagram', 'Logical'); Touch $d 'new diagram'
  $oa = $d.DiagramObjects.AddNew('l=40;r=160;t=40;b=110;', ''); $oa.ElementID = $a.ElementID; Touch $oa 'new diagram object A'
  $ob = $d.DiagramObjects.AddNew('l=300;r=420;t=40;b=110;', ''); $ob.ElementID = $b.ElementID; Touch $ob 'new diagram object B'
  $note = $pkg.Elements.AddNew('', 'Note'); $note.Notes = 'Added by Enterprise Architect'; Touch $note 'new note'
  $on = $d.DiagramObjects.AddNew('l=40;r=200;t=200;b=260;', ''); $on.ElementID = $note.ElementID; Touch $on 'new diagram object note'
  try { $repo.OpenDiagram($d.DiagramID); $repo.SaveDiagram($d.DiagramID); $repo.CloseDiagram($d.DiagramID) } catch { Fail 'open and save new diagram' $_ }
  foreach ($x in @('package', 'class', 'interface', 'attribute', 'operation', 'parameter', 'tagged value', 'association', 'realization', 'diagram', 'diagram objects', 'note')) { [void]$log.added.Add($x) }

  # What the automation interface offers to validate a project.
  $pi = $repo.GetProjectInterface()
  foreach ($m in ($pi | Get-Member -MemberType Method)) {
    if ($m.Name -match 'Valid|Integrity|Check|Verify|Repair|Compact') { [void]$log.validation.members.Add($m.Definition) }
  }
  foreach ($m in ($repo | Get-Member -MemberType Method)) {
    if ($m.Name -match 'Valid|Integrity|Check|Verify|Repair|Compact') { [void]$log.validation.members.Add('Repository.' + $m.Definition) }
  }
  try {
    $guid = $pi.GUIDtoXML($root.PackageGUID)
    $ok = $pi.ValidatePackage($guid)
    [void]$log.validation.results.Add([ordered]@{ call = 'Project.ValidatePackage(root)'; result = [string]$ok })
  } catch { [void]$log.validation.results.Add([ordered]@{ call = 'Project.ValidatePackage(root)'; result = "error: $_" }) }

  $last = $repo.GetLastError()
  if ($last) { Fail 'repository' $last }
  Write-EaResult -Path $Result -Value $log
  "ea roundtrip: $($n.elements) elements, $($n.connectors) connectors, $($n.diagrams) diagrams touched, $($log.errors.Count) errors"
} catch {
  # Which step failed; Invoke-EaProject still closes the project.
  Write-Host $_.ScriptStackTrace
  throw
}
}
