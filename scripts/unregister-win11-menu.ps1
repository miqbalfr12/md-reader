$ErrorActionPreference = "Stop"

$RemovedAny = $false
foreach ($PkgName in @("MDReader.ShellIntegration", "MDViewer.ShellIntegration")) {
    $Pkgs = @(Get-AppxPackage -Name $PkgName -ErrorAction SilentlyContinue)
    if ($Pkgs.Count -gt 0) {
        $Pkgs | Remove-AppxPackage
        Write-Host "Removed $PkgName sparse package."
        $RemovedAny = $true
    }
}

if (-not $RemovedAny) {
    Write-Host "MDReader.ShellIntegration was not installed."
}
