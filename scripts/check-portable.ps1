# Opens and closes the program from an empty folder, the way it starts from a drive with copies.
param([Parameter(Mandatory)][string]$Program)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'open-and-close.ps1')

$folder = Join-Path ([IO.Path]::GetTempPath()) "wipecheck-portable-$PID"
$null = New-Item $folder -ItemType Directory
try {
    $copy = Join-Path $folder 'Wipecheck.exe'
    Copy-Item $Program $copy
    Open-AndClose $copy
    $others = Get-ChildItem $folder | Where-Object Name -ne 'Wipecheck.exe'
    if ($others) { throw "The program left files next to itself: $($others.Name -join ', ')" }
}
finally {
    Remove-Item $folder -Recurse -Force
}
'The program works without an installation.'
