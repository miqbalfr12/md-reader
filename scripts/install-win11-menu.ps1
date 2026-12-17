param(
    [string]$AppDir = "",
    [switch]$QuietOnCancel
)

$ErrorActionPreference = "Stop"

if ([System.Environment]::OSVersion.Version.Build -lt 22000) {
    Write-Host "Windows 11 (build 22000+) is required for the top-level Explorer context menu; skipping."
    exit 0
}

if ([string]::IsNullOrWhiteSpace($AppDir)) {
    $AppDir = Split-Path -Parent $PSScriptRoot
}
$AppDir = (Resolve-Path -LiteralPath $AppDir).Path

$ExePath = Join-Path $AppDir "md-reader.exe"
$DllPath = Join-Path $AppDir "md_shell_ext.dll"
$PriPath = Join-Path $AppDir "resources.pri"
$LogoPath = Join-Path $AppDir "Assets\StoreLogo.png"

if (-not (Test-Path -LiteralPath $ExePath)) { throw "Missing md-reader.exe at $ExePath" }
if (-not (Test-Path -LiteralPath $DllPath)) { throw "Missing md_shell_ext.dll at $DllPath" }
if (-not (Test-Path -LiteralPath $PriPath)) { throw "Missing resources.pri at $PriPath" }
if (-not (Test-Path -LiteralPath $LogoPath)) { throw "Missing Assets\StoreLogo.png under $AppDir" }

$MsixCandidates = @(
    (Join-Path $AppDir "shell-ext\md-reader-shell.msix"),
    (Join-Path $AppDir "md-reader-shell.msix"),
    (Join-Path $AppDir "shell-ext\target\sparse-dist\md-reader-shell.msix")
)
$CerCandidates = @(
    (Join-Path $AppDir "shell-ext\md-reader-local.cer"),
    (Join-Path $AppDir "md-reader-local.cer"),
    (Join-Path $AppDir "shell-ext\target\sparse-dist\md-reader-local.cer")
)

$MsixPath = $MsixCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
$CerPath = $CerCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $MsixPath) { throw "Missing pre-built md-reader-shell.msix under $AppDir" }
if (-not $CerPath) { throw "Missing certificate md-reader-local.cer under $AppDir" }

$CertObj = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new($CerPath)
$Thumbprint = $CertObj.Thumbprint

Write-Host "Importing certificate into CurrentUser\TrustedPeople..."
Import-Certificate -FilePath $CerPath -CertStoreLocation "Cert:\CurrentUser\TrustedPeople" | Out-Null

$InLocalTrusted = Test-Path -LiteralPath ("Cert:\LocalMachine\TrustedPeople\" + $Thumbprint)
if (-not $InLocalTrusted) {
    $IsAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if ($IsAdmin) {
        Write-Host "Importing certificate into LocalMachine\TrustedPeople..."
        Import-Certificate -FilePath $CerPath -CertStoreLocation "Cert:\LocalMachine\TrustedPeople" | Out-Null
    } else {
        Write-Host "Trusting certificate in LocalMachine\TrustedPeople (please approve UAC prompt)..."
        $escapedCer = $CerPath.Replace("'", "''")
        $elevScript = "Import-Certificate -FilePath '$escapedCer' -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null"
        $encodedElev = [Convert]::ToBase64String([System.Text.Encoding]::Unicode.GetBytes($elevScript))
        try {
            Start-Process powershell -Verb RunAs -Wait -ArgumentList @("-NoProfile", "-ExecutionPolicy", "Bypass", "-EncodedCommand", $encodedElev)
        } catch {
            # User declined or UAC could not be shown
        }
    }
}

if (-not (Test-Path -LiteralPath ("Cert:\LocalMachine\TrustedPeople\" + $Thumbprint))) {
    if ($QuietOnCancel) {
        Write-Warning "Certificate trust was not granted; skipped Windows 11 top-level context menu registration. Classic 'Show more options' menu remains active."
        exit 0
    }
    throw "Certificate trust in LocalMachine\TrustedPeople is required to register MDReader.ShellIntegration."
}

# Remove any previous installation cleanly (including legacy MDViewer identity)
Get-AppxPackage -Name "MDViewer.ShellIntegration" -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue
Get-AppxPackage -Name "MDReader.ShellIntegration" -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue

Write-Host "Registering Windows 11 top-level context menu (ExternalLocation: $AppDir)..."
Add-AppxPackage -Path $MsixPath -ExternalLocation $AppDir

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class Win11ShellRefresh {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@
[Win11ShellRefresh]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Host "Done! 'Open with MD Reader' is now registered for the Windows 11 top-level context menu."
