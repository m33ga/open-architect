# Builds the reference constructs of `cargo xtask ea reference` with
# Enterprise Architect's automation interface, in a project that is a copy
# of Enterprise Architect's own base project (EABase.qea).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File reference.ps1 -Project <copy of EABase.qea> -Spec reference.json -Result <file>
#
# Every construct of the specification is created the way Enterprise
# Architect's toolbox creates it (type, subtype, stereotype), with the same
# names and geometry Open Architect uses. Then every diagram is opened and
# saved as the diagram editor would, so the rows the editor writes on save
# (diagram links, styles) are there too. The log lists what could not be
# created through the automation interface.

param(
  [Parameter(Mandatory)][string]$Project,
  [Parameter(Mandatory)][string]$Spec,
  [Parameter(Mandatory)][string]$Result
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'compat.ps1')

$ref = Get-Content -Raw -LiteralPath $Spec | ConvertFrom-Json
$log = [ordered]@{ project = $Project; skipped = (New-List); errors = (New-List); diagrams = (New-List) }

function Skip([string]$what, [string]$why) { [void]$log.skipped.Add([ordered]@{ item = $what; reason = $why }) }
# Progress, one line per step, so a hung call (Enterprise Architect can stop
# on a modal error box until the time limit) shows where it stopped.
function Step([string]$what) { Write-Host $what }
function Fail([string]$what, $err) { [void]$log.errors.Add([ordered]@{ item = $what; error = [string]$err }) }

function Has($o, [string]$name) { $null -ne $o -and $null -ne $o.PSObject.Properties[$name] -and $null -ne $o.$name }

$scopes = @{ public = 'Public'; private = 'Private'; protected = 'Protected'; package = 'Package' }

# The type Enterprise Architect's toolbox creates for an Open Architect
# type name, when the entry of the specification does not say.
$elementTypes = @{
  StateLifeline = @('TimeLine', 0); ValueLifeline = @('TimeLine', 1)
  Initial = @('StateNode', 3); Final = @('StateNode', 4)
  ActivityFinal = @('StateNode', 101); FlowFinal = @('StateNode', 102)
  History = @('StateNode', 5); DeepHistory = @('StateNode', 15); Junction = @('StateNode', 10)
  Choice = @('StateNode', 11); Terminate = @('StateNode', 12)
  # Enterprise Architect stores an activity object node as an Object element.
  ObjectNode = @('Object', 0)
}
$fragmentOperators = @{ alt = 0; opt = 1; break = 2; par = 3; loop = 4; critical = 5; neg = 6; assert = 7; strict = 8; seq = 9; ignore = 10; consider = 11 }

Invoke-EaProject -Path $Project -Body {
  param($repo)
try {
  try { $repo.EnableUIUpdates = $false } catch { }
  $root = $repo.Models.GetAt(0)
  $pkg = $root.Packages.AddNew($ref.package, 'Package')
  if (-not $pkg.Update()) { throw "package $($ref.package): $($pkg.GetLastError())" }
  [void]$root.Packages.Refresh()
  $pkg = $repo.GetPackageByID($pkg.PackageID)
  if ($null -eq $pkg.Elements) { throw 'the new package has no Elements collection' }
  $elements = @{}
  $diagramIds = New-List

  function SetStereotypes($item, $list) {
    if ($list) { $item.StereotypeEx = ($list -join ',') }
  }

  function AddTags($item, $tags) {
    foreach ($t in $tags) {
      $tv = $item.TaggedValues.AddNew($t.name, [string]$t.value)
      [void]$tv.Update()
    }
    if ($tags) { [void]$item.TaggedValues.Refresh() }
  }

  function SetMultiplicity($attr, [string]$m) {
    if (-not $m) { return }
    $parts = $m -split '\.\.'
    if ($parts.Count -eq 2) { $attr.LowerBound = $parts[0]; $attr.UpperBound = $parts[1] } else { $attr.LowerBound = $m; $attr.UpperBound = $m }
  }

  function NewElement($owner, $e, [bool]$embedded) {
    Step "element $($e.n) ($($e.t))"
    $type = $e.t; $subtype = $null; $stereo = $null
    if ($elementTypes.ContainsKey($e.t)) { $type = $elementTypes[$e.t][0]; $subtype = $elementTypes[$e.t][1] }
    # Activity diagrams use the activity initial and final nodes (as EAExample does).
    if ($dtype -in @('Activity', 'InteractionOverview')) {
      if ($e.t -eq 'Initial') { $subtype = 100 } elseif ($e.t -eq 'Final') { $subtype = 101 }
    }
    if (Has $e 'ea') {
      if (Has $e.ea 'type') { $type = $e.ea.type }
      if (Has $e.ea 'subtype') { $subtype = $e.ea.subtype }
      if (Has $e.ea 'stereotype') { $stereo = $e.ea.stereotype }
    }
    try { $el = $owner.Elements.AddNew($e.n, $type) } catch { Fail "element $($e.n): AddNew($type)" $_.Exception.Message; return $null }
    if ($null -ne $subtype) { $el.Subtype = [int]$subtype }
    if ($stereo) { $el.Stereotype = $stereo }
    SetStereotypes $el $e.stereotypes
    if (Has $e 'alias') { $el.Alias = $e.alias }
    if (Has $e 'notes') { $el.Notes = $e.notes }
    if (Has $e 'status') { $el.Status = $e.status }
    if ((Has $e 'is_abstract') -and $e.is_abstract) { $el.Abstract = '1' }
    if ((Has $e 'operator') -and $fragmentOperators.ContainsKey($e.operator)) { $el.Subtype = $fragmentOperators[$e.operator] }
    if (-not $el.Update()) { Fail "element $($e.n)" $el.GetLastError() }
    [void]$owner.Elements.Refresh()
    # The object AddNew returned can stop naming this element once its
    # collection is refreshed or its partitions are updated (a state with
    # regions later reported another element's ElementID), so the element is
    # fetched again by the id it got when it was first saved.
    $id = $el.ElementID
    $elements[$e.n] = $el
    $pos = 0
    foreach ($a in $e.attributes) {
      $at = $el.Attributes.AddNew($a.name, [string]$a.type)
      if (Has $a 'scope') { $at.Visibility = $scopes[$a.scope] }
      if (Has $a 'default') { $at.Default = $a.default }
      if ((Has $a 'is_static') -and $a.is_static) { $at.IsStatic = $true }
      if ((Has $a 'is_literal') -and $a.is_literal) { $at.Stereotype = 'enum' }
      SetMultiplicity $at $a.multiplicity
      SetStereotypes $at $a.stereotypes
      $at.Pos = $pos; $pos++
      if (-not $at.Update()) { Fail "attribute $($e.n).$($a.name)" $at.GetLastError() }
    }
    if ($e.attributes) { [void]$el.Attributes.Refresh() }
    $pos = 0
    foreach ($o in $e.operations) {
      $m = $el.Methods.AddNew($o.name, [string]$o.return_type)
      if (Has $o 'scope') { $m.Visibility = $scopes[$o.scope] }
      if ((Has $o 'is_static') -and $o.is_static) { $m.IsStatic = $true }
      if ((Has $o 'is_abstract') -and $o.is_abstract) { $m.Abstract = $true }
      $m.Pos = $pos; $pos++
      if (-not $m.Update()) { Fail "operation $($e.n).$($o.name)" $m.GetLastError() }
      $ppos = 0
      foreach ($p in $o.parameters) {
        $pa = $m.Parameters.AddNew($p.name, [string]$p.type)
        $pa.Kind = if (Has $p 'direction') { $p.direction } else { 'in' }
        if (Has $p 'default') { $pa.Default = $p.default }
        $pa.Position = $ppos; $ppos++
        if (-not $pa.Update()) { Fail "parameter $($e.n).$($o.name).$($p.name)" $pa.GetLastError() }
      }
      if ($o.parameters) { [void]$m.Parameters.Refresh() }
    }
    if ($e.operations) { [void]$el.Methods.Refresh() }
    AddTags $el $e.tags
    if (Has $e 'operands') {
      foreach ($name in $e.operands) {
        try {
          $part = $el.Partitions.AddNew($name, '')
          $part.Size = 100
          if ($e.t -eq 'InteractionFragment') { $part.Operator = '' }
        } catch { Fail "partition $($e.n).$name" $_ }
      }
      if (-not $el.Update()) { Fail "partitions of $($e.n)" $el.GetLastError() }
    }
    if ((Has $e 'states') -or (Has $e 'transitions')) {
      Skip "timeline of $($e.n)" 'the automation interface offers no call for the states and transitions of a timing lifeline'
    }
    $el = $repo.GetElementByID($id)
    $elements[$e.n] = $el
    $el
  }

  function Place($diagram, $el, $g) {
    Step "place $($el.Name)"
    $x = [int]$g.x; $y = [int]$g.y; $w = [int]$g.w; $h = [int]$g.h
    try {
      $o = $diagram.DiagramObjects.AddNew("l=$x;r=$($x + $w);t=$y;b=$($y + $h);", '')
      $o.ElementID = $el.ElementID
      if (-not $o.Update()) { Fail "diagram object $($el.Name)" $o.GetLastError() }
      $o
    } catch { Fail "diagram object $($el.Name) ($($el.Type))" $_.Exception.Message; $null }
  }

  $connectorTypes = @{
    Composition = @{ type = 'Aggregation'; subtype = 'Strong'; aggregation = 2 }
    Aggregation = @{ type = 'Aggregation'; subtype = 'Weak'; aggregation = 1 }
    Realization = @{ type = 'Realisation' }
    Include = @{ type = 'UseCase'; subtype = 'Includes'; stereotype = 'include' }
    Extend = @{ type = 'UseCase'; subtype = 'Extends'; stereotype = 'extend' }
    Trace = @{ type = 'Abstraction'; stereotype = 'trace' }
    Message = @{ type = 'Sequence' }
  }
  $navigability = @{ navigable = 'Navigable'; non_navigable = 'Non-Navigable'; unspecified = 'Unspecified' }

  function SetEnd($end, $endSpec) {
    if ($null -eq $endSpec) { return }
    if (Has $endSpec 'role') { $end.Role = $endSpec.role }
    if (Has $endSpec 'multiplicity') { $end.Cardinality = $endSpec.multiplicity }
    if (Has $endSpec 'navigability') { $end.Navigable = $navigability[$endSpec.navigability] }
    [void]$end.Update()
  }

  function NewConnector($c, [string]$diagramKind, $diagram, [int]$seq) {
    Step "connector $($c.t) $($c.s) -> $($c.d)"
    $src = $elements[$c.s]; $dst = $elements[$c.d]
    if (-not $src -or -not $dst) { Fail "connector $($c.s) -> $($c.d)" 'unknown end'; return }
    $kind = if (Has $c 't') { $c.t } else { 'Message' }
    $map = if ($connectorTypes.ContainsKey($kind)) { $connectorTypes[$kind] } else { @{ type = $kind } }
    if ($kind -eq 'Message' -and $diagramKind -eq 'Collaboration') { $map = @{ type = 'Collaboration' } }
    $name = if (Has $c 'name') { $c.name } else { '' }
    $con = $src.Connectors.AddNew($name, $map.type)
    $con.SupplierID = $dst.ElementID
    if ($map.subtype) { $con.Subtype = $map.subtype }
    if ($map.stereotype) { $con.Stereotype = $map.stereotype }
    SetStereotypes $con $c.stereotypes
    if (Has $c 'guard') { $con.TransitionGuard = $c.guard }
    if ($kind -eq 'Message') {
      $con.DiagramID = $diagram.DiagramID
      $con.SequenceNo = $seq
    }
    if (-not $con.Update()) { Fail "connector $($c.s) -> $($c.d)" $con.GetLastError(); return }
    if ($map.aggregation) { $con.SupplierEnd.Aggregation = $map.aggregation; [void]$con.SupplierEnd.Update() }
    SetEnd $con.ClientEnd $c.source_end
    SetEnd $con.SupplierEnd $c.target_end
    if ($kind -eq 'Message') {
      if (Has $c 'arguments') { Skip "arguments of message $name" 'the automation interface offers no property for message arguments' }
      if ((Has $c 'kind') -and $c.kind -eq 'asynchronous') { Skip "asynchronous kind of message $name" 'set through MiscData, read only in the automation interface' }
      if ((Has $c 'kind') -and $c.kind -eq 'reply') { Skip "reply kind of message $name" 'set through MiscData, read only in the automation interface' }
    }
    [void]$con.Update()
    [void]$src.Connectors.Refresh()
    $con
  }

  foreach ($d in $ref.diagrams) {
    Step "diagram $($d.name)"
    $dtype = if ((Has $d 'ea') -and (Has $d.ea 'type')) { $d.ea.type } else { $d.type }
    $diagram = $pkg.Diagrams.AddNew($d.name, $dtype)
    if (-not $diagram.Update()) { Fail "diagram $($d.name)" $diagram.GetLastError(); continue }
    [void]$pkg.Diagrams.Refresh()
    [void]$diagramIds.Add($diagram.DiagramID)
    [void]$log.diagrams.Add([ordered]@{ name = $d.name; type = $dtype; id = $diagram.DiagramID })

    foreach ($p in $d.packages) {
      $sub = $pkg.Packages.AddNew($p.n, 'Package')
      [void]$sub.Update()
      [void]$pkg.Packages.Refresh()
      $elements[$p.n] = $sub.Element
      [void](Place $diagram $sub.Element $p)
    }
    foreach ($e in $d.elements) {
      $el = NewElement $pkg $e $false
      if ($null -eq $el) { continue }
      if (Has $e 'classifier') { $el.ClassifierID = $elements[$e.classifier].ElementID; [void]$el.Update() }
      [void](Place $diagram $el $e)
    }
    foreach ($e in $d.embedded) {
      $owner = $elements[$e.owner]
      $el = NewElement $owner $e $true
      if ($null -eq $el) { continue }
      if (Has $e 'classifier') { $el.ClassifierID = $elements[$e.classifier].ElementID; [void]$el.Update() }
      [void](Place $diagram $el $e)
    }
    [void]$diagram.DiagramObjects.Refresh()
    foreach ($c in $d.connectors) { [void](NewConnector $c $dtype $diagram 0) }
    $seq = 1
    foreach ($m in $d.messages) { [void](NewConnector $m $dtype $diagram $seq); $seq++ }
    foreach ($n in $d.notes) {
      $kind = if (Has $n 'kind') { $n.kind } else { 'note' }
      $etype = @{ note = 'Note'; text = 'Text'; boundary = 'Boundary' }[$kind]
      $el = $pkg.Elements.AddNew('', $etype)
      $el.Notes = $n.text
      if ($kind -eq 'boundary') { $el.Name = $n.text }
      [void]$el.Update()
      [void]$pkg.Elements.Refresh()
      [void](Place $diagram $el $n)
      foreach ($target in $n.attach_to) {
        $link = $el.Connectors.AddNew('', 'NoteLink')
        $link.SupplierID = $elements[$target].ElementID
        [void]$link.Update()
      }
    }
    [void]$diagram.Update()
    foreach ($l in $d.links) {
      Skip "line style of $($l.connector -join ' -> ') on $($d.name)" 'set when the diagram is saved; see links in the log'
    }
    foreach ($a in $d.appearance) {
      $el = $elements[$a.element]
      foreach ($o in (Each $diagram.DiagramObjects)) {
        if ($o.ElementID -ne $el.ElementID) { continue }
        if (Has $a 'fill') { $o.BackgroundColor = [Convert]::ToInt32($a.fill.Substring(5, 2) + $a.fill.Substring(3, 2) + $a.fill.Substring(1, 2), 16) }
        if (Has $a 'line_color') { $o.BorderColor = [Convert]::ToInt32($a.line_color.Substring(5, 2) + $a.line_color.Substring(3, 2) + $a.line_color.Substring(1, 2), 16) }
        if (Has $a 'line_width') { $o.BorderLineWidth = [int]$a.line_width }
        if (Has $a 'font_color') { $o.FontColor = [Convert]::ToInt32($a.font_color.Substring(5, 2) + $a.font_color.Substring(3, 2) + $a.font_color.Substring(1, 2), 16) }
        if ((Has $a 'bold') -and $a.bold) { $o.FontBold = $true }
        if (-not $o.Update()) { Fail "appearance of $($a.element)" $o.GetLastError() }
      }
    }
  }

  # Open and save every diagram as the diagram editor does.
  foreach ($id in $diagramIds) {
    try {
      $repo.OpenDiagram($id)
      $repo.SaveDiagram($id)
      $repo.CloseDiagram($id)
    } catch { Fail "open and save diagram $id" $_ }
  }
  $last = $repo.GetLastError()
  if ($last) { Fail 'repository' $last }
  Write-EaResult -Path $Result -Value $log
  "ea reference: $($log.diagrams.Count) diagrams, $($log.skipped.Count) skipped, $($log.errors.Count) errors"
} catch {
  # Which step failed; Invoke-EaProject still closes the project.
  Write-Host $_.ScriptStackTrace
  throw
}
}
