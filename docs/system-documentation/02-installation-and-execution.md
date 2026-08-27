# 02 · Instalación y ejecución

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

> ⚠️ **Nota de verificación.** Los comandos de este documento se transcriben de los
> scripts, workflows y documentación reales del repositorio. **No se ejecutaron durante
> este análisis**: el entorno de análisis no dispone del enlazador MSVC que Rust necesita
> en Windows. Marcado como `REQUIERE VALIDACIÓN` donde corresponde. El pipeline de CI
> (`.github/workflows/ci.yml`) ejecuta la secuencia completa en `windows-latest` en cada
> push, y es la fuente de verdad sobre si el proyecto compila.

## 1. Requisitos previos

### 1.1 Para ejecutar el producto ya compilado

| Requisito | Obligatorio | Detalle |
|---|:--:|---|
| Windows 10 o 11, 64-bit | ✅ | Declarado en `packaging/distribution/winget/rootcause.yaml` (`Architecture: x64`) y en el README |
| Privilegios de administrador | ➖ | Solo para finalizar procesos ajenos, bloquear IPs, detener servicios y capturar con WPR |
| PowerShell | ✅ | Incluido en Windows. Se invoca como `powershell` (Windows PowerShell 5.1) |
| Windows Performance Toolkit | ❌ | Solo para el modo de precisión ETW/WPR (`wpr`, `wpa`, `tracerpt`) |
| Docker Desktop / CLI | ❌ | Solo para la sección Docker del tab Temporales |

Si falta cualquier componente opcional, la aplicación **degrada con elegancia**: muestra
el componente como no disponible y sigue funcionando. Ver
`InspectorService::precision_status` y `docker::scan`.

### 1.2 Para compilar desde el código fuente

| Herramienta | Versión | Verificación | Obligatoria |
|---|---|---|:--:|
| Rust | toolchain `stable` (fijado en `rust-toolchain.toml`) | `cargo --version` | ✅ |
| Componentes `rustfmt` y `clippy` | Los declara `rust-toolchain.toml` | `rustup component list --installed` | ✅ para los quality gates |
| Visual Studio Build Tools (carga *Desktop development with C++*) | 2019 o superior | `cl` en el `PATH` | ✅ — aporta el enlazador MSVC |
| Node.js + npm | 20 (el que usa CI) | `node --version` | ❌ — solo para la extensión VS Code |
| Inno Setup (`iscc`) | — | `iscc` en el `PATH` | ❌ — solo para el instalador |

El repositorio incluye un verificador de entorno que comprueba las 12 herramientas de
una vez:

```powershell
.\scripts\verify-environment.ps1
```

Marca `[OK]` / `[FALTA]` por herramienta y devuelve código distinto de cero si falta
alguna obligatoria (`cargo`, `rustup`, `powershell`).

### 1.3 Edición 2024 de Rust

`Cargo.toml` declara `edition = "2024"`. Eso exige un toolchain reciente. El código usa
características que dependen de ella —por ejemplo `unsafe extern "system"` en
`src/main.rs` y cadenas `let`-`&&` encadenadas en `network::is_public_ip`—, así que un
toolchain antiguo **no compilará**.

## 2. Obtener el código

```bash
git clone https://github.com/vladimiracunadev-create/rootcause-windows-inspector.git
```

```bash
cd rootcause-windows-inspector
```

## 3. Instalación de dependencias

No hay paso de instalación manual: `cargo` resuelve y compila las dependencias en el
primer build a partir de `Cargo.toml` y del `Cargo.lock` versionado (317 paquetes
fijados). `rusqlite` usa la feature `bundled`, es decir **compila SQLite desde fuente
dentro del binario**; no hay que instalar SQLite en el sistema, pero el primer build es
notablemente más lento por esa razón.

Para la extensión VS Code, las dependencias son de desarrollo y se instalan aparte:

```bash
npm install --prefix vscode-extension
```

## 4. Variables de entorno

El sistema **no requiere ninguna variable de entorno para funcionar**. Las que participan
son estas:

| Variable | Quién la lee | Obligatoria | Para qué |
|---|---|:--:|---|
| `ROOTCAUSE_AI_API_KEY` | `services/ai.rs` vía `AiConfig::api_key_env_var` | ❌ | Clave del proveedor de IA opcional. El **nombre** de la variable es configurable; este es el valor por defecto |
| `TEMP` | `temp_scan::clean_user_temp` y `temp_scan::candidate_roots` | ✅ de facto | Carpeta temporal del usuario. La aporta Windows |
| `LOCALAPPDATA`, `USERPROFILE`, `PROGRAMDATA` | Crate `dirs` (indirectamente) | ✅ de facto | Resolución de rutas de datos, documentos y descargas |
| `PATH` | Invocación de procesos hijos | ✅ de facto | Localizar `powershell`, `netstat`, `wpr`, `docker`… |

Ejemplo de configuración de la clave de IA (valor ficticio):

```powershell
$env:ROOTCAUSE_AI_API_KEY = "sk-EJEMPLO-NO-ES-UNA-CLAVE-REAL"
```

> 🔒 Nunca escribas la clave dentro de `rootcause-config.json`. El archivo guarda el
> **nombre** de la variable de entorno (`ai.api_key_env_var`), nunca el valor.
> Ver [11 · Seguridad → Manejo de secretos](11-security.md#7-manejo-de-secretos).

## 5. Configuración inicial

La configuración es **opcional**: si el archivo no existe, se usan valores por defecto
seguros y la aplicación arranca igual (`ConfigManager::load_or_default`).

Para materializar el archivo con todos los valores por defecto:

```powershell
rootcause config init
```

Para ver la ruta efectiva y el contenido cargado:

```powershell
rootcause config show
```

Ruta del archivo (`config::config_path`):

```text
%LOCALAPPDATA%\RootCauseInspector\rootcause-config.json
```

Si `LOCALAPPDATA` no se resuelve, cae a la carpeta de datos genérica y, en último
término, al directorio de trabajo actual. Detalle campo por campo en
[10 · Configuración](10-configuration.md).

## 6. Creación de la base de datos

**No hay paso manual de creación ni migraciones que ejecutar.** El esquema se crea de
forma idempotente al construir el motor: `PersistenceStore::new` llama a `ensure_schema`,
que ejecuta un lote de `CREATE TABLE IF NOT EXISTS` / `CREATE INDEX IF NOT EXISTS`.

Ubicación del archivo:

```text
%LOCALAPPDATA%\RootCauseInspector\rootcause-history.db
```

Para restaurar desde cero basta con **borrar ese archivo**: se recrea vacío en el
siguiente arranque. Consecuencia importante: eso también borra las baselines de
autoarranque, servicios y red conocida, por lo que la siguiente ejecución volverá a
sembrarlas en silencio y dejará de reportar cambios anteriores. Ver
[07 · Base de datos](07-database.md#9-respaldo-y-recuperación).

## 7. Compilación

### 7.1 Edición GUI completa (por defecto, ~18 MB)

```powershell
cargo build --release
```

Produce `target\release\rootcause.exe` con interfaz gráfica **y** CLI en el mismo binario.

### 7.2 Edición CLI-only (~4 MB)

```powershell
cargo build --release --no-default-features
```

Al desactivar la feature `gui` se excluyen `eframe`, `egui` y `tray-icon`. `src/main.rs`
lo maneja con `#[cfg(feature = "gui")]`: sin esa feature, invocar el binario sin
argumentos muestra la ayuda en lugar de abrir una ventana.

### 7.3 Compilación de depuración

```powershell
cargo build
```

### 7.4 Perfil de release

`Cargo.toml` optimiza agresivamente el binario final:

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
panic = "abort"
```

`panic = "abort"` tiene una consecuencia práctica: **un panic no se puede recuperar**,
el proceso termina. El código evita panics en las rutas de recolección (todo va por
`Result` y `unwrap_or_default`), pero conviene tenerlo presente al añadir código nuevo.
Ver [15 · Riesgos](15-risks-and-technical-debt.md).

### 7.5 Problema conocido del entorno local

Documentado por el propio repositorio en `docs/PLAN_MAESTRO.md` §VI: en una shell
bash/MSYS2 sobre Windows, `cargo` puede resolver un `link.exe` incorrecto (el de MSYS2
en lugar del de MSVC) y fallar el enlazado. Los dos scripts de conveniencia de la raíz
existen exactamente por eso: fijan el `PATH` al toolchain correcto antes de invocar
`cargo`.

```powershell
powershell.exe -ExecutionPolicy Bypass -File run_fmt.ps1
```

```powershell
powershell.exe -ExecutionPolicy Bypass -File run_check.ps1
```

> ⚠️ Ambos scripts contienen **rutas absolutas de la máquina del autor**
> (`C:\Users\vbav\.rustup\...` y una versión concreta de MSVC). No son portables tal cual:
> otro desarrollador debe editar la primera línea. Registrado como hallazgo en
> [15 · Riesgos y deuda técnica](15-risks-and-technical-debt.md).

## 8. Ejecución en desarrollo

```powershell
cargo run
```

```powershell
cargo run -- status
```

Todo lo que va después de `--` llega a `cli::run` como argumentos.

## 9. Ejecución en producción

### 9.1 Interfaz gráfica

```powershell
.\target\release\rootcause.exe
```

Equivalente explícito:

```powershell
.\target\release\rootcause.exe --gui
```

La lógica de despacho está en `main`: si hay al menos un argumento y el primero **no** es
`--gui`, se despacha a la CLI y el proceso termina con el código que devuelva; en
cualquier otro caso arranca la ventana.

La ventana se dimensiona al área de trabajo real del monitor consultando
`SPI_GETWORKAREA` y `GetDpiForSystem` (`main::work_area_points`), con respaldo de
1200×700 puntos si la consulta falla, y un mínimo de 760×560 para portátiles pequeños.

### 9.2 Consola

```powershell
rootcause --help
```

```powershell
rootcause status
```

```powershell
rootcause status --json
```

Catálogo completo de comandos en [09 · APIs e integraciones](09-apis-and-integrations.md#2-interfaz-de-línea-de-comandos).

### 9.3 Instalación silenciosa (despliegue corporativo)

```powershell
RootCause-Setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
```

### 9.4 Gestores de paquetes

```powershell
scoop install rootcause
```

```powershell
winget install VladimirAcuna.RootCause
```

```powershell
choco install rootcause-windows-inspector
```

`REQUIERE VALIDACIÓN` — los manifests existen en `packaging/distribution/` y
`packaging/chocolatey/`, pero los de Winget y Chocolatey todavía llevan el marcador
`UPDATE_SHA256_ON_RELEASE` en lugar del hash real, y no consta que los paquetes estén
publicados en los repositorios oficiales de cada gestor. El manifest de Scoop sí lleva
un hash concreto para `RootCause-Portable.zip`.

## 10. Ejecución de pruebas

```powershell
cargo test --all-targets --all-features -- --nocapture
```

Es la invocación exacta del workflow de CI. El repositorio tiene **26 tests unitarios**
repartidos en 12 módulos, todos en bloques `#[cfg(test)]` dentro del propio archivo.
Inventario completo en [12 · Pruebas y calidad](12-testing-and-quality.md).

`REQUIERE VALIDACIÓN` — no ejecutados en este análisis.

## 11. Réplica local del pipeline de CI

```powershell
.\scripts\ci-local.ps1
```

Ejecuta, en este orden: verificación de entorno → `cargo check --all-targets` →
`cargo fmt --all -- --check` → `cargo clippy --all-targets --all-features -- -D warnings`
→ `cargo test` → `cargo build --release`. Aborta al primer fallo
(`$ErrorActionPreference = 'Stop'`).

Variante usada por el pipeline de *release* (aplica el formato en vez de solo verificarlo):

```powershell
.\scripts\quality-gates.ps1
```

## 12. Empaquetado

```powershell
.\scripts\release-product.ps1 -VerifyEnvironment
```

```powershell
.\scripts\release-product.ps1 -VerifyEnvironment -Publish
```

También disponible como script POSIX:

```bash
./scripts/release-product.sh -VerifyEnvironment
```

Scripts individuales por artefacto (`scripts/package-*.ps1`) y detalle del pipeline en
[13 · Despliegue y operación](13-deployment-and-operations.md).

## 13. Verificación de integridad de los artefactos

Cada release publica `SHA256SUMS.txt`. Para comprobar una descarga:

```powershell
Get-FileHash .\RootCause-Portable.zip -Algorithm SHA256
```

Compara el resultado con la línea correspondiente de `SHA256SUMS.txt`.

## 14. Errores frecuentes durante la instalación

| Síntoma | Causa probable | Solución |
|---|---|---|
| `error: linker 'link.exe' not found` | Faltan los Visual Studio Build Tools, o bash/MSYS2 resolvió el `link.exe` equivocado | Instalar Build Tools con *Desktop development with C++*; compilar desde PowerShell, no desde bash |
| `error: failed to run custom build command for 'winres'` | `build.rs` no encuentra `assets/rootcause.ico` | Clonar el repositorio completo; el icono está versionado |
| Compilación muy lenta la primera vez | `rusqlite` con feature `bundled` compila SQLite desde C | Esperado. Los builds siguientes reutilizan la caché de `target/` |
| `edition2024 is required` o errores de sintaxis inesperados | Toolchain de Rust demasiado antiguo | `rustup update stable` |
| SmartScreen bloquea `RootCause-Setup.exe` | El binario no está firmado digitalmente | Esperado y documentado. "Más información" → "Ejecutar de todas formas", tras verificar el hash SHA-256 |
| El tab ETW/WPR aparece deshabilitado | No está instalado Windows Performance Toolkit | Instalar WPT, o usar el resto de la aplicación sin él |
| La sección Docker dice "no disponible" | Docker no está instalado o el demonio no corre | Iniciar Docker Desktop, o ignorar la sección |
| Servicios y eventos salen vacíos | Falta de permisos, o política de ejecución de PowerShell | Ejecutar como administrador. La app ya invoca PowerShell con `-ExecutionPolicy Bypass` |
| Acentos mal mostrados en nombres de servicios | Regresión histórica de codificación OEM | Ya resuelto: `windows::powershell` fuerza `UTF8Encoding` en cada invocación |
| `npx: command not found` al empaquetar la extensión | Node.js no instalado | Instalar Node.js 20, o saltar ese artefacto |

Guía extendida de diagnóstico en [14 · Solución de problemas](14-troubleshooting.md).

## 15. Desinstalación y limpieza de datos

| Qué | Dónde | Cómo |
|---|---|---|
| Aplicación instalada | Panel de control → Aplicaciones | Desinstalador de Inno Setup |
| Versión portable | Carpeta de extracción | Borrar la carpeta |
| Historial, config, baselines, estado del agente, reportes | `%LOCALAPPDATA%\RootCauseInspector\` | Borrar la carpeta |
| Trazas y análisis ETL | `Documentos\RootCause\traces\` | Borrar la carpeta |
| Snapshots exportados | Carpeta de descargas o la ruta que eligió el usuario | Borrar los `rootcause-snapshot-*.json` |
| Reglas de firewall creadas | Firewall de Windows | Buscar reglas con nombre `RootCause block <IP>` y eliminarlas manualmente |

> ⚠️ La desinstalación **no** elimina las reglas de firewall creadas por el usuario desde
> la aplicación. Es un efecto secundario persistente. Registrado en
> [15 · Riesgos y deuda técnica](15-risks-and-technical-debt.md).

---

[← 01 · Descripción general](01-system-overview.md) · [Índice](README.md) · [Siguiente: 03 · Arquitectura →](03-architecture.md)
