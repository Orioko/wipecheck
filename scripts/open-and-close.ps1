# Functions for the checks of a release.

function Wait-Until([scriptblock]$Condition, [string]$Failure, [int]$Seconds = 30) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Condition)) {
        if ((Get-Date) -gt $deadline) { throw $Failure }
        Start-Sleep -Milliseconds 200
    }
}

function Open-AndClose([string]$Program) {
    $app = Start-Process $Program -PassThru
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
}
