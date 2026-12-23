# Installs Wipecheck into a temporary folder, opens and closes it, and removes it again.
param([Parameter(Mandatory)][string]$Installer)

$ErrorActionPreference = 'Stop'
$folder = Join-Path ([IO.Path]::GetTempPath()) "wipecheck-$PID"
$program = Join-Path $folder 'wipecheck-app.exe'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Wipecheck'

. (Join-Path $PSScriptRoot 'open-and-close.ps1')

if (Test-Path $uninstallKey) { throw 'Wipecheck is installed already, and the check would remove it.' }

$setup = Start-Process $Installer -ArgumentList '/S', "/D=$folder" -PassThru -Wait
if ($setup.ExitCode -ne 0) { throw "The installer failed with code $($setup.ExitCode)" }
if (-not (Test-Path $program)) { throw "The installer did not create $program" }
if (-not (Test-Path $uninstallKey)) { throw 'Windows does not list Wipecheck among the installed programs' }

Open-AndClose $program

Start-Process (Join-Path $folder 'uninstall.exe') -ArgumentList '/S' -Wait
Wait-Until { -not (Test-Path $program) -and -not (Test-Path $uninstallKey) } 'The uninstaller left the program behind'
'The installer works: installed, opened, closed and removed.'
