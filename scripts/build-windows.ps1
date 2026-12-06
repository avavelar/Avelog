# Gera Avelog-<versao>-portatil.exe (e o .zip) em release\.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
# AVELOG_NATIVE_CPU=1 compila so para este processador (-C target-cpu=native),
# com os SIMD da maquina; o .exe deixa de abrir em processadores mais antigos.
if ($env:AVELOG_NATIVE_CPU) {
  $env:RUSTFLAGS = "$($env:RUSTFLAGS) -C target-cpu=native"
}
cargo build --release
New-Item -ItemType Directory -Force -Path "release" | Out-Null
$exe = "release\Avelog-$version-portatil.exe"
Copy-Item "$target\release\avelog.exe" $exe -Force
Compress-Archive -Path $exe -DestinationPath "release\Avelog-$version-portatil.zip" -Force
$size = "{0:N1} MB" -f ((Get-Item $exe).Length / 1MB)
$zipSize = "{0:N1} MB" -f ((Get-Item "release\Avelog-$version-portatil.zip").Length / 1MB)
Write-Host "Pronto: $exe ($size) e release\Avelog-$version-portatil.zip ($zipSize)"
