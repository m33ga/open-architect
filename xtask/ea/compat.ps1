# Helpers shared by the compatibility scripts of the reference harness
# (dump.ps1, reference.ps1, roundtrip.ps1). Dot-source it instead of common.ps1;
# it dot-sources common.ps1 itself.

. (Join-Path $PSScriptRoot 'common.ps1')
# The scripts read optional properties of COM objects and of the reference
# spec, which vary by element kind; P and Has guard those reads, and strict
# mode would turn every absent optional key into an error.
Set-StrictMode -Off

# A property of a COM object, or $null when the object or the property is
# missing. Strings are returned as they are, enum and integer values as
# numbers, booleans as booleans.
function P($o, [string]$name) {
  if ($null -eq $o) { return $null }
  try { return $o.$name } catch { return $null }
}

# The items of an automation collection.
function Each($collection) {
  if ($null -eq $collection) { return }
  if ($collection -is [string]) { return }
  foreach ($item in $collection) { $item }
}

# Rows of a SQL query through the automation interface, as objects with one
# property per column.
function Sql($repo, [string]$query) {
  $text = $repo.SQLQuery($query)
  if (-not $text) { return }
  $xml = [xml]$text
  $data = $xml.EADATA.Dataset_0.Data
  if ($null -eq $data) { return }
  foreach ($row in $data.Row) { $row }
}

function New-List { , (New-Object System.Collections.Generic.List[object]) }

