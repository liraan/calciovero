# Captures one window to a PNG, for the design loop of the chain
# (context/prompts/OPENCODE-DESIGN.md): the model looks at the screen it built.
#
#   pwsh -File context/scripts/capture-window.ps1 -Title "Calcio Vero" -Out target/screens/001/step-1.png
#   pwsh -File context/scripts/capture-window.ps1 -Exe path\to\app.exe -Arguments "..." -Title "Calcio Vero" -Out ... -WaitSeconds 8
#
# With -Exe it starts the program, waits for its window, captures it and closes it.
param(
    [Parameter(Mandatory)] [string] $Title,
    [Parameter(Mandatory)] [string] $Out,
    [string] $Exe,
    [string] $Arguments = '',
    [int] $WaitSeconds = 8
)
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Win {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
}
'@
$proc = $null
if ($Exe) {
    if ($Arguments) { $proc = Start-Process -FilePath $Exe -ArgumentList $Arguments -PassThru }
    else { $proc = Start-Process -FilePath $Exe -PassThru }
}
$deadline = (Get-Date).AddSeconds([Math]::Max($WaitSeconds, 1) + 30)
$win = $null
Start-Sleep -Seconds $WaitSeconds
while (-not $win -and (Get-Date) -lt $deadline) {
    $win = Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -like "*$Title*" } | Select-Object -First 1
    if (-not $win) { Start-Sleep -Milliseconds 500 }
}
if (-not $win) {
    if ($proc) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
    Write-Error "no window titled like '$Title'"
    exit 1
}
$h = $win.MainWindowHandle
[Win]::ShowWindow($h, 9) | Out-Null   # restore if minimised
[Win]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 700
$r = New-Object Win+RECT
[Win]::GetWindowRect($h, [ref]$r) | Out-Null
$w = $r.R - $r.L; $hgt = $r.B - $r.T
$bmp = New-Object System.Drawing.Bitmap $w, $hgt
$g = [System.Drawing.Graphics]::FromImage($bmp)
$dc = $g.GetHdc()
$ok = [Win]::PrintWindow($h, $dc, 2)   # PW_RENDERFULLCONTENT: works for GPU-drawn windows too
$g.ReleaseHdc($dc)
if (-not $ok) { $g.CopyFromScreen($r.L, $r.T, 0, 0, $bmp.Size) }
$dir = Split-Path -Parent $Out
if ($dir) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
if ($proc) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
Write-Output "captured $w x $hgt -> $Out"
