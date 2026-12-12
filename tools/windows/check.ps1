# Runs every Windows adapter check through probe.exe and writes rc4-check.log next to this file.
$ErrorActionPreference = 'Continue'
Set-Location $PSScriptRoot
$log = Join-Path $PSScriptRoot 'rc4-check.log'
"rc4 check $(Get-Date -Format s)" | Out-File $log -Encoding utf8
"Windows: $((Get-CimInstance Win32_OperatingSystem).Caption) $([Environment]::OSVersion.Version) $env:PROCESSOR_ARCHITECTURE" | Out-File $log -Append -Encoding utf8

$results = @()

function Step($name, [string[]]$probeArgs, [switch]$Ask, $prompt = '') {
    if ($Ask) {
        $answer = Read-Host "$name - $prompt Run it? (y/N)"
        if ($answer -ne 'y') {
            $script:results += "SKIP  $name"
            "`n=== SKIP $name" | Out-File $log -Append -Encoding utf8
            return
        }
    }
    $out = & .\probe.exe @probeArgs 2>&1 | Out-String
    $status = if ($LASTEXITCODE -eq 0) { 'PASS' } else { 'FAIL' }
    $script:results += "$status  $name"
    "`n=== $status $name (probe $($probeArgs -join ' '))`n$out" | Out-File $log -Append -Encoding utf8
    Write-Host "$status  $name"
}

function Run($action, $json) {
    if ($json) { return @('run', $action, $json) } else { return @('run', $action) }
}

Step 'state and capabilities' @('state')
Step 'live updates for 3 s' @('watch', '3')
Step 'volume up' (Run 'volume.step' '{"delta":0.05}')
Step 'volume down' (Run 'volume.step' '{"delta":-0.05}')
Step 'mute' (Run 'volume.mute' '{"muted":true}')
Step 'unmute' (Run 'volume.mute' '{"muted":false}')
Step 'app list' (Run 'app.list')
Step 'explorer icon' @('icon', 'explorer.exe', (Join-Path $PSScriptRoot 'explorer.png'))
Step 'pointer right' (Run 'pointer.move' '{"dx":120,"dy":0}')
Step 'pointer back' (Run 'pointer.move' '{"dx":-120,"dy":0}')
Step 'scroll' (Run 'pointer.scroll' '{"dx":0,"dy":-40}')
Step 'play / pause' (Run 'media.playPause') -Ask 'Start some music or a video first.'
Step 'activate explorer' (Run 'app.activate' '{"appId":"explorer.exe"}') -Ask 'Open a File Explorer window behind this one.'
Step 'next desktop' (Run 'desktop.next') -Ask 'Needs a second desktop (Win+Ctrl+D).'
Step 'previous desktop' (Run 'desktop.prev') -Ask 'Goes back.'
Step 'task view' (Run 'desktop.overview') -Ask 'Opens Task View; press Esc after.'
Step 'screen off' (Run 'power.screenOff') -Ask 'The screen goes dark; move the mouse to wake it.'
Step 'wake' (Run 'power.wake')
Step 'lock' (Run 'power.lock') -Ask 'Locks the PC; sign in again after.'

"`n=== summary`n$($results -join "`n")" | Out-File $log -Append -Encoding utf8
Write-Host "`nDone. Send rc4-check.log back."
