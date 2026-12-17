$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$VendorDir = Join-Path $Root "assets\vendor"
$KatexDir = Join-Path $VendorDir "katex"
$KatexFontsDir = Join-Path $KatexDir "fonts"
$MermaidDir = Join-Path $VendorDir "mermaid"

New-Item -ItemType Directory -Force -Path $KatexFontsDir | Out-Null
New-Item -ItemType Directory -Force -Path $MermaidDir | Out-Null

$KatexVersion = "0.16.21"
$MermaidVersion = "11.6.0"

# Probe latest pinned versions if desired, fallback cleanly to known stable CDN artifacts
$KatexBaseUrl = "https://cdn.jsdelivr.net/npm/katex@$KatexVersion/dist"
$MermaidUrl = "https://cdn.jsdelivr.net/npm/mermaid@$MermaidVersion/dist/mermaid.min.js"

Write-Host "Downloading KaTeX $KatexVersion CSS and JS..."
$CssPath = Join-Path $KatexDir "katex.min.css"
$JsPath = Join-Path $KatexDir "katex.min.js"
Invoke-WebRequest -Uri "$KatexBaseUrl/katex.min.css" -OutFile $CssPath -UseBasicParsing
Invoke-WebRequest -Uri "$KatexBaseUrl/katex.min.js" -OutFile $JsPath -UseBasicParsing

$CssContent = Get-Content -Raw -Path $CssPath
$FontMatches = [regex]::Matches($CssContent, 'url\(fonts/([^)]+\.woff2)\)')
$UniqueFonts = $FontMatches | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique

Write-Host "Downloading $($UniqueFonts.Count) KaTeX .woff2 fonts..."
foreach ($Font in $UniqueFonts) {
    $OutFont = Join-Path $KatexFontsDir $Font
    if (-not (Test-Path $OutFont)) {
        Invoke-WebRequest -Uri "$KatexBaseUrl/fonts/$Font" -OutFile $OutFont -UseBasicParsing
    }
}

Write-Host "Downloading Mermaid $MermaidVersion minified JS..."
$MermaidPath = Join-Path $MermaidDir "mermaid.min.js"
Invoke-WebRequest -Uri $MermaidUrl -OutFile $MermaidPath -UseBasicParsing

Write-Host "Vendor assets ready under $VendorDir"
