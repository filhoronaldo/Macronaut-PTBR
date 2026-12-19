$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location (Join-Path $Root "crates")
cargo build --release -p macronaut
$Exe = Join-Path $Root "crates\target\release\Macronaut.exe"
if (!(Test-Path $Exe)) { throw "O executável não foi encontrado: $Exe" }
$Dist = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $Dist | Out-Null
Copy-Item $Exe (Join-Path $Dist "Macronaut-PTBR.exe") -Force
Write-Host "Compilação concluída: $Dist\Macronaut-PTBR.exe"
