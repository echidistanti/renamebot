# Temporaneo: la finestra di RenameBot su Windows, fotografata negli stati principali.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class W {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int t, bool r);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  public struct R { public int L, T, Rt, B; }
}
'@
$out = "$PWD\shots"; New-Item -ItemType Directory -Force $out | Out-Null
$conf = "$env:APPDATA\RenameBot"; New-Item -ItemType Directory -Force $conf | Out-Null
$films = "C:\films"; New-Item -ItemType Directory -Force $films | Out-Null
$names = "Blade.Runner.1982.Final.Cut.mkv", "Solaris (1972).mkv", "Solaris.1972.mkv", "Twin.Peaks.S02E07.mkv"
$names | ForEach-Object { Set-Content "$films\$_" "" }
$script:p = $null
function Shot($name) {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    [System.Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $i.Save("$out\$name.png")
}
function Open($json, [string[]]$files) {
    if ($script:p) { Stop-Process -Id $script:p.Id; Start-Sleep 1 }
    Set-Content "$conf\config.json" $json
    $a = @{ FilePath = "$PWD\target\debug\renamebot.exe"; PassThru = $true; RedirectStandardError = "$out\log.txt" }
    if ($files) { $a.ArgumentList = $files | ForEach-Object { "`"$_`"" } }
    $script:p = Start-Process @a
    Start-Sleep 12
    $script:p.Refresh()
    if ($script:p.HasExited) { Get-Content "$out\log.txt"; throw "RenameBot si è chiuso" }
    $script:h = $script:p.MainWindowHandle
    [W]::SetForegroundWindow($script:h) | Out-Null
    $r = New-Object W+R; [W]::GetWindowRect($script:h, [ref]$r) | Out-Null
    "$($r.Rt - $r.L)x$($r.B - $r.T) at $($r.L),$($r.T)" | Tee-Object -Append "$out\sizes.txt"
    [W]::MoveWindow($script:h, 0, 0, [Math]::Min($r.Rt - $r.L, 1024), [Math]::Min($r.B - $r.T, 740), $true) | Out-Null
    Start-Sleep 1
}
function Click($x, $y, $button = "left") {
    [W]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 300
    $d, $u = if ($button -eq "right") { 8, 16 } else { 2, 4 }
    [W]::mouse_event($d, 0, 0, 0, [UIntPtr]::Zero); [W]::mouse_event($u, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep 1
}
Open '{"online":false}'
Shot "empty-it"
Open '{"ui_lang":"en","online":false}' ($names | ForEach-Object { "$films\$_" })
Shot "films"
Click 500 15 "right"
Shot "title-menu"
[System.Windows.Forms.SendKeys]::SendWait("{ESC}"); Start-Sleep 1
[System.Windows.Forms.SendKeys]::SendWait("^,"); Start-Sleep 1
Shot "options"
if ($script:p.HasExited) { throw "RenameBot si è chiuso" }
Stop-Process -Id $script:p.Id
