# Downloads a prebuilt pdfium.dll (bblanchon/pdfium-binaries) into .\pdfium\bin
# and copies it next to the debug/release executables.
# Same pinned version as scripts/fetch-pdfium.sh; change both together.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
$build = "8179"  # release chromium/8179 = Pdfium 160.0.8179.0
$sha256 = @{
    "pdfium-win-x64.tgz"   = "836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6"
    "pdfium-win-arm64.tgz" = "9c659bf0cd9bdefcbf7ec0e4b1675c2961e0fdfd4ce097b411efd9742832fe06"
}
$asset = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "pdfium-win-arm64.tgz" } else { "pdfium-win-x64.tgz" }
New-Item -ItemType Directory -Force pdfium | Out-Null
$tgz = Join-Path "pdfium" $asset
Invoke-WebRequest "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F$build/$asset" -OutFile $tgz
$hash = (Get-FileHash -Algorithm SHA256 $tgz).Hash.ToLower()
if ($hash -ne $sha256[$asset]) { Remove-Item $tgz; throw "checksum mismatch for $asset (chromium/$build)" }
tar -xzf $tgz -C pdfium
Remove-Item $tgz
foreach ($dir in "target\debug", "target\release") {
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item pdfium\bin\pdfium.dll $dir
}
Get-Item pdfium\bin\pdfium.dll
