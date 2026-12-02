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

# Claude Code reachable from the Claude app on the phone (Remote Control), with
# no window: the maintainer opens a conversation from the app, in this repo.
$rc = Get-CimInstance Win32_Process -Filter "Name = 'claude.exe'" |
    Where-Object { $_.CommandLine -match 'remote-control' }
if (-not $rc) {
    $claude = (Get-Command claude -ErrorAction SilentlyContinue).Source
    if (-not $claude) { $claude = Join-Path $HOME '.local\bin\claude.exe' }
    $repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
    Start-Process -FilePath $claude -ArgumentList 'remote-control', '--name', '"Calcio Vero"' `
        -WorkingDirectory $repo -WindowStyle Hidden
}
