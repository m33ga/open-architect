# Exports an image that shows only Enterprise Architect's trial watermark
# (and the diagram frame): a scratch diagram holding two empty text
# elements far apart, added to the given project, which must be a copy.
#
#   watermark.ps1 -Project <copy> -File <png> -Result <file>
#
# The result is { file, width, height }.
param(
  [int]$ImageScale = 137,
  [int]$ImageFrame = 1,
  [Parameter(Mandatory)][string]$Project,
  [Parameter(Mandatory)][string]$File,
  [Parameter(Mandatory)][string]$Result
)
. (Join-Path $PSScriptRoot 'common.ps1')

New-Item -ItemType Directory -Force (Split-Path $File) | Out-Null
$options = @{ IMG_SCALE_FACTOR3 = $ImageScale; SAVE_IMAGE_FRAME = $ImageFrame }
Invoke-EaProject -Path $Project -Options $options -Body {
  param($repository)
  $model = $repository.Models.GetAt(0)
  $package = $model.Packages.AddNew('Watermark', '')
  [void]$package.Update()
  $diagram = $package.Diagrams.AddNew('Watermark', 'Logical')
  [void]$diagram.Update()
  foreach ($position in 'l=0;r=10;t=0;b=10;', 'l=2000;r=2010;t=1200;b=1210;') {
    $text = $package.Elements.AddNew('', 'Text')
    [void]$text.Update()
    $object = $diagram.DiagramObjects.AddNew($position, '')
    $object.ElementID = $text.ElementID
    [void]$object.Update()
  }
  [void]$diagram.Update()
  if (Test-Path $File) { Remove-Item $File }
  if (-not $repository.GetProjectInterface().PutDiagramImageToFile($diagram.DiagramGUID, $File, 1)) {
    throw "Enterprise Architect could not export the watermark diagram"
  }
  Write-EaResult -Path $Result -Value ([ordered]@{ file = $File })
}
