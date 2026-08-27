# Formatea todo el proyecto con rustfmt.
#
# Existe porque en una shell bash/MSYS2 sobre Windows `cargo` puede resolver un
# `link.exe` que no es el de MSVC y fallar el enlazado. Este script fija el
# entorno correcto antes de invocar cargo.
#
# Portable: resuelve cargo por PATH o vía rustup, y usa la carpeta del propio
# script como raíz del proyecto. No depende de rutas de ninguna máquina concreta.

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

$output = & $cargo fmt --all 2>&1
$code = $LASTEXITCODE

if ($output) { $output | ForEach-Object { Write-Host $_ } }

if ($code -eq 0) {
    Write-Host 'Formato aplicado correctamente.' -ForegroundColor Green
} else {
    Write-Host "cargo fmt terminó con código $code" -ForegroundColor Red
}

exit $code
