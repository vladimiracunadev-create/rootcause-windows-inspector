# 13 · Despliegue y operación

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Entornos existentes

**El sistema no tiene entornos en el sentido habitual.** No hay desarrollo, staging ni
producción: es una aplicación de escritorio que se ejecuta en el equipo del usuario final.

Lo que sí existen son **tres contextos de ejecución**:

| Contexto | Dónde | Cómo llega |
|---|---|---|
| Desarrollo | Equipo del desarrollador | `cargo build` / `cargo run` |
| Integración continua | Runner `windows-latest` de GitHub Actions | Push o pull request |
| Equipo del usuario | Windows 10/11 del usuario final | Instalador, portable o gestor de paquetes |

Y **dos ediciones de compilación**, seleccionadas por *feature flags*:

| Edición | Comando | Tamaño | Contenido |
|---|---|---|---|
| GUI completa | `cargo build --release` | ~18 MB | Interfaz gráfica + CLI + bandeja |
| CLI-only | `cargo build --release --no-default-features` | ~4 MB | Solo consola |

## 2. Proceso de construcción

### 2.1 Perfil de release

```toml
[profile.release]
opt-level = 3       # optimización máxima
lto = true          # optimización entre unidades de compilación
codegen-units = 1   # una sola unidad: más lento de compilar, mejor binario
strip = true        # sin símbolos de depuración
panic = "abort"     # sin desenrollado de pila
```

Cada opción tiene consecuencia:

- `lto` + `codegen-units = 1` alargan sustancialmente el tiempo de compilación a cambio de
  un binario más pequeño y rápido.
- `strip = true` elimina los símbolos: un volcado de memoria no será legible sin la
  compilación original.
- `panic = "abort"` significa que **un panic mata el proceso sin desenrollar**. También es
  lo que hace que `Drop for InspectorService` no se ejecute ante un panic — y precisamente
  eso permite que el siguiente arranque detecte el cierre abrupto.

### 2.2 `build.rs`

Antes de compilar, `winres` incrusta en el ejecutable el icono `assets/rootcause.ico` y los
metadatos de Windows: nombre de producto, descripción, empresa, nombre interno, nombre de
archivo original y copyright. Son los que se ven en la pestaña Detalles de las propiedades
del `.exe`.

### 2.3 Reproducibilidad

`Cargo.lock` está versionado y fija **317 paquetes**. `rust-toolchain.toml` fija el canal
`stable` con `rustfmt` y `clippy`.

`REQUIERE VALIDACIÓN` — no se ha verificado que el build sea **bit a bit reproducible**.
Fijar el canal como `stable` (y no una versión concreta como `1.84.0`) significa que el
toolchain avanza con el tiempo, así que dos builds separados por meses pueden diferir. Para
un producto forense donde la trazabilidad del binario importe, fijar la versión exacta sería
una mejora.

## 3. Empaquetado

### 3.1 Los seis artefactos

| Artefacto | Script | Contenido |
|---|---|---|
| `RootCause-Setup.exe` | `package-inno.ps1` | Instalador Inno Setup de la edición GUI |
| `RootCause-Portable.zip` | `package-portable.ps1` | ZIP con `rootcause.exe` (GUI + CLI) |
| `RootCause-CLI-Portable.zip` | `package-cli-portable.ps1` | ZIP de la edición CLI-only |
| `RootCause.psm1` | `package-powershell-module.ps1` | Módulo PowerShell, 9 cmdlets |
| `RootCause-VSCode-Extension.vsix` | `package-vscode-extension.ps1` | Extensión VS Code |
| `SHA256SUMS.txt` | `hash-artifacts.ps1` | Hashes de los cinco anteriores |

### 3.2 `hash-artifacts.ps1` — dos decisiones bien razonadas

El script está comentado y las dos decisiones merecen constar:

**Decisión 1 — solo se hashean los artefactos publicables.**

```powershell
# Las subcarpetas (p.ej. build\RootCause-Portable\) son staging para armar los ZIP
# y NO deben hashearse: contienen un rootcause.exe interno que no es un asset.
$allowedDirs = @($buildDir, (Join-Path $buildDir 'installer'))
```

Sin este filtro, el archivo de hashes incluiría el `.exe` de staging que está dentro de la
carpeta desde la que se comprime el ZIP — un archivo que el usuario nunca descarga.

**Decisión 2 — nombres base y sin BOM.**

```powershell
'{0} *{1}' -f $hash.Hash, $artifact.Name    # basename, no ruta de CI
[System.IO.File]::WriteAllText($hashFile, …, (New-Object System.Text.UTF8Encoding($false)))
```

Se emiten nombres base para que `sha256sum -c SHA256SUMS.txt` funcione en la carpeta donde
el usuario descarga los assets planos. Y se escribe **sin BOM**, porque un BOM al inicio
rompe la verificación de la primera línea con `sha256sum`.

Ambas correcciones aparecen en el historial reciente del repositorio (commits `c61b353` y
`14073dc`), lo que indica que se descubrieron en uso real.

### 3.3 Orquestación

```powershell
.\scripts\release-product.ps1 -VerifyEnvironment
```

```powershell
.\scripts\release-product.ps1 -VerifyEnvironment -Publish
```

Parámetros: `-Version`, `-VerifyEnvironment`, `-Publish`, `-SkipPublicLanding`.
La versión, si no se pasa, se detecta leyendo `Cargo.toml` con `Get-ProjectVersion`.

También disponible como script POSIX: `./scripts/release-product.sh`.

## 4. Integración y entrega continuas

### 4.1 Los tres workflows

```mermaid
flowchart LR
    PUSH["push a master"] --> CI["ci.yml<br/>windows-latest"]
    PUSH -->|si toca landing/| PAGES["deploy-landing.yml<br/>ubuntu-latest"]
    TAG["tag vX.Y.Z"] --> REL["release-windows.yml<br/>windows-latest"]
    CI --> ART["Artefacto de CI"]
    REL --> GHR["GitHub Release<br/>6 assets"]
    PAGES --> SITE["GitHub Pages"]
```

### 4.2 `ci.yml`

| Paso | Comando |
|---|---|
| Formato | `cargo fmt --all -- --check` |
| Lint | `cargo clippy --all-targets --all-features -- -D warnings` |
| Tests | `cargo test --all-targets --all-features -- --nocapture` |
| Compilación de depuración | `cargo check --all-targets` |
| Compilación de release | `cargo build --release --verbose` |
| Artefacto | Binario + `README.md` + `LICENSE` + `SECURITY.md` + `docs/**` + `scripts/**` |

**Permisos**: `contents: read`. Mínimo necesario.

### 4.3 `release-windows.yml`

**Disparo**: tag `v*` o ejecución manual. **Permisos**: `contents: write`.

| # | Paso |
|---|---|
| 1 | Checkout + toolchain estable |
| 2 | `cargo generate-lockfile` si falta |
| 3 | `quality-gates.ps1` (formato, check, clippy, test, build release) |
| 4 | `package-portable.ps1` |
| 5 | Instalar Inno Setup vía Chocolatey |
| 6 | `package-inno.ps1` |
| 7 | `cargo build --release --no-default-features --target-dir target/cli` |
| 8 | `package-cli-portable.ps1` |
| 9 | `package-powershell-module.ps1` |
| 10 | Instalar Node.js 20 |
| 11 | `package-vscode-extension.ps1` |
| 12 | `hash-artifacts.ps1` |
| 13 | **Verificar los 6 artefactos** |
| 14 | Subir artefactos al workflow (siempre) |
| 15 | Publicar GitHub Release (solo si el disparo fue un tag) |

**El paso 13 es un control de calidad de entrega genuino:**

```powershell
foreach ($path in $required) {
  if (-not (Test-Path $path)) { Write-Error "Artefacto faltante: $path"; exit 1 }
  $size = (Get-Item $path).Length / 1MB
  Write-Host "OK  $path  ($([math]::Round($size, 2)) MB)" -ForegroundColor Green
}
```

Impide publicar un release al que le falte un artefacto. Comprueba existencia y muestra el
tamaño, pero **no comprueba que el tamaño sea mayor que cero** — un artefacto vacío pasaría
el filtro. Es una mejora menor y barata, registrada en
[15 · Riesgos](15-risks-and-technical-debt.md).

**Marcado de prerelease**: `prerelease: ${{ contains(github.ref_name, '-') }}` — un tag como
`v1.0.0-rc1` se publica automáticamente como prerelease. Detalle bien pensado.

> ⚠️ **Nota sobre el cuerpo del release.** El texto de las novedades está **incrustado en
> el YAML** del workflow y describe las funcionalidades de la versión 0.9 (detección
> anómala V1, resiliencia). Cada nuevo release publica ese mismo texto, que ya no
> corresponde. Registrado en [15 · Riesgos](15-risks-and-technical-debt.md).

### 4.4 `deploy-landing.yml`

Se dispara solo cuando cambian archivos bajo `landing/` o el propio workflow. Corre en
`ubuntu-latest` y despliega el directorio en GitHub Pages con `concurrency: pages` y
`cancel-in-progress: false`, lo que evita despliegues simultáneos.

### 4.5 Nota histórica

`docs/PLAN_MAESTRO.md` §5.1 registra que la landing vivía antes en un repositorio separado
(`rootcause-landing`) que se eliminó el 2026-06-19, y que el secret `LANDING_RELEASE_TOKEN`
quedó obsoleto. **Verificado en el commit analizado**: ninguno de los tres workflows
referencia ese secret. La migración está completa.

## 5. Publicación

### 5.1 Flujo de un release

```mermaid
sequenceDiagram
    autonumber
    actor D as Desarrollador
    participant R as Repositorio
    participant W as release-windows.yml
    participant G as GitHub Release

    D->>D: Bump de versión en Cargo.toml y manifests
    D->>D: Actualizar README, ROADMAP, landing, docs
    D->>D: run_fmt.ps1
    D->>R: git commit && git push
    R->>R: ci.yml debe quedar verde
    D->>R: git tag -a vX.Y.Z && git push origin vX.Y.Z
    R->>W: dispara el pipeline
    W->>W: quality gates + 6 artefactos + verificación
    W->>G: publica el release
    D->>G: gh release view vX.Y.Z --json assets
    D->>D: Actualizar hashes en los manifests de Scoop/Winget/Chocolatey
```

### 5.2 Checklist de release

Reproducida de `docs/PLAN_MAESTRO.md` §VI:

```text
☐ Bump de versión en Cargo.toml
☐ README.md — badge de versión
☐ ROADMAP.md — ítem marcado
☐ ARCHITECTURE.md — módulos nuevos
☐ OPERACION.md — acciones nuevas
☐ COMMANDS.md — comandos CLI nuevos
☐ RECLUTADORES.md — features nuevas
☐ INDEX.md — docs nuevos enlazados
☐ landing/index.html — versión y features
☐ run_fmt.ps1 sin errores · CI verde
☐ git tag -a vX.Y.Z && git push origin vX.Y.Z
☐ Verificar release: gh release view vX.Y.Z --json assets (6 artefactos, KB > 0)
☐ Verificar landing en el navegador
```

**Cuatro puntos que la checklist actual no cubre** y que este análisis recomienda añadir:

| Añadir | Por qué |
|---|---|
| `SECURITY.md` — tabla de versiones soportadas | Hoy dice `v0.17.x`; el producto va por `0.19.0` |
| `vscode-extension/package.json` — versión | Hoy dice `0.9.0` |
| El cuerpo de novedades de `release-windows.yml` | Describe la versión 0.9 |
| `docs/system-documentation/` — regenerar PDF | Esta documentación |

### 5.3 Estado de los canales de distribución

| Canal | Manifest | Versión | Hash | Publicado |
|---|---|---|---|---|
| GitHub Releases | — | `0.19.0` | ✅ `SHA256SUMS.txt` | ✅ |
| Scoop | `packaging/distribution/scoop/rootcause.json` | `0.19.0` | ✅ Hash real | `REQUIERE VALIDACIÓN` |
| Winget | `packaging/distribution/winget/rootcause.yaml` | `0.19.0` | ⚠️ `UPDATE_SHA256_ON_RELEASE` | `REQUIERE VALIDACIÓN` |
| Chocolatey | `packaging/chocolatey/rootcause.nuspec` | `0.19.0` | ⚠️ `UPDATE_SHA256_ON_RELEASE` | `REQUIERE VALIDACIÓN` |

Los tres manifests están al día en versión. **Dos de los tres conservan el marcador de hash
en lugar del valor real**, lo que impediría la instalación desde esos canales. No consta en
el repositorio que los paquetes estén publicados en los repositorios oficiales de cada
gestor.

## 6. Instalación en el equipo del usuario

### 6.1 Instalador Inno Setup

```powershell
RootCause-Setup.exe
```

Instalación silenciosa para despliegue corporativo:

```powershell
RootCause-Setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
```

El manifest de Winget declara los conmutadores `/SILENT` y `/SP-`.

### 6.2 Portable

Extraer el ZIP y ejecutar `rootcause.exe`. No requiere instalación ni escribe en el
registro. **Sí escribe** en `%LOCALAPPDATA%\RootCauseInspector\`, igual que la versión
instalada — las dos comparten datos si se usan en el mismo equipo.

### 6.3 Persistencia declarada en Scoop

```json
"persist": ["rootcause-history.db", "rootcause-history-backup.json"]
```

Scoop preserva esos dos archivos entre actualizaciones. `INFERENCIA`: la declaración **no
incluye** `rootcause-config.json`, `rootcause-agent-state.json` ni la carpeta `reports/`.
Como la aplicación los guarda en `%LOCALAPPDATA%` y no en el directorio de instalación de
Scoop, es probable que la persistencia de Scoop sea irrelevante en la práctica.
`REQUIERE VALIDACIÓN`.

## 7. Migraciones

**No hay migraciones de base de datos.** El esquema se garantiza con `CREATE TABLE IF NOT
EXISTS` en cada arranque. Ver
[07 · §8](07-database.md#8-migraciones-y-evolución-del-esquema).

**No hay migraciones de configuración.** Todos los campos llevan `#[serde(default)]`, así
que un archivo de una versión anterior carga sin error y adquiere los campos nuevos con su
valor por defecto.

**Consecuencia operativa**: actualizar de versión es sustituir el ejecutable. No hay pasos
de migración, ni ventana de mantenimiento, ni riesgo de esquema incompatible.

## 8. Generación de la documentación en PDF

### 8.1 El script

```bash
python scripts/build-docs-pdf.py
```

Lee los Markdown de `docs/system-documentation/` y produce un PDF por documento en
`docs/system-documentation/pdf/`.

**Los Markdown son la fuente única.** El script no los modifica: los lee, los convierte a
HTML con una hoja de estilo para papel y los renderiza. Si un documento cambia, basta con
volver a ejecutar el script — no hay dos versiones que mantener a mano.

### 8.2 Requisitos

```bash
pip install markdown xhtml2pdf
```

Comprobación previa sin generar nada:

```bash
python scripts/build-docs-pdf.py --check
```

### 8.3 Opciones

| Invocación | Efecto |
|---|---|
| `python scripts/build-docs-pdf.py` | Todos los documentos |
| `python scripts/build-docs-pdf.py 07 11` | Solo los que empiecen por `07` y `11` |
| `python scripts/build-docs-pdf.py --check` | Solo comprueba dependencias y archivos |
| `python scripts/build-docs-pdf.py --out RUTA` | Directorio de salida alternativo |

### 8.4 Qué produce cada PDF

| Elemento | Detalle |
|---|---|
| Portada | Nombre del sistema, título del documento, versión analizada, commit y fecha |
| Índice | Se genera automáticamente si el documento tiene 4 o más encabezados de nivel 2 |
| Pie de página | Sistema · documento · versión · fecha · número de página, en todas las páginas |
| Tablas | Con encabezado en azul de marca, partición de palabras largas para no desbordar |
| Código | Monoespaciada con fondo y barra lateral |
| Citas | Fondo ámbar con barra lateral |
| Formato | A4 vertical, márgenes de 1,6–2,1 cm |

La versión y el commit se leen automáticamente de `Cargo.toml` y de `.git/HEAD`, así que
**no hay ningún número que actualizar a mano** en la portada.

### 8.5 Limitaciones conocidas

Declaradas en la cabecera del propio script, para que no sean degradaciones silenciosas:

| Limitación | Motivo | Mitigación aplicada |
|---|---|---|
| **Los diagramas Mermaid no se renderizan como imagen** | `xhtml2pdf` no ejecuta JavaScript | Se incluyen como bloque de código monoespaciado con un aviso numerado. El PDF sigue siendo autocontenido y el lector tiene la fuente para pegarla en cualquier visor Mermaid |
| Las tablas muy anchas se aprietan | Ancho de página A4 | Fuente de 7,4 pt y partición de palabras largas |
| Los enlaces relativos entre documentos no navegan | Cada PDF es un archivo independiente | Se conservan como texto |

El script **informa al final cuántos diagramas incluyó como código**, en lugar de degradar
en silencio.

**Alternativa evaluada y descartada**: renderizar los diagramas con el CLI de Mermaid
(`mmdc`) requeriría Node.js y una descarga de Chromium, lo que haría el script no
reproducible en un equipo limpio. El compromiso elegido prioriza que **cualquiera pueda
regenerar los PDF con dos paquetes de Python**.

### 8.6 Verificación de la salida

```bash
python scripts/build-docs-pdf.py --check
```

Tras generar, comprobar que cada PDF existe y pesa más de cero:

```powershell
Get-ChildItem docs\system-documentation\pdf\*.pdf | Select-Object Name, Length
```

## 9. Logs

**No existe ningún sistema de logs.**

| Mecanismo | Estado |
|---|---|
| Archivo de log | ❌ |
| Registro en el Visor de eventos de Windows | ❌ |
| Salida por consola en modo GUI | ❌ (solo el mensaje de error de arranque en `stderr`) |
| Nivel de log configurable | ❌ |
| Rotación | ❌ |

**Lo más parecido a un log** es la tabla `audit_log` de SQLite, que registra acciones —no
eventos técnicos— y que ningún código lee.

**Consecuencia operativa**: si PowerShell falla en un equipo concreto, el usuario ve que un
tab está vacío pero no hay ninguna forma de averiguar por qué sin recompilar con
instrumentación. Es la carencia operativa más importante del producto. Registrada en
[15 · Riesgos](15-risks-and-technical-debt.md).

## 10. Métricas, monitoreo y alertas

| Mecanismo | Estado |
|---|---|
| Métricas del propio agente hacia el exterior | ❌ No existen |
| Endpoint de salud | ❌ No existe |
| Integración con Prometheus/Grafana | ❌ Contemplada solo para una hipotética edición Enterprise |
| Alertas al usuario | ✅ Toast, icono de bandeja, banner de veredicto |
| Alertas a terceros | ❌ No existen |
| Automonitoreo | ✅ `AgentHealth`: heartbeat, cierre abrupto, integridad de configuración |

**El sistema monitoriza el equipo, no se monitoriza a sí mismo hacia fuera.** Lo único que
sabe de su propio estado lo expone localmente, en la interfaz y en `status --json`.

Para vigilar una flota, la ruta actual es ejecutar `rootcause status --json` desde una
tarea programada y enviar la salida a la herramienta de monitorización que ya se use. Ver
[09 · §10](09-apis-and-integrations.md#10-ejemplos-de-integración).

## 11. Respaldos

| Dato | Respaldo automático | Cobertura |
|---|---|---|
| Historial (`snapshots`) | ✅ `export_history_backup` → JSON | ⚠️ Solo las columnas de `SnapshotRow`, y **no existe función de restauración** |
| Incidentes | ❌ | — |
| Auditoría | ❌ | — |
| Baselines | ❌ | — |
| Configuración | ❌ | — |
| Reportes | ➖ Ya son archivos independientes | — |

**El respaldo automático se escribe junto a la base de datos**, así que un fallo de disco
pierde ambos.

### 11.1 Respaldo completo recomendado

Con la aplicación cerrada:

```powershell
Copy-Item -Recurse "$env:LOCALAPPDATA\RootCauseInspector" "D:\backup\rootcause-$(Get-Date -Format yyyyMMdd)"
```

Copia las cinco tablas, la configuración, el estado del agente y los reportes.

## 12. Recuperación

| Escenario | Procedimiento | Coste |
|---|---|---|
| Base de datos corrupta | Borrar `rootcause-history.db` | **Se pierden las tres baselines.** Ver aviso abajo |
| Configuración corrupta | Borrar el JSON, o `rootcause config init` | Se pierden los ajustes; el sistema arranca igual |
| Estado del agente corrupto | Borrar `rootcause-agent-state.json` | Se pierde la detección de cierre abrupto de esa sesión |
| Instalación corrupta | Reinstalar | Los datos de usuario se conservan |
| Restaurar desde copia | Cerrar la app, sustituir la carpeta | Estado completo del momento de la copia |

> ⚠️ **Borrar la base de datos no es una limpieza de espacio, es una decisión forense.**
> Al perder las baselines, la siguiente ejecución las siembra de nuevo **en silencio**. Si
> el equipo ya estaba comprometido, el estado comprometido pasa a ser el "estado bueno
> conocido" y los cambios previos dejan de reportarse para siempre.

## 13. Rollback

| Nivel | Procedimiento | Riesgo |
|---|---|---|
| Versión de la aplicación | Descargar el release anterior de GitHub y sustituir el ejecutable | ✅ Muy bajo: el esquema y la configuración son compatibles hacia atrás |
| Código | `git revert` + nuevo tag | Bajo |
| Landing | Revertir `landing/` y hacer push | Muy bajo: se redespliega solo |
| Release publicado | `gh release delete vX.Y.Z` | Medio: quien ya descargó conserva su copia |

**El rollback de versión es especialmente seguro en este producto** por dos razones
concretas: el esquema SQLite solo crece (nunca cambia columnas) y la configuración tolera
campos desconocidos gracias a `#[serde(default)]`. Una versión anterior lee sin problema
los datos escritos por una posterior.

## 14. Mantenimiento periódico

| Tarea | Frecuencia sugerida | Comando |
|---|---|---|
| Actualizar dependencias | Mensual | `cargo update` + CI verde |
| Auditar vulnerabilidades | Mensual | `cargo audit` — ⚠️ **hoy no está en CI** |
| Revisar el tamaño de la base | Trimestral | Inspeccionar `rootcause-history.db` |
| Respaldo completo | Según necesidad | Ver §11.1 |
| Revisar y aceptar baselines | Tras cambios legítimos | Botón en la interfaz o `--accept` en la CLI |
| Limpiar reportes antiguos | Semestral | Borrar de `reports/` — **no hay rotación automática** |
| Verificar coherencia de versiones | En cada release | Ver §5.2 |
| Regenerar los PDF de esta documentación | Al cambiar un documento | `python scripts/build-docs-pdf.py` |

> Los reportes forenses **no se rotan ni se recortan**: se acumulan indefinidamente en
> `reports/`. Con el reporte diario activado, son 365 archivos al año. Registrado en
> [15 · Riesgos](15-risks-and-technical-debt.md).

## 15. Operación diaria del usuario

| Situación | Acción recomendada |
|---|---|
| Primera ejecución | Dejar que siembre las tres baselines. **No habrá alertas de cambio: es correcto** |
| El equipo va lento | Abrir el tab Resumen, leer el veredicto, revisar el proceso dominante |
| Aparece un cambio de autoarranque | Verificar si se reconoce; **aceptar la baseline solo si es legítimo** |
| Aparece un equipo desconocido en la red | Verificar que pertenece a la red; si la MAC del gateway cambió, comprobarlo antes que nada |
| Se necesita evidencia para un tercero | `rootcause report` o el botón de la interfaz. **Revisar el contenido antes de compartirlo** |
| La observación liviana no basta | Iniciar una captura WPR, reproducir el problema, detener y analizar |
| Tras una instalación legítima | Revisar y aceptar las baselines afectadas |

---

[← 12 · Pruebas y calidad](12-testing-and-quality.md) · [Índice](README.md) · [Siguiente: 14 · Solución de problemas →](14-troubleshooting.md)
