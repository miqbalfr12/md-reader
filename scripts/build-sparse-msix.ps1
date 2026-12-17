param(
    [string]$OutDir = ""
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $Root "shell-ext\target\sparse-dist"
}

$PkgSource = Join-Path $Root "shell-ext\package"
$ManifestSrc = Join-Path $PkgSource "AppxManifest.xml"
$AssetsSrc = Join-Path $PkgSource "Assets"
if (-not (Test-Path $ManifestSrc)) { throw "Missing AppxManifest.xml at $ManifestSrc" }
if (-not (Test-Path $AssetsSrc)) { throw "Missing package Assets at $AssetsSrc" }

$SdkBin = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending |
    Where-Object {
        (Test-Path (Join-Path $_.FullName "makeappx.exe")) -and
        (Test-Path (Join-Path $_.FullName "signtool.exe")) -and
        (Test-Path (Join-Path $_.FullName "makepri.exe"))
    } |
    Select-Object -First 1

if (-not $SdkBin) {
    throw "Windows SDK makeappx.exe / signtool.exe / makepri.exe not found under C:\Program Files (x86)\Windows Kits\10\bin"
}

$MakeAppx = Join-Path $SdkBin.FullName "makeappx.exe"
$SignTool = Join-Path $SdkBin.FullName "signtool.exe"
$MakePri = Join-Path $SdkBin.FullName "makepri.exe"

if (Test-Path $OutDir) { Remove-Item $OutDir -Recurse -Force }
$OutAssets = Join-Path $OutDir "Assets"
New-Item -ItemType Directory -Force -Path $OutAssets | Out-Null
Copy-Item (Join-Path $AssetsSrc "*") $OutAssets -Force

$WorkDir = Join-Path $Root "shell-ext\target\sparse-build-work"
if (Test-Path $WorkDir) { Remove-Item $WorkDir -Recurse -Force }
$FootprintDir = Join-Path $WorkDir "footprint"
New-Item -ItemType Directory -Force -Path $FootprintDir | Out-Null

# Stage Assets in an isolated folder outside $OutDir so makepri only indexes Assets\*
$PriStageDir = Join-Path $WorkDir "pri-stage"
$PriStageAssets = Join-Path $PriStageDir "Assets"
New-Item -ItemType Directory -Force -Path $PriStageAssets | Out-Null
Copy-Item (Join-Path $AssetsSrc "*") $PriStageAssets -Force

$PriConfig = Join-Path $WorkDir "priconfig.xml"
$OutPri = Join-Path $OutDir "resources.pri"
& $MakePri createconfig /cf $PriConfig /dq en-US /o | Out-Host
if ($LASTEXITCODE -ne 0) { throw "makepri createconfig failed with exit code $LASTEXITCODE" }
& $MakePri new /pr $PriStageDir /cf $PriConfig /mn $ManifestSrc /of $OutPri /o | Out-Host
if ($LASTEXITCODE -ne 0) { throw "makepri new failed with exit code $LASTEXITCODE" }

Copy-Item $ManifestSrc (Join-Path $FootprintDir "AppxManifest.xml") -Force
$MsixPath = Join-Path $OutDir "md-reader-shell.msix"
$CerPath = Join-Path $OutDir "md-reader-local.cer"

Write-Host "Packing Sparse MSIX..."
& $MakeAppx pack /o /d $FootprintDir /p $MsixPath /nv | Out-Host
if ($LASTEXITCODE -ne 0) { throw "makeappx.exe failed with exit code $LASTEXITCODE" }

$TempPfx = $null
try {
    if (-not [string]::IsNullOrWhiteSpace($env:MSIX_CERT_PFX_BASE64)) {
        Write-Host "Signing Sparse MSIX with configured MSIX_CERT_PFX_BASE64 secret..."
        $TempPfx = Join-Path $WorkDir "ci-signing.pfx"
        [System.IO.File]::WriteAllBytes($TempPfx, [Convert]::FromBase64String($env:MSIX_CERT_PFX_BASE64.Trim()))
        $pfxPass = $env:MSIX_CERT_PASSWORD
        $flags = [System.Security.Cryptography.X509Certificates.X509KeyStorageFlags]::Exportable
        $loadedCert = if ([string]::IsNullOrEmpty($pfxPass)) {
            [System.Security.Cryptography.X509Certificates.X509Certificate2]::new($TempPfx)
        } else {
            [System.Security.Cryptography.X509Certificates.X509Certificate2]::new($TempPfx, $pfxPass, $flags)
        }
        [System.IO.File]::WriteAllBytes($CerPath, $loadedCert.Export([System.Security.Cryptography.X509Certificates.X509ContentType]::Cert))
        if ([string]::IsNullOrEmpty($pfxPass)) {
            & $SignTool sign /fd SHA256 /f $TempPfx $MsixPath | Out-Host
        } else {
            & $SignTool sign /fd SHA256 /f $TempPfx /p $pfxPass $MsixPath | Out-Host
        }
        if ($LASTEXITCODE -ne 0) { throw "signtool.exe failed with exit code $LASTEXITCODE" }
    } else {
        $Cert = Get-ChildItem "Cert:\CurrentUser\My" |
            Where-Object { $_.Subject -eq "CN=MDReaderLocal" -and $_.HasPrivateKey } |
            Sort-Object NotAfter -Descending |
            Select-Object -First 1

        if (-not $Cert) {
            Write-Host "Creating self-signed certificate CN=MDReaderLocal..."
            $Cert = New-SelfSignedCertificate `
                -Type Custom `
                -Subject "CN=MDReaderLocal" `
                -KeyUsage DigitalSignature `
                -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}") `
                -CertStoreLocation "Cert:\CurrentUser\My"
        }

        Export-Certificate -Cert $Cert -FilePath $CerPath -Force | Out-Null
        Write-Host "Signing Sparse MSIX..."
        & $SignTool sign /fd SHA256 /sha1 $Cert.Thumbprint $MsixPath | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "signtool.exe failed with exit code $LASTEXITCODE" }
    }
} finally {
    if ($TempPfx -and (Test-Path $TempPfx)) { Remove-Item $TempPfx -Force -ErrorAction SilentlyContinue }
    if (Test-Path $WorkDir) { Remove-Item $WorkDir -Recurse -Force -ErrorAction SilentlyContinue }
}

Write-Host "Built pre-packaged Sparse MSIX bundle in $OutDir"
