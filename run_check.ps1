# Verificación rápida del proyecto: formato, análisis estático y tests.
#
# Existe porque en una shell bash/MSYS2 sobre Windows `cargo` puede resolver un
# `link.exe` que no es el de MSVC y fallar el enlazado. Este script fija el
# entorno correcto antes de invocar cargo.
#
# Portable: resuelve cargo por PATH o vía rustup, y usa la carpeta del propio
# script como raíz del proyecto. No depende de rutas de ninguna máquina concreta.
#
# NOTA: `cargo check` necesita el enlazador MSVC para los *build scripts* de las
# dependencias. En un equipo sin Visual Studio Build Tools fallará con
# `error: linker 'link.exe' not found`; eso NO indica un problema del código.
# La verificación real corre en GitHub Actions sobre `windows-latest`.

$ErrorActionPreference = 'Stop'

function Resolve-Cargo {
    $cmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $rustup = Get-Command rustup -ErrorAction SilentlyContinue
    if ($rustup) {
        $path = & rustup which cargo 2>$null
        if ($LASTEXITCODE -eq 0 -and $path) { return $path.Trim() }
    }
    $fallback = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (Test-Path $fallback) { return $fallback }
    throw 'No se encontró cargo. Instala Rust desde https://rustup.rs'
}

$cargo = Resolve-Cargo
Set-Location $PSScriptRoot

$failed = $false

Write-Host '==> Formato' -ForegroundColor Cyan
& $cargo fmt --all --check
if ($LASTEXITCODE -ne 0) { $failed = $true }

Write-Host '==> Analisis estatico' -ForegroundColor Cyan
& $cargo clippy --all-targets --all-features -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed = $true }

Write-Host '==> Tests' -ForegroundColor Cyan
& $cargo test --all-targets --all-features
if ($LASTEXITCODE -ne 0) { $failed = $true }

if ($failed) {
    Write-Host 'Verificacion FALLIDA' -ForegroundColor Red
    exit 1
}

Write-Host 'Verificacion OK' -ForegroundColor Green
exit 0
