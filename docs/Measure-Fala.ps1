param(
    [Parameter(Mandatory=$true)][string]$Exe,
    [ValidateRange(1,10)][int]$Runs=3
)
$ErrorActionPreference='Stop'
$exePath=(Resolve-Path -LiteralPath $Exe).Path
if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) { throw 'EXE not found' }
if (Get-Process -Name Fala,fala-desktop -ErrorAction SilentlyContinue) { throw 'Close existing Fala instances before measuring.' }
$measurements=@()
for ($i=1; $i -le $Runs; $i++) {
    $timer=[System.Diagnostics.Stopwatch]::StartNew()
    $proc=Start-Process -FilePath $exePath -WorkingDirectory (Split-Path -Parent $exePath) -PassThru
    try {
        $ready=$false
        do {
            Start-Sleep -Milliseconds 50
            $proc.Refresh()
            if ($proc.HasExited) { throw 'Fala exited before creating a window.' }
            $ready=$proc.MainWindowHandle -ne [IntPtr]::Zero
        } until ($ready -or $timer.Elapsed.TotalSeconds -ge 20)
        if (-not $ready) { throw 'No main window within 20 seconds.' }
        $startup=$timer.Elapsed.TotalMilliseconds
        Start-Sleep -Seconds 3
        $proc.Refresh()
        if ($proc.HasExited) { throw 'Fala exited during idle measurement.' }
        $measurements += [pscustomobject]@{
            run=$i
            window_ready_ms=[math]::Round($startup)
            idle_working_set_mib=[math]::Round($proc.WorkingSet64/1MB,2)
            idle_private_mib=[math]::Round($proc.PrivateMemorySize64/1MB,2)
            exe_mib=[math]::Round((Get-Item -LiteralPath $exePath).Length/1MB,2)
        }
    } finally {
        if (-not $proc.HasExited) {
            [void]$proc.CloseMainWindow()
            if (-not $proc.WaitForExit(5000)) { Stop-Process -Id $proc.Id -Force }
        }
        $proc.Dispose()
    }
}
$measurements | Format-Table -AutoSize
$measurements | ConvertTo-Json | Set-Content -Encoding utf8 fala-benchmark.json
