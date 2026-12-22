# Installs Wipecheck into a temporary folder, opens and closes it, and removes it again.
param([Parameter(Mandatory)][string]$Installer)

$ErrorActionPreference = 'Stop'
$folder = Join-Path ([IO.Path]::GetTempPath()) "wipecheck-$PID"
$program = Join-Path $folder 'wipecheck-app.exe'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Wipecheck'

function Wait-Until([scriptblock]$Condition, [string]$Failure, [int]$Seconds = 30) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Condition)) {
        if ((Get-Date) -gt $deadline) { throw $Failure }
        Start-Sleep -Milliseconds 200
    }
}

if (Test-Path $uninstallKey) { throw 'Wipecheck is installed already, and the check would remove it.' }

$setup = Start-Process $Installer -ArgumentList '/S', "/D=$folder" -PassThru -Wait
if ($setup.ExitCode -ne 0) { throw "The installer failed with code $($setup.ExitCode)" }
if (-not (Test-Path $program)) { throw "The installer did not create $program" }
if (-not (Test-Path $uninstallKey)) { throw 'Windows does not list Wipecheck among the installed programs' }

$app = Start-Process $program -PassThru
try {
    Wait-Until { $app.Refresh(); $app.HasExited -or $app.MainWindowTitle -eq 'Wipecheck' } 'The window did not open'
    Start-Sleep -Seconds 3
    $app.Refresh()
    if ($app.HasExited) { throw "Wipecheck closed by itself with code $($app.ExitCode)" }
    if (-not $app.Responding) { throw 'The window does not answer' }
    $null = $app.CloseMainWindow()
    Wait-Until { $app.HasExited } 'The window did not close' 10
}
finally {
    if (-not $app.HasExited) { $app.Kill() }
}

Start-Process (Join-Path $folder 'uninstall.exe') -ArgumentList '/S' -Wait
Wait-Until { -not (Test-Path $program) -and -not (Test-Path $uninstallKey) } 'The uninstaller left the program behind'
'The installer works: installed, opened, closed and removed.'
