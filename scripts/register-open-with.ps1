param(
    [string]$ExePath = "",
    [string]$IconPath = ""
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($ExePath)) {
    $Candidates = @(
        (Join-Path $Root "target\release\md-reader.exe"),
        (Join-Path $Root "md-reader.exe"),
        (Join-Path $PSScriptRoot "md-reader.exe")
    )
    $ExePath = $Candidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}

if ([string]::IsNullOrWhiteSpace($ExePath) -or -not (Test-Path -LiteralPath $ExePath)) {
    throw "Could not find md-reader.exe. Build it first with `cargo build --release` or pass -ExePath."
}

$ResolvedExe = (Resolve-Path -LiteralPath $ExePath).Path
$IconValue = if (-not [string]::IsNullOrWhiteSpace($IconPath) -and (Test-Path -LiteralPath $IconPath)) {
    "`"$((Resolve-Path -LiteralPath $IconPath).Path)`""
} else {
    "`"$ResolvedExe`",0"
}

$ProgId = "MDReader.Markdown"
$BaseClasses = "HKCU:\Software\Classes"

# ProgId definition
$ProgKey = Join-Path $BaseClasses $ProgId
New-Item -Path $ProgKey -Force | Out-Null
Set-ItemProperty -Path $ProgKey -Name "(Default)" -Value "Markdown Document"
New-Item -Path (Join-Path $ProgKey "DefaultIcon") -Force | Out-Null
Set-ItemProperty -Path (Join-Path $ProgKey "DefaultIcon") -Name "(Default)" -Value $IconValue
New-Item -Path (Join-Path $ProgKey "shell\open") -Force | Out-Null
Set-ItemProperty -Path (Join-Path $ProgKey "shell\open") -Name "Icon" -Value $IconValue
New-Item -Path (Join-Path $ProgKey "shell\open\command") -Force | Out-Null
Set-ItemProperty -Path (Join-Path $ProgKey "shell\open\command") -Name "(Default)" -Value "`"$ResolvedExe`" `"%1`""

# Application registration for Windows "Open with" dialog
$AppKey = Join-Path $BaseClasses "Applications\md-reader.exe"
New-Item -Path $AppKey -Force | Out-Null
Set-ItemProperty -Path $AppKey -Name "FriendlyAppName" -Value "MD Reader"
New-Item -Path (Join-Path $AppKey "DefaultIcon") -Force | Out-Null
Set-ItemProperty -Path (Join-Path $AppKey "DefaultIcon") -Name "(Default)" -Value $IconValue
New-Item -Path (Join-Path $AppKey "SupportedTypes") -Force | Out-Null
Set-ItemProperty -Path (Join-Path $AppKey "SupportedTypes") -Name ".md" -Value ""
Set-ItemProperty -Path (Join-Path $AppKey "SupportedTypes") -Name ".markdown" -Value ""
Set-ItemProperty -Path (Join-Path $AppKey "SupportedTypes") -Name ".mdown" -Value ""
New-Item -Path (Join-Path $AppKey "shell\open") -Force | Out-Null
Set-ItemProperty -Path (Join-Path $AppKey "shell\open") -Name "Icon" -Value $IconValue
New-Item -Path (Join-Path $AppKey "shell\open\command") -Force | Out-Null
Set-ItemProperty -Path (Join-Path $AppKey "shell\open\command") -Name "(Default)" -Value "`"$ResolvedExe`" `"%1`""

# Register ProgId under .md / .markdown / .mdown (both OpenWithProgids and default fallback icon/open)
foreach ($Ext in @(".md", ".markdown", ".mdown")) {
    $ExtKey = Join-Path $BaseClasses $Ext
    New-Item -Path $ExtKey -Force | Out-Null
    Set-ItemProperty -Path $ExtKey -Name "(Default)" -Value $ProgId
    Set-ItemProperty -Path $ExtKey -Name "Content Type" -Value "text/markdown"
    Set-ItemProperty -Path $ExtKey -Name "PerceivedType" -Value "text"

    $OpenWithKey = Join-Path $ExtKey "OpenWithProgids"
    New-Item -Path $OpenWithKey -Force | Out-Null
    New-ItemProperty -Path $OpenWithKey -Name $ProgId -Value ([byte[]]@()) -PropertyType Binary -Force | Out-Null
}

# Register capabilities for Windows Default Apps
$CapKey = "HKCU:\Software\MDReader\Capabilities"
$CapAssocKey = Join-Path $CapKey "FileAssociations"
New-Item -Path $CapAssocKey -Force | Out-Null
Set-ItemProperty -Path $CapKey -Name "ApplicationName" -Value "MD Reader"
Set-ItemProperty -Path $CapKey -Name "ApplicationDescription" -Value "Lightweight Markdown Reader & PDF Exporter"
Set-ItemProperty -Path $CapAssocKey -Name ".md" -Value $ProgId
Set-ItemProperty -Path $CapAssocKey -Name ".markdown" -Value $ProgId
Set-ItemProperty -Path $CapAssocKey -Name ".mdown" -Value $ProgId
New-Item -Path "HKCU:\Software\RegisteredApplications" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "MD Reader" -Value "Software\MDReader\Capabilities"

# Clean up legacy MDViewer keys if present
foreach ($LegacyKey in @("Directory\shell\MDViewer", "Directory\Background\shell\MDViewer")) {
    Remove-Item -Path (Join-Path $BaseClasses $LegacyKey) -Recurse -Force -ErrorAction SilentlyContinue
}

# Context menu when right-clicking a folder or empty folder background (under "Show more options" on Windows 11)
foreach ($ShellBase in @("Directory\shell\MDReader", "Directory\Background\shell\MDReader")) {
    $ArgToken = if ($ShellBase -like "*Background*") { '"%V"' } else { '"%1"' }
    $MenuKey = Join-Path $BaseClasses $ShellBase
    New-Item -Path $MenuKey -Force | Out-Null
    Set-ItemProperty -Path $MenuKey -Name "(Default)" -Value "Open with MD Reader"
    Set-ItemProperty -Path $MenuKey -Name "Icon" -Value $IconValue
    New-Item -Path (Join-Path $MenuKey "command") -Force | Out-Null
    Set-ItemProperty -Path (Join-Path $MenuKey "command") -Name "(Default)" -Value "`"$ResolvedExe`" $ArgToken"
}

# Notify Windows Explorer to refresh file/icon associations immediately
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellRefresh {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@
[ShellRefresh]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Process -FilePath "ie4uinit.exe" -ArgumentList "-show" -NoNewWindow -ErrorAction SilentlyContinue

Write-Host "Registered MD Reader in HKCU Open With -> $ResolvedExe (Icon: $IconValue)"
