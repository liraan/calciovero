# Starts the chain with no further step: the watchdog, which starts the opencode
# server and wakes the executors and the coordinator (context/prompts/OPENCODE-CHAIN.md).
# A watchdog already running is left alone, so starting twice is harmless.
$script = Join-Path $PSScriptRoot 'chain-watchdog.py'
$running = Get-CimInstance Win32_Process -Filter "Name like 'python%'" |
    Where-Object { $_.CommandLine -match 'chain-watchdog' }
if (-not $running) {
    $py = (Get-Command pythonw -ErrorAction SilentlyContinue).Source
    if (-not $py) { $py = (Get-Command python).Source -replace 'python.exe$', 'pythonw.exe' }
    Start-Process -FilePath $py -ArgumentList "`"$script`"" -WindowStyle Hidden
}

# The local FreeLLMAPI pool (free providers behind one endpoint), the chain's
# last-resort model `freellmapi/auto:smart`; kept outside the repo, localhost only.
$fl = 'C:\Users\liraan\tools\freellmapi'
$flUp = Get-NetTCPConnection -LocalPort 3001 -State Listen -ErrorAction SilentlyContinue
if ((Test-Path "$fl\server\dist\index.js") -and -not $flUp) {
    New-Item -ItemType Directory -Force "$fl\logs" | Out-Null
    Start-Process -FilePath (Get-Command node).Source -ArgumentList 'server/dist/index.js' `
        -WorkingDirectory $fl -WindowStyle Hidden `
        -RedirectStandardOutput "$fl\logs\server.out.log" -RedirectStandardError "$fl\logs\server.err.log"
}

# Remote Control (Claude Code from the Claude app) is started and stopped by the
# watchdog itself, only while Claude Code has credit left.
