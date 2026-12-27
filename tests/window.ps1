param([string[]]$Commands=@(),[string]$Size="1170x840",[string]$Name="screen",[switch]$CheckTitleBar,[switch]$Release)
$ErrorActionPreference="Stop"
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class GambitCapture {
  [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr hwnd,int msg,IntPtr wp,IntPtr lp);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd,IntPtr dc,int flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd,out Rect r);
  [StructLayout(LayoutKind.Sequential)] public struct Rect {public int left,top,right,bottom;}
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@
[void][GambitCapture]::SetProcessDPIAware()
$root=(Resolve-Path "$PSScriptRoot/..").Path
$dir=New-Item -ItemType Directory -Force "$root/target/smoke/$Name"
$info=[Diagnostics.ProcessStartInfo]::new()
$info.FileName=if($Release){"$root/dist/Gambit/Gambit.exe"}else{"$root/target/debug/gambit.exe"}
$info.UseShellExecute=$false
$info.RedirectStandardInput=$true
$info.RedirectStandardError=$true
$info.RedirectStandardOutput=$true
$info.EnvironmentVariables["LOCALAPPDATA"]=$dir.FullName
$info.EnvironmentVariables["GPUI_KIT_DRIVER"]="stdin"
$info.EnvironmentVariables["GPUI_KIT_DRIVER_SIZE"]=$Size
$info.StandardInputEncoding=[Text.UTF8Encoding]::new($false)
$proc=[Diagnostics.Process]::Start($info)
$out=$proc.StandardOutput.ReadToEndAsync()
$err=$proc.StandardError.ReadToEndAsync()
try {
    Start-Sleep -Milliseconds 1350
    foreach($cmd in $Commands){
      if($proc.HasExited){break}
      $proc.StandardInput.WriteLine($cmd)
      if($cmd -match "^wait (\d+)$"){ Start-Sleep -Milliseconds ([int]$Matches[1]) } else { Start-Sleep -Milliseconds 160 }
    }
    Start-Sleep -Milliseconds 650
    $proc.Refresh()
    $h=$proc.MainWindowHandle
    if ($Release) { Get-CimInstance Win32_Process -Filter "ParentProcessId = $($proc.Id)" | Select-Object Name,ExecutablePath; if(!$h){throw "No window"} }
    if($h -ne 0){
        $r=[GambitCapture+Rect]::new()
        [void][GambitCapture]::GetWindowRect($h,[ref]$r)
        $bmp=[Drawing.Bitmap]::new($r.right-$r.left,$r.bottom-$r.top)
        $graphics=[Drawing.Graphics]::FromImage($bmp)
        $dc=$graphics.GetHdc()
        [void][GambitCapture]::PrintWindow($h,$dc,2)
        $graphics.ReleaseHdc($dc)
        $bmp.Save("$root/target/$Name.png")
        $graphics.Dispose()
        $bmp.Dispose()
        if($CheckTitleBar){
            foreach($x in @(225,675,1027,1085,1119,1153)){
                $point=(31 -shl 16) -bor $x
                [void][GambitCapture]::SendMessage($h,512,0,$point)
                Start-Sleep -Milliseconds 80
                $screen=(($r.top+31) -shl 16) -bor ($r.left+$x+8)
                $hit=[GambitCapture]::SendMessage($h,132,0,$screen)
                Write-Output "Title bar $x = $hit"
            }
        }
    }
} finally {
    if(!$proc.HasExited){$proc.StandardInput.Close();if(!$proc.WaitForExit(2200)){[void]$proc.CloseMainWindow();[void]$proc.WaitForExit(3000)}}
    if($proc.HasExited){$out.Result; $err.Result}
}
