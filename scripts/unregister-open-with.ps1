$ErrorActionPreference = "Stop"
$BaseClasses = "HKCU:\Software\Classes"
$ProgId = "MDReader.Markdown"

foreach ($Ext in @(".md", ".markdown", ".mdown")) {
    $ExtKey = Join-Path $BaseClasses $Ext
    if (Test-Path $ExtKey) {
        $curDefault = (Get-ItemProperty -Path $ExtKey -Name "(Default)" -ErrorAction SilentlyContinue)."(Default)"
        if ($curDefault -eq $ProgId) {
            Remove-ItemProperty -Path $ExtKey -Name "(Default)" -ErrorAction SilentlyContinue
        }
    }
    $OpenWithKey = Join-Path $BaseClasses "$Ext\OpenWithProgids"
    if (Test-Path $OpenWithKey) {
        Remove-ItemProperty -Path $OpenWithKey -Name $ProgId -ErrorAction SilentlyContinue
    }
}

Remove-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "MD Reader" -ErrorAction SilentlyContinue
Remove-Item -Path "HKCU:\Software\MDReader" -Recurse -Force -ErrorAction SilentlyContinue

Remove-Item -Path (Join-Path $BaseClasses $ProgId) -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path (Join-Path $BaseClasses "Applications\md-reader.exe") -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path (Join-Path $BaseClasses "Directory\shell\MDReader") -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path (Join-Path $BaseClasses "Directory\Background\shell\MDReader") -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path (Join-Path $BaseClasses "Directory\shell\MDViewer") -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path (Join-Path $BaseClasses "Directory\Background\shell\MDViewer") -Recurse -Force -ErrorAction SilentlyContinue

Write-Host "Unregistered MD Reader HKCU Open With entries."
