# Construit dist\Baskul (baskul.exe : Baskul et sa fenêtre de réglages, avec
# Tauri) et dist\Baskul-Windows.zip. Nécessite Rust et Node.js.
#   powershell -ExecutionPolicy Bypass -File scripts\build-windows.ps1
#   … -File scripts\build-windows.ps1 -Installer   # avec dist\Baskul-Windows-Setup.exe
# Signe les deux si CODESIGN_IDENTITY contient l'empreinte SHA-1 d'un certificat du magasin de Windows.
param([switch]$Installer)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

function Run($exe) {
  & $exe @args
  if ($LASTEXITCODE -ne 0) { throw "échec : $exe $args" }
}

function Sign($file) {
  if (-not $env:CODESIGN_IDENTITY) { return }
  $signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
    Sort-Object FullName -Descending | Select-Object -First 1
  Run $signtool.FullName sign /sha1 $env:CODESIGN_IDENTITY /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 $file
}

# Front construit par beforeBuildCommand, puis intégré à l'exécutable.
Push-Location app
Run corepack yarn install --immutable
Run corepack yarn tauri build --no-bundle
Pop-Location
Sign target\release\baskul.exe

$out = "dist\Baskul"
if (Test-Path dist) { Remove-Item -Recurse -Force dist }
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item target\release\baskul.exe $out
Compress-Archive -Path $out -DestinationPath dist\Baskul-Windows.zip -Force

if ($Installer) {
  Push-Location app
  # Sans --no-binary-patching, Tauri inscrit le type d'installateur dans l'exécutable : ce ne serait
  # plus celui du zip, et sa signature serait cassée.
  Run corepack yarn tauri bundle --bundles nsis --no-binary-patching
  Pop-Location
  Move-Item target\release\bundle\nsis\*-setup.exe dist\Baskul-Windows-Setup.exe
  Sign dist\Baskul-Windows-Setup.exe
}

Write-Host ""
Write-Host "OK : $out (baskul.exe) et dist\Baskul-Windows.zip"
