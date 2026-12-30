# Writes Enterprise Architect's view of a project, read through its
# automation interface, as JSON (`cargo xtask ea dump`).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File dump.ps1 -Project <file> -Result <file>
#
# The view is what Enterprise Architect reports, not the stored rows: the
# package tree as its browser walks it, every element, attribute, operation,
# parameter, connector, diagram, diagram object and diagram link with the
# properties of the automation interface that Open Architect models, and the
# items that exist in the tables but that the browser does not reach.
# Identifiers become GUIDs so the result compares with Open Architect's view
# of the same file. The script never saves the project.

param(
  [Parameter(Mandatory)][string]$Project,
  [Parameter(Mandatory)][string]$Result,
  # Stop after this many elements (0: no limit). A large model such as
  # EAExample takes an hour through COM; a sample is enough to compare.
  [int]$MaxElements = 0
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'compat.ps1')

function TagList($collection, [string]$kind) {
  $list = @()
  foreach ($t in (Each $collection)) {
    switch ($kind) {
      'role' { $list += [ordered]@{ name = P $t 'Tag'; value = P $t 'Value'; notes = '' } }
      default { $list += [ordered]@{ name = P $t 'Name'; value = P $t 'Value'; notes = P $t 'Notes' } }
    }
  }
  , $list
}

function ConstraintList($collection) {
  $list = @()
  foreach ($c in (Each $collection)) {
    $list += [ordered]@{ name = P $c 'Name'; type = P $c 'Type'; status = P $c 'Status'; notes = P $c 'Notes'; weight = P $c 'Weight' }
  }
  , $list
}

function EndView($end) {
  [ordered]@{
    role = P $end 'Role'; roleType = P $end 'RoleType'; roleNote = P $end 'RoleNote'
    cardinality = P $end 'Cardinality'; navigable = P $end 'Navigable'; isNavigable = P $end 'IsNavigable'
    aggregation = P $end 'Aggregation'; containment = P $end 'Containment'; ordering = P $end 'Ordering'
    allowDuplicates = P $end 'AllowDuplicates'; derived = P $end 'Derived'; derivedUnion = P $end 'DerivedUnion'
    ownedByClassifier = P $end 'OwnedByClassifier'; isChangeable = P $end 'IsChangeable'
    qualifier = P $end 'Qualifier'; constraint = P $end 'Constraint'; visibility = P $end 'Visibility'
    stereotype = P $end 'Stereotype'; stereotypeEx = P $end 'StereotypeEx'; alias = P $end 'Alias'
    tags = TagList (P $end 'TaggedValues') 'role'
  }
}

$elementGuid = @{}
$connectorGuid = @{}
$diagramGuid = @{}
$packageGuid = @{}

function GuidOf([hashtable]$map, $id) {
  if ($null -eq $id -or [int]$id -eq 0) { return '' }
  if ($map.ContainsKey([int]$id)) { return $map[[int]$id] }
  return "#$id"
}

Invoke-EaProject -Path $Project -Body {
  param($repo)
try {
  try { $repo.EnableUIUpdates = $false } catch { }
  $view = [ordered]@{ project = (Split-Path -Leaf $Project); errors = (New-List); packages = (New-List); elements = (New-List); connectors = (New-List); diagrams = (New-List); unreached = [ordered]@{}; limited = ($MaxElements -gt 0) }

  foreach ($row in (Sql $repo 'SELECT Object_ID, ea_guid FROM t_object')) { $elementGuid[[int]$row.Object_ID] = $row.ea_guid }
  foreach ($row in (Sql $repo 'SELECT Connector_ID, ea_guid FROM t_connector')) { $connectorGuid[[int]$row.Connector_ID] = $row.ea_guid }
  foreach ($row in (Sql $repo 'SELECT Diagram_ID, ea_guid FROM t_diagram')) { $diagramGuid[[int]$row.Diagram_ID] = $row.ea_guid }
  foreach ($row in (Sql $repo 'SELECT Package_ID, ea_guid FROM t_package')) { $packageGuid[[int]$row.Package_ID] = $row.ea_guid }

  $seenElements = @{}
  $seenDiagrams = @{}
  $seenConnectors = @{}

  function DiagramView($d) {
    $objects = @()
    foreach ($o in (Each (P $d 'DiagramObjects'))) {
      $objects += [ordered]@{
        element = GuidOf $elementGuid (P $o 'ElementID')
        left = P $o 'left'; top = P $o 'top'; right = P $o 'right'; bottom = P $o 'bottom'
        sequence = P $o 'Sequence'; style = P $o 'Style'
        backgroundColor = P $o 'BackgroundColor'; borderColor = P $o 'BorderColor'; borderLineWidth = P $o 'BorderLineWidth'
        fontColor = P $o 'FontColor'; fontName = P $o 'FontName'; fontSize = P $o 'FontSize'
        fontBold = P $o 'FontBold'; fontItalic = P $o 'FontItalic'; fontUnderline = P $o 'FontUnderline'
        elementDisplayMode = P $o 'ElementDisplayMode'; isSelectable = P $o 'IsSelectable'
        showNotes = P $o 'ShowNotes'; showConstraints = P $o 'ShowConstraints'; showTags = P $o 'ShowTags'
        showPublicAttributes = P $o 'ShowPublicAttributes'; showPublicOperations = P $o 'ShowPublicOperations'
        featureStereotypesToHide = P $o 'FeatureStereotypesToHide'
      }
    }
    $links = @()
    foreach ($l in (Each (P $d 'DiagramLinks'))) {
      $links += [ordered]@{
        connector = GuidOf $connectorGuid (P $l 'ConnectorID')
        geometry = P $l 'Geometry'; style = P $l 'Style'; path = P $l 'Path'; isHidden = P $l 'IsHidden'
        lineColor = P $l 'LineColor'; lineWidth = P $l 'LineWidth'; lineStyle = P $l 'LineStyle'
        suppressSegment = P $l 'SuppressSegment'; hiddenLabels = P $l 'HiddenLabels'
        sourceInstanceUID = P $l 'SourceInstanceUID'; targetInstanceUID = P $l 'TargetInstanceUID'
      }
    }
    [ordered]@{
      guid = P $d 'DiagramGUID'; name = P $d 'Name'; type = P $d 'Type'; metaType = P $d 'MetaType'
      stereotype = P $d 'Stereotype'; stereotypeEx = P $d 'StereotypeEx'; notes = P $d 'Notes'
      author = P $d 'Author'; version = P $d 'Version'
      package = GuidOf $packageGuid (P $d 'PackageID'); parent = GuidOf $elementGuid (P $d 'ParentID')
      showDetails = P $d 'ShowDetails'; showPublic = P $d 'ShowPublic'; showPrivate = P $d 'ShowPrivate'
      showProtected = P $d 'ShowProtected'; showPackageContents = P $d 'ShowPackageContents'
      highlightImports = P $d 'HighlightImports'; isLocked = P $d 'IsLocked'
      orientation = P $d 'Orientation'; cx = P $d 'cx'; cy = P $d 'cy'; scale = P $d 'Scale'
      pageWidth = P $d 'PageWidth'; pageHeight = P $d 'PageHeight'
      extendedStyle = P $d 'ExtendedStyle'; styleEx = P $d 'StyleEx'; swimlanes = P $d 'Swimlanes'
      filterElements = P $d 'FilterElements'
      objects = $objects; links = $links
    }
  }

  function AttributeView($a) {
    [ordered]@{
      guid = P $a 'AttributeGUID'; name = P $a 'Name'; type = P $a 'Type'
      classifier = GuidOf $elementGuid (P $a 'ClassifierID'); visibility = P $a 'Visibility'
      stereotype = P $a 'Stereotype'; stereotypeEx = P $a 'StereotypeEx'; fqStereotype = P $a 'FQStereotype'
      containment = P $a 'Containment'; isStatic = P $a 'IsStatic'; isCollection = P $a 'IsCollection'
      isOrdered = P $a 'IsOrdered'; allowDuplicates = P $a 'AllowDuplicates'; isConst = P $a 'IsConst'
      isDerived = P $a 'IsDerived'; isID = P $a 'IsID'; lowerBound = P $a 'LowerBound'; upperBound = P $a 'UpperBound'
      container = P $a 'Container'; default = P $a 'Default'; notes = P $a 'Notes'; pos = P $a 'Pos'
      length = P $a 'Length'; precision = P $a 'Precision'; scale = P $a 'Scale'
      style = P $a 'Style'; styleEx = P $a 'StyleEx'; alias = P $a 'Alias'
      tags = TagList (P $a 'TaggedValues') 'plain'; constraints = ConstraintList (P $a 'Constraints')
    }
  }

  function MethodView($m) {
    $params = @()
    foreach ($p in (Each (P $m 'Parameters'))) {
      $params += [ordered]@{
        guid = P $p 'ParameterGUID'; name = P $p 'Name'; type = P $p 'Type'
        classifier = GuidOf $elementGuid (P $p 'ClassifierID'); kind = P $p 'Kind'; default = P $p 'Default'
        isConst = P $p 'IsConst'; notes = P $p 'Notes'; position = P $p 'Position'
        stereotype = P $p 'Stereotype'; stereotypeEx = P $p 'StereotypeEx'; style = P $p 'Style'; styleEx = P $p 'StyleEx'
        alias = P $p 'Alias'; tags = TagList (P $p 'TaggedValues') 'plain'
      }
    }
    [ordered]@{
      guid = P $m 'MethodGUID'; name = P $m 'Name'; returnType = P $m 'ReturnType'
      classifier = GuidOf $elementGuid (P $m 'ClassifierID'); visibility = P $m 'Visibility'
      stereotype = P $m 'Stereotype'; stereotypeEx = P $m 'StereotypeEx'; fqStereotype = P $m 'FQStereotype'
      concurrency = P $m 'Concurrency'; isStatic = P $m 'IsStatic'; abstract = P $m 'Abstract'
      isSynchronized = P $m 'IsSynchronized'; returnIsArray = P $m 'ReturnIsArray'; isConst = P $m 'IsConst'
      isPure = P $m 'IsPure'; isQuery = P $m 'IsQuery'; isRoot = P $m 'IsRoot'; isLeaf = P $m 'IsLeaf'
      notes = P $m 'Notes'; behavior = P $m 'Behavior'; code = P $m 'Code'; throws = P $m 'Throws'
      pos = P $m 'Pos'; style = P $m 'Style'; styleEx = P $m 'StyleEx'; alias = P $m 'Alias'
      parameters = $params; tags = TagList (P $m 'TaggedValues') 'plain'
      preConditions = ConstraintList (P $m 'PreConditions'); postConditions = ConstraintList (P $m 'PostConditions')
    }
  }

  function ElementView($e) {
    $attributes = @(); foreach ($a in (Each (P $e 'Attributes'))) { $attributes += AttributeView $a }
    $methods = @(); foreach ($m in (Each (P $e 'Methods'))) { $methods += MethodView $m }
    $partitions = @()
    foreach ($p in (Each (P $e 'Partitions'))) {
      $partitions += [ordered]@{ name = P $p 'Name'; size = P $p 'Size'; operator = P $p 'Operator'; note = P $p 'Note'; objectType = P $p 'ObjectType' }
    }
    $custom = @()
    foreach ($c in (Each (P $e 'CustomProperties'))) { $custom += [ordered]@{ name = P $c 'Name'; value = P $c 'Value' } }
    $misc = @(); foreach ($i in 0..3) { try { $misc += [string]$e.MiscData($i) } catch { $misc += $null } }
    [ordered]@{
      guid = P $e 'ElementGUID'; type = P $e 'Type'; subtype = P $e 'Subtype'; metaType = P $e 'MetaType'
      name = P $e 'Name'; alias = P $e 'Alias'; notes = P $e 'Notes'; status = P $e 'Status'
      stereotype = P $e 'Stereotype'; stereotypeEx = P $e 'StereotypeEx'; fqStereotype = P $e 'FQStereotype'
      visibility = P $e 'Visibility'; abstract = P $e 'Abstract'; multiplicity = P $e 'Multiplicity'
      classifier = GuidOf $elementGuid (P $e 'ClassifierID'); classifierName = P $e 'ClassifierName'; classifierType = P $e 'ClassifierType'
      propertyType = GuidOf $elementGuid (P $e 'PropertyType')
      package = GuidOf $packageGuid (P $e 'PackageID'); parent = GuidOf $elementGuid (P $e 'ParentID'); treePos = P $e 'TreePos'
      phase = P $e 'Phase'; version = P $e 'Version'; author = P $e 'Author'; complexity = P $e 'Complexity'
      persistence = P $e 'Persistence'; priority = P $e 'Priority'; difficulty = P $e 'Difficulty'
      isLeaf = P $e 'IsLeaf'; isRoot = P $e 'IsRoot'; isSpec = P $e 'IsSpec'; isActive = P $e 'IsActive'; isComposite = P $e 'IsComposite'
      genType = P $e 'Gentype'; genFile = P $e 'Genfile'; genLinks = P $e 'Genlinks'; header1 = P $e 'Header1'; header2 = P $e 'Header2'
      tag = P $e 'Tag'; runState = P $e 'RunState'; styleEx = P $e 'StyleEx'; eventFlags = P $e 'EventFlags'; actionFlags = P $e 'ActionFlags'
      miscData = $misc; compositeDiagram = (GuidOf $diagramGuid (P (P $e 'CompositeDiagram') 'DiagramID'))
      tags = TagList (P $e 'TaggedValues') 'plain'; constraints = ConstraintList (P $e 'Constraints')
      attributes = $attributes; methods = $methods; partitions = $partitions; customProperties = $custom
    }
  }

  function ConnectorView($c) {
    $misc = @(); foreach ($i in 0..4) { try { $misc += [string]$c.MiscData($i) } catch { $misc += $null } }
    [ordered]@{
      guid = P $c 'ConnectorGUID'; type = P $c 'Type'; subtype = P $c 'Subtype'; metaType = P $c 'MetaType'
      name = P $c 'Name'; alias = P $c 'Alias'; notes = P $c 'Notes'; direction = P $c 'Direction'
      stereotype = P $c 'Stereotype'; stereotypeEx = P $c 'StereotypeEx'; fqStereotype = P $c 'FQStereotype'
      client = GuidOf $elementGuid (P $c 'ClientID'); supplier = GuidOf $elementGuid (P $c 'SupplierID')
      routeStyle = P $c 'RouteStyle'; color = P $c 'Color'; width = P $c 'Width'
      isLeaf = P $c 'IsLeaf'; isRoot = P $c 'IsRoot'; isSpec = P $c 'IsSpec'
      sequenceNo = P $c 'SequenceNo'; diagram = GuidOf $diagramGuid (P $c 'DiagramID')
      stateFlags = P $c 'StateFlags'; eventFlags = P $c 'EventFlags'
      transitionGuard = P $c 'TransitionGuard'; transitionEvent = P $c 'TransitionEvent'; transitionAction = P $c 'TransitionAction'
      styleEx = P $c 'StyleEx'; virtualInheritance = P $c 'VirtualInheritance'
      startPointX = P $c 'StartPointX'; startPointY = P $c 'StartPointY'; endPointX = P $c 'EndPointX'; endPointY = P $c 'EndPointY'
      miscData = $misc
      clientEnd = EndView (P $c 'ClientEnd'); supplierEnd = EndView (P $c 'SupplierEnd')
      tags = TagList (P $c 'TaggedValues') 'plain'; constraints = ConstraintList (P $c 'Constraints')
    }
  }

  function WalkElement($e) {
    $id = [int](P $e 'ElementID')
    if ($seenElements.ContainsKey($id)) { return }
    if ($MaxElements -gt 0 -and $seenElements.Count -ge $MaxElements) { return }
    $seenElements[$id] = $true
    [void]$view.elements.Add((ElementView $e))
    foreach ($d in (Each (P $e 'Diagrams'))) { WalkDiagram $d }
    foreach ($c in (Each (P $e 'Elements'))) { WalkElement $c }
    foreach ($c in (Each (P $e 'Connectors'))) {
      $cid = [int](P $c 'ConnectorID')
      if (-not $seenConnectors.ContainsKey($cid)) { $seenConnectors[$cid] = $true; [void]$view.connectors.Add((ConnectorView $c)) }
    }
  }

  function WalkDiagram($d) {
    $id = [int](P $d 'DiagramID')
    if ($seenDiagrams.ContainsKey($id)) { return }
    $seenDiagrams[$id] = $true
    [void]$view.diagrams.Add((DiagramView $d))
  }

  function WalkPackage($p) {
    $el = P $p 'Element'
    [void]$view.packages.Add([ordered]@{
      guid = P $p 'PackageGUID'; name = P $p 'Name'; parent = GuidOf $packageGuid (P $p 'ParentID')
      notes = P $p 'Notes'; version = P $p 'Version'; treePos = P $p 'TreePos'; flags = P $p 'Flags'
      isNamespace = P $p 'IsNamespace'; isModel = P $p 'IsModel'; isControlled = P $p 'IsControlled'
      stereotype = if ($el) { P $el 'Stereotype' } else { '' }; stereotypeEx = if ($el) { P $el 'StereotypeEx' } else { '' }
      alias = P $p 'Alias'; codePath = P $p 'CodePath'
      tags = if ($el) { TagList (P $el 'TaggedValues') 'plain' } else { @() }
    })
    if ($el) {
      foreach ($c in (Each (P $el 'Connectors'))) {
        $cid = [int](P $c 'ConnectorID')
        if (-not $seenConnectors.ContainsKey($cid)) { $seenConnectors[$cid] = $true; [void]$view.connectors.Add((ConnectorView $c)) }
      }
    }
    if ($MaxElements -gt 0 -and $seenElements.Count -ge $MaxElements) { return }
    foreach ($d in (Each (P $p 'Diagrams'))) { WalkDiagram $d }
    foreach ($e in (Each (P $p 'Elements'))) { WalkElement $e }
    foreach ($c in (Each (P $p 'Packages'))) { WalkPackage $c }
  }

  foreach ($m in (Each $repo.Models)) { WalkPackage $m }

  if (-not $view.limited) {
  # Items in the tables that the browser walk did not reach (orphans, or rows
  # Enterprise Architect does not show where Open Architect put them).
  $pkgElement = @{}
  foreach ($row in (Sql $repo "SELECT Object_ID FROM t_object WHERE Object_Type = 'Package'")) { $pkgElement[[int]$row.Object_ID] = $true }
  $view.unreached.elements = @($elementGuid.Keys | Where-Object { -not $seenElements.ContainsKey($_) -and -not $pkgElement.ContainsKey($_) } | ForEach-Object { $elementGuid[$_] })
  $view.unreached.diagrams = @($diagramGuid.Keys | Where-Object { -not $seenDiagrams.ContainsKey($_) } | ForEach-Object { $diagramGuid[$_] })
  $view.unreached.connectors = @($connectorGuid.Keys | Where-Object { -not $seenConnectors.ContainsKey($_) } | ForEach-Object { $connectorGuid[$_] })
  foreach ($id in @($connectorGuid.Keys | Where-Object { -not $seenConnectors.ContainsKey($_) })) {
    $c = $repo.GetConnectorByID($id)
    if ($c) { [void]$view.connectors.Add((ConnectorView $c)) }
  }
  }
  $last = $repo.GetLastError()
  if ($last) { [void]$view.errors.Add($last) }

  Write-EaResult -Path $Result -Value $view
  "ea dump: $($view.packages.Count) packages, $($view.elements.Count) elements, $($view.connectors.Count) connectors, $($view.diagrams.Count) diagrams"
} catch {
  # Which step failed; Invoke-EaProject still closes the project.
  Write-Host $_.ScriptStackTrace
  throw
}
}
