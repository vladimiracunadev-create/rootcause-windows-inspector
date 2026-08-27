# 15 · Riesgos y deuda técnica

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

> **Este documento es el registro de hallazgos.** Se elaboró bajo el principio de que
> documentar no debe cambiar el comportamiento del sistema. Tras entregarlo, el
> responsable del producto pidió **resolver lo que fuera resoluble sin rediseño**, y
> ocho hallazgos se corrigieron en esa segunda pasada. Cada entrada indica su estado.

## 0. Hallazgos resueltos en esta entrega

| # | Hallazgo | Cómo se resolvió |
|---|---|---|
| [R-01](#r-01--escapado-incorrecto-de-comillas-en-la-notificación-toast) | Inyección de comandos en la notificación toast | `windows::escape_ps_single_quoted` centraliza la regla (`'` → `''`). `ai.rs` la reutiliza. 4 tests |
| [R-02](#r-02--un-error-de-base-de-datos-deja-la-detección-ciega-en-silencio) | Detección ciega en silencio ante fallo de base de datos | `DiffOutcome` de tres estados + alerta *"Detección de cambios no disponible"*. 4 tests |
| [R-03](#r-03--sin-auditoría-de-vulnerabilidades-de-dependencias) | Sin auditoría de dependencias | `cargo audit` en `ci.yml` como **gate** + `.cargo/audit.toml` con 3 exclusiones justificadas |
| [R-16](#r-16--rutas-absolutas-de-la-máquina-del-autor-en-scripts-versionados) | Rutas absolutas en scripts versionados | `run_fmt.ps1` y `run_check.ps1` resuelven cargo por PATH/rustup y usan `$PSScriptRoot` |
| [R-17](#r-17--desincronización-de-versión-en-cuatro-lugares) | Desincronización de versión en cuatro lugares | Los cuatro sincronizados; el cuerpo del release pasa a enlazar en vez de duplicar |
| [R-23](#r-23--el-paso-de-verificación-del-release-no-comprueba-el-tamaño) | Artefacto vacío pasaba la verificación del release | Se comprueba `Length >= 1024` |
| — | La CI no compilaba la edición CLI-only | Paso `cargo build --release --no-default-features` en `ci.yml` |
| Parcial de [R-05](#r-05--sin-cobertura-de-pruebas-en-los-módulos-más-críticos) | Sin pruebas en módulos críticos | 11 tests nuevos: **37** en total (antes 26). `rules::classify_process` y `baseline.rs` pasan de 0 a cubiertos |

**No se tocó** lo que exige rediseño o decisión del autor: sistema de logs (R-04),
división de `app.rs` (R-06), duplicación del motor de baseline (R-07), lectura de la
auditoría (R-08), timeouts e hilos (R-11, R-12), migraciones (R-13), firma digital y
`meta::EMAIL`.

## 1. Cómo leer este registro

Cada hallazgo tiene:

| Campo | Significado |
|---|---|
| **Severidad** | 🔴 Crítica · 🟠 Alta · 🟡 Media · 🟢 Baja |
| **Impacto** | Qué ocurre si se materializa |
| **Probabilidad** | Alta / Media / Baja |
| **Evidencia** | Archivo y símbolo donde se comprueba |
| **Ubicación** | Ruta concreta |
| **Recomendación** | Qué hacer |
| **Prioridad** | P1 (ahora) · P2 (próxima versión) · P3 (cuando toque) · P4 (opcional) |

## 2. Resumen

| Severidad | Confirmados | Potenciales | Total | Resueltos |
|---|---:|---:|---:|---:|
| 🔴 Crítica | 1 | 1 | 2 | **2** |
| 🟠 Alta | 4 | 2 | 6 | 2 (1 parcial) |
| 🟡 Media | 11 | 3 | 14 | 2 |
| 🟢 Baja | 8 | 1 | 9 | 1 |
| **Total** | **24** | **7** | **31** | **8** |

### 2.1 Los cinco de mayor prioridad

| # | Hallazgo | Severidad | Esfuerzo |
|---|---|:--:|:--:|
| [R-01](#r-01--escapado-incorrecto-de-comillas-en-la-notificación-toast) | Escapado incorrecto de comillas en la notificación toast | 🔴 | ✅ **Resuelto** |
| [R-02](#r-02--un-error-de-base-de-datos-deja-la-detección-ciega-en-silencio) | Un error de base de datos deja la detección ciega en silencio | 🔴 | ✅ **Resuelto** |
| [R-03](#r-03--sin-auditoría-de-vulnerabilidades-de-dependencias) | Sin auditoría de vulnerabilidades de dependencias | 🟠 | ✅ **Resuelto** (gate) |
| [R-04](#r-04--sin-ningún-sistema-de-logs) | Sin ningún sistema de logs | 🟠 | ⏳ Pendiente — Medio |
| [R-05](#r-05--sin-cobertura-de-pruebas-en-los-módulos-más-críticos) | Sin cobertura de pruebas en los módulos más críticos | 🟠 | ⏳ Parcial — Medio |

---

## 3. Hallazgos confirmados

### R-01 · Escapado incorrecto de comillas en la notificación toast

> ✅ **RESUELTO.** `windows::escape_ps_single_quoted` centraliza la regla correcta
> (`'` → `''`) y `show_toast_notification` la usa. El cuerpo se recorta **antes** de
> escapar, para no partir un par `''` por la mitad. `ai.rs` reutiliza la misma función,
> de modo que la regla vive en un solo sitio. Cubierto por 3 tests, uno de ellos con una
> carga de inyección realista.


| | |
|---|---|
| **Severidad** | 🔴 Crítica |
| **Categoría** | Seguridad — inyección de comandos |
| **Impacto** | Ejecución de código en un script de PowerShell construido por la aplicación. **Si RootCause corre elevado y el proceso malicioso no, hay elevación de privilegios** |
| **Probabilidad** | Baja — requiere que el adversario ya ejecute código en el equipo |
| **Ubicación** | `src/services/windows.rs` — `show_toast_notification` |
| **Prioridad** | **P1** |

**Evidencia.** La función escapa la comilla simple como `\'`:

```rust
let safe_title = title.replace('\'', "\\'");
let safe_body  = body.replace('\'', "\\'").chars().take(200).collect::<String>();
```

...y después inserta ambos dentro de cadenas **entre comillas simples** del script. En
PowerShell, dentro de una cadena entre comillas simples la barra invertida **no es un
carácter de escape**: la forma de representar una comilla es duplicarla (`''`).

**El propio repositorio lo hace bien en otro sitio**, lo que confirma que es un descuido y
no una decisión: `src/services/ai.rs` usa `replace('\'', "''")` en sus tres
interpolaciones.

**Ruta de explotación.** El `body` es `snapshot.overview.primary_reason`, que en el caso
crítico se compone con `process.name` (`rules::build_alerts`). El nombre de archivo de un
proceso lo controla el adversario, y Windows admite comillas simples y otros caracteres de
shell en los nombres de archivo.

**Mitigaciones presentes** (que reducen, no eliminan): el `body` se trunca a 200
caracteres, el script está envuelto en `try { } catch { }`, y la notificación tiene un
enfriamiento de 90 s.

**Recomendación.** Dos niveles:

1. Inmediato: `replace('\'', "''")` en ambas líneas, alineándolo con `ai.rs`.
2. Preferible: no interpolar. Pasar título y cuerpo por variables de entorno al proceso
   hijo y leerlos en el script con `$env:...`, eliminando la clase entera de problema.

Detalle completo en [11 · §8.2](11-security.md#82-inyección-de-comandos--un-punto-real).

---

### R-02 · Un error de base de datos deja la detección ciega en silencio

> ✅ **RESUELTO.** `baseline::DiffOutcome` distingue `Seeded` (primera foto, sano) de
> `Unavailable` (no se pudo leer la baseline). `collect_snapshot` reúne las superficies
> ciegas y emite la alerta *"Detección de cambios no disponible"*, con la advertencia de
> no borrar la base sin restaurar copia. Cubierto por 4 tests.


| | |
|---|---|
| **Severidad** | 🔴 Crítica |
| **Categoría** | Correctitud — fallo silencioso |
| **Impacto** | **La detección forense deja de funcionar sin que nada lo indique.** Ni alerta, ni mensaje, ni cambio visible |
| **Probabilidad** | Baja — requiere un fallo de SQLite |
| **Ubicación** | `src/services/baseline.rs` — `diff_surface`; `src/services/inspector.rs` — `diff_persistence_baseline` |
| **Prioridad** | **P1** |

**Evidencia.**

```rust
let baseline = match store.load_baseline(surface_id) {
    Ok(baseline) => baseline,
    Err(_) => return false,     // ← el error se descarta
};
```

El valor `false` significa "no había baseline previa contra la que comparar", que es
**exactamente el mismo valor** que se devuelve en el caso legítimo de la primera foto. El
llamador no puede distinguir "es la primera vez" de "no se pudo leer la base".

Consecuencia: si la base de datos se corrompe o queda bloqueada, las tres superficies
vigiladas —autoarranque, servicios y red conocida— dejan de reportar cambios. El producto
sigue mostrando procesos, conexiones y temporales con normalidad, así que **el usuario no
tiene ningún motivo para sospechar** que ha perdido la capacidad forense.

Para un producto cuyo argumento central es la detección de cambios, es el peor modo de
fallo posible: no es que avise de menos, es que **parece funcionar**.

**Recomendación.** Cambiar la firma a un tri-estado:

```rust
enum DiffOutcome { NoBaseline, Compared, Unavailable(String) }
```

y que `Unavailable` genere una `Alert` visible, del mismo modo que ya se hace con
*"Persistencia con advertencia"* y *"Configuración con fallback"*. El patrón ya existe en
el código; solo falta aplicarlo aquí.

---

### R-03 · Sin auditoría de vulnerabilidades de dependencias

> ✅ **RESUELTO.** `ci.yml` ejecuta `cargo audit` en cada push **como gate**.
>
> La primera ejecución real (2026-08-27, 375 dependencias contra 1 226 avisos) encontró
> **3 vulnerabilidades y 12 avisos**. Investigadas una a una: las tres proceden de crates
> que **solo se compilan en Linux** —`quick-xml` vía `wayland-scanner`, y la ruta Unix de
> `webbrowser` vía `egui-winit`—, así que **ninguna afecta al producto en Windows**. Se
> ignoran por ID en `.cargo/audit.toml`, con su justificación; un aviso nuevo sobre esas
> mismas crates sí rompería la construcción.
>
> Queda anotado para vigilar: RUSTSEC-2026-0190 (unsoundness en `anyhow`), que sí se
> compila en Windows, aunque es un aviso de *unsoundness* y no rompe el gate.
> Detalle en [11 · §9.3](11-security.md#93-resultado-de-la-primera-auditoría-real).


| | |
|---|---|
| **Severidad** | 🟠 Alta |
| **Categoría** | Seguridad — cadena de suministro |
| **Impacto** | Una vulnerabilidad conocida en cualquiera de los 317 paquetes pasaría inadvertida |
| **Probabilidad** | Media — 317 paquetes es una superficie considerable |
| **Ubicación** | `.github/workflows/ci.yml` |
| **Prioridad** | **P1** |

**Evidencia.** No hay `cargo audit`, ni `cargo deny`, ni Dependabot configurado en el
repositorio. La CI comprueba formato, lint, tests y compilación, pero nada sobre CVE.

`rusqlite` con feature `bundled` merece mención aparte: compila SQLite desde fuente, así
que hereda cualquier vulnerabilidad de esa versión de SQLite hasta que se actualice la
crate.

**Recomendación.** Añadir a `ci.yml`:

```yaml
- name: Auditoria de dependencias
  run: cargo install cargo-audit --locked && cargo audit
```

Coste: unos minutos por ejecución. Considerar también activar Dependabot.

---

### R-04 · Sin ningún sistema de logs

| | |
|---|---|
| **Severidad** | 🟠 Alta |
| **Categoría** | Operación — diagnosticabilidad |
| **Impacto** | Un fallo en el equipo del usuario **no deja ningún rastro**. Es imposible diagnosticar sin recompilar con instrumentación |
| **Probabilidad** | Alta — ocurre cada vez que algo falla |
| **Ubicación** | Todo el proyecto |
| **Prioridad** | **P2** |

**Evidencia.** No hay `log`, `tracing`, `env_logger` ni ningún archivo de registro. Los
errores se absorben con `unwrap_or_default()` o se muestran como alertas; el detalle
técnico se pierde.

Ejemplo concreto: si `windows::relevant_services()` falla, `collect_snapshot` recibe una
lista vacía y sigue. El usuario ve el tab Servicios vacío. **En ninguna parte queda
registrado por qué.**

**La ironía**: es una herramienta forense cuyo propósito es explicar la causa raíz de los
problemas, y no puede explicar los suyos.

**Recomendación.** Añadir `log` + un backend a archivo, con nivel configurable en
`rootcause-config.json` y rotación por tamaño. Registrar como mínimo: fallos de PowerShell
con el comando y el `stderr`, errores de SQLite y errores de la integración de IA. Coste
estimado: 1 dependencia y unas 4 horas.

---

### R-05 · Sin cobertura de pruebas en los módulos más críticos

> ⏳ **PARCIALMENTE RESUELTO.** 37 tests (antes 26). Cubiertos ahora:
> `rules::classify_process` (la acumulación de indicios, los cortes de severidad y el
> motivo neutro), `baseline.rs` completo, y el escapado y la validación de IP de
> `windows.rs`. **Siguen sin pruebas** `persistence.rs`, `report.rs`, `cli.rs` y —lo más
> importante— `temp_scan::clean_user_temp`, la única función que borra archivos.


| | |
|---|---|
| **Severidad** | 🟠 Alta |
| **Categoría** | Calidad |
| **Impacto** | Una regresión en la clasificación de severidad, en el motor de baseline o en la limpieza de archivos no se detecta |
| **Probabilidad** | Media |
| **Ubicación** | `persistence.rs`, `baseline.rs`, `report.rs`, `cli.rs`, y las funciones puras de `windows.rs` |
| **Prioridad** | **P2** |

**Evidencia.** 26 tests, ninguno en:

| Módulo sin tests | Por qué importa |
|---|---|
| `persistence.rs` (575 líneas) | Todo el SQL, la retención y el anti-duplicado |
| `baseline.rs` (137 líneas) | El motor de diff de las **tres** superficies |
| `report.rs` (260 líneas) | El reporte forense |
| `cli.rs` (1 233 líneas) | Incluye `StatusJson`, el contrato de integración |
| `temp_scan::clean_user_temp` | **La única función que borra archivos del usuario** |
| `rules::classify_process` | Fija la severidad de todos los procesos |

**Nota de corrección**: `docs/PLAN_MAESTRO.md` §I registra "Solo 1 test unitario". Esa
cifra está desactualizada: hay 26. La deuda real es de **distribución**, no de cantidad.

**Recomendación.** Las cuatro áreas de prioridad crítica son de dificultad baja o muy baja
y no requieren dependencias nuevas. Plan detallado en
[12 · §13](12-testing-and-quality.md#13-plan-de-pruebas-recomendado).

---

### R-06 · `app.rs` con 6 998 líneas en un solo archivo

| | |
|---|---|
| **Severidad** | 🟠 Alta |
| **Categoría** | Mantenibilidad |
| **Impacto** | Dificulta la navegación, la revisión de cambios y el trabajo en paralelo. Aumenta el riesgo de conflicto en cada modificación de la interfaz |
| **Probabilidad** | Alta — es una fricción constante |
| **Ubicación** | `src/app.rs` |
| **Prioridad** | **P2** |

**Evidencia.** 6 998 líneas: el **40 %** del código del proyecto en un archivo. Contiene
paleta, temas, navegación, estado, ciclo de vida, acciones, 12 funciones de dibujo de tab,
la sección Docker, los iconos vectoriales y ~20 widgets reutilizables.

`docs/PLAN_MAESTRO.md` §III ya registra esta tarea, con una cifra desactualizada de 2 973
líneas — es decir, **el archivo ha crecido un 135 % desde que se anotó la deuda**.

**Recomendación.** División natural, sin cambiar comportamiento:

```text
src/app/
├── mod.rs           RootCauseApp, estado, ciclo de vida
├── theme.rs         Palette, pal(), set_theme, configure_fonts
├── widgets.rs       pill, pbar, table_header, sparkline_card, cards
├── icons.rs         draw_ic y la familia de iconos vectoriales
├── nav.rs           Tab, sidebar, topbar, statusbar
└── tabs/            un archivo por tab
```

Coste estimado: 1–2 días. **Riesgo de la refactorización: medio** — sin tests de interfaz,
la verificación es manual.

---

### R-07 · Duplicación del motor de baseline

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Deuda arquitectónica |
| **Impacto** | Dos implementaciones del mismo algoritmo pueden divergir. Una corrección aplicada a una no llega a la otra |
| **Probabilidad** | Media |
| **Ubicación** | `inspector.rs::diff_persistence_baseline` vs `baseline.rs::diff_surface`; tablas `persistence_baseline` y `baseline` |
| **Prioridad** | **P3** |

**Evidencia.** Ambas funciones implementan exactamente el mismo algoritmo: cargar baseline
→ si vacía, sembrar y devolver `false` → clasificar `Added`/`Modified`/`Removed`/`Unchanged`
→ añadir sintéticos → devolver `true`. Solo difieren en el tipo de dato y en el campo que
comparan (`entry.command` vs `item.value`).

**Origen histórico**: la baseline de autoarranque llegó en la versión 0.12 con su tabla
propia; el motor genérico se extrajo en la 0.13. La primera nunca se migró.

**Recomendación.** Migrar autoarranque al motor genérico con una `SurfaceSpec` propia,
usando `persistence_entry_key` como `key` y `entry.command` como `value`. Requiere migrar
los datos de `persistence_baseline` a `baseline` con `surface = 'autostart'`, lo que
**necesita una migración real de datos** — y hoy no hay mecanismo de migración (ver R-13).

Alternativa de menor coste: dejar las dos y añadir un comentario cruzado en ambas que
advierta de que deben mantenerse sincronizadas.

---

### R-08 · La tabla `audit_log` se escribe pero nunca se lee

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Funcionalidad incompleta |
| **Impacto** | La capacidad de auditoría existe y funciona, pero es inaccesible desde el producto |
| **Probabilidad** | Alta — es el estado actual |
| **Ubicación** | `src/services/persistence.rs` — `record_audit` |
| **Prioridad** | **P3** |

**Evidencia.** `record_audit` se invoca desde cinco lugares. **Ninguna función lee la
tabla**: no hay `SELECT ... FROM audit_log` en todo el código, ni comando de CLI, ni tab de
la interfaz.

Para un producto forense, poder responder "¿qué se hizo en este equipo y cuándo?" es una
capacidad natural. Los datos están; falta la ventana.

**Recomendación.** Añadir `PersistenceStore::load_recent_audits(limit)` y exponerlo como
`rootcause audit [N] [--json]` y como sección del tab Historial. Coste: ~3 horas.

---

### R-09 · `audit_log` crece sin límite

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Categoría** | Operación |
| **Impacto** | Crecimiento indefinido de la base de datos |
| **Probabilidad** | Baja — el crecimiento es lento |
| **Ubicación** | `src/services/persistence.rs` |
| **Prioridad** | **P4** |

**Evidencia.** `snapshots` e `incidents` tienen recorte (`trim_snapshots`, `trim_incidents`).
`audit_log` no tiene ninguno.

En la práctica el crecimiento es lento: las acciones son manuales, salvo `agent-start` y
`agent-stop`, que son una por ejecución. Con 5 arranques diarios son ~3 650 filas al año.

**Recomendación.** Añadir `audit_limit` a `CollectionConfig` y un `trim_audit`, por
simetría con las otras dos tablas. **Considerar antes**: recortar la auditoría destruye
evidencia. Un límite alto (10 000) o por antigüedad (2 años) sería más apropiado que uno
pequeño.

---

### R-10 · Los reportes forenses no se rotan

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Categoría** | Operación |
| **Impacto** | Acumulación indefinida de archivos en `reports/` |
| **Probabilidad** | Media si `ui.daily_report` está activo |
| **Ubicación** | `src/services/report.rs` — `save_report` |
| **Prioridad** | **P4** |

**Evidencia.** `save_report` escribe y nunca borra. Con el reporte diario activo son 365
archivos al año.

**Recomendación.** Conservar los N más recientes (configurable), o avisar en la interfaz
cuando la carpeta supere cierto tamaño.

---

### R-11 · Sin timeout en las invocaciones a PowerShell

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Robustez |
| **Impacto** | Si un cmdlet se cuelga, **la captura se bloquea indefinidamente y con ella la interfaz** |
| **Probabilidad** | Baja |
| **Ubicación** | `src/services/windows.rs` — `powershell`, y todas las funciones que usan `Command::output()` |
| **Prioridad** | **P2** |

**Evidencia.** `Command::output()` de la biblioteca estándar de Rust **no admite timeout**:
bloquea hasta que el hijo termina. Como la captura corre en el hilo de la interfaz, un
cmdlet colgado congela la ventana.

Escenarios realistas: `Get-WinEvent` sobre un registro de eventos corrupto,
`Get-ScheduledTask` con el servicio de tareas degradado, `Get-NetNeighbor` en una red con
problemas.

**Nota**: la extensión de VS Code sí impone timeout (8 s), y la llamada de IA también
(`ai.timeout_secs`). La recolección local, no.

**Recomendación.** Lanzar con `Command::spawn()` y esperar con un temporizador, matando el
hijo al vencer; o mover la recolección a un hilo aparte para que la interfaz siga
respondiendo. La segunda opción resolvería además R-12.

---

### R-12 · La captura bloquea el hilo de la interfaz

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Rendimiento / experiencia de uso |
| **Impacto** | La ventana se congela durante cada captura |
| **Probabilidad** | Alta — ocurre en cada ciclo |
| **Ubicación** | `src/app.rs` — `refresh_now`; `src/services/inspector.rs` — `collect_snapshot` |
| **Prioridad** | **P3** |

**Evidencia.** Todo el sistema es síncrono y de un solo hilo. Una captura lanza varios
procesos de PowerShell secuencialmente, cada uno con su coste de arranque.

El diseño ya mitiga esto agrupando trabajo (un solo script para toda la red, una sola
consulta para hasta 12 líneas de comandos), pero no lo elimina.

**Recomendación.** Mover `collect_snapshot` a un hilo con un canal hacia la interfaz. Es un
cambio acotado —`RootCauseApp` ya tiene el patrón de estado y el ciclo de redibujado— y
resolvería también R-11.

---

### R-13 · Sin mecanismo de migración del esquema

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Evolución |
| **Impacto** | Añadir, renombrar o cambiar de tipo una **columna** rompería las instalaciones existentes |
| **Probabilidad** | Baja hoy; **cierta** en cuanto haga falta un cambio de columna |
| **Ubicación** | `src/services/persistence.rs` — `ensure_schema` |
| **Prioridad** | **P3** |

**Evidencia.** El esquema se garantiza con `CREATE TABLE IF NOT EXISTS`. Eso permite añadir
tablas e índices nuevos —así llegaron `persistence_baseline` y `baseline`— pero **no toca
una tabla que ya exista**.

**Por qué no ha dolido aún**: el esquema está diseñado para no necesitarlo. La información
variable viaja dentro de `payload_json` y `alerts_json`, texto libre. Añadir un campo a
`IncidentSummary` no requiere tocar el esquema. Es un diseño acertado, no una casualidad.

**Recomendación.** Introducir `PRAGMA user_version` y una función `migrate()` con un `match`
sobre la versión, **antes** de necesitarla. Coste hoy: ~2 horas. Coste cuando haga falta:
mucho mayor, e incluye instalaciones ya desplegadas.

---

### R-14 · El respaldo del historial es parcial y no restaurable

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Continuidad |
| **Impacto** | Ante la pérdida de la base, el respaldo automático no permite recuperar nada |
| **Probabilidad** | Media |
| **Ubicación** | `src/services/persistence.rs` — `export_history_backup` |
| **Prioridad** | **P3** |

**Evidencia.** El respaldo cubre solo `snapshots`, y solo las columnas que expone
`SnapshotRow`. **No cubre** incidentes, auditoría ni las tres baselines. Además se escribe
**junto a la base de datos**, así que un fallo de disco pierde ambos. Y **no existe ninguna
función que lea ese archivo**: no hay restauración.

Es un respaldo de *consulta*, no de recuperación — y el nombre `backup` sugiere lo
contrario.

**Recomendación.** Dos opciones:
1. Copiar el archivo `.db` completo a una ruta configurable (respaldo real).
2. Renombrar a `export_history_json` y documentar que es una exportación, no un respaldo.

---

### R-15 · Borrar la base de datos normaliza un compromiso existente

| | |
|---|---|
| **Severidad** | 🟠 Alta |
| **Categoría** | Seguridad — modo de fallo del diseño |
| **Impacto** | Si el equipo ya estaba comprometido, el estado comprometido pasa a ser el "estado bueno conocido" **y deja de reportarse para siempre** |
| **Probabilidad** | Media — borrar la base es un consejo habitual ante corrupción |
| **Ubicación** | Consecuencia de `baseline::diff_surface` + `PersistenceStore::new` |
| **Prioridad** | **P2** |

**Evidencia.** Al no encontrar baseline, el sistema siembra la actual **en silencio**. Es
el comportamiento correcto en una instalación nueva, y peligroso en un equipo que lleva
meses funcionando.

Ninguna interfaz advierte de esto.

**Recomendación.** Registrar la fecha de la primera siembra. Si el sistema detecta que
**tenía** baselines y ahora no —por ejemplo, porque hay historial pero no baseline—,
mostrar una advertencia explícita en lugar de resembrar en silencio.

---

### R-16 · Rutas absolutas de la máquina del autor en scripts versionados

> ✅ **RESUELTO.** Ambos scripts resuelven cargo por `PATH` → `rustup which cargo` →
> `%USERPROFILE%\.cargoin`, y usan `$PSScriptRoot` como raíz. `run_check.ps1` ahora
> ejecuta formato, clippy y tests, y devuelve código de salida en vez de escribir un log.


| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Portabilidad |
| **Impacto** | Los scripts no funcionan para ningún otro desarrollador sin editarlos |
| **Probabilidad** | Alta |
| **Ubicación** | `run_check.ps1`, `run_fmt.ps1` |
| **Prioridad** | **P3** |

**Evidencia.**

```powershell
$env:PATH = "C:\Users\vbav\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin;C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC\14.43.34808\bin\Hostx64\x64;" + $env:PATH
Set-Location "C:\dev\rootcause-windows-inspector"
```

Incluyen el nombre de usuario, una versión exacta de MSVC y una ruta de proyecto fija.

**Recomendación.** Resolver el toolchain con `rustup which cargo` y la ruta del proyecto
con `$PSScriptRoot`. Ambos cambios son de una línea.

---

### R-17 · Desincronización de versión en cuatro lugares

> ✅ **RESUELTO.** `SECURITY.md` pasa a `v0.19.x`, `vscode-extension/package.json` a
> `0.19.0`, `PLAN_MAESTRO.md` corrige las cifras obsoletas, y el cuerpo del release
> **enlaza** al roadmap y a esta documentación en lugar de duplicar un texto que
> envejece con cada versión.


| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Coherencia documental |
| **Impacto** | Confusión sobre qué versión está soportada, publicada o descrita |
| **Probabilidad** | Alta — ya ocurre |
| **Prioridad** | **P2** |

**Evidencia.** El producto está en `0.19.0` (`Cargo.toml`). Sin embargo:

| Lugar | Declara | Debería |
|---|---|---|
| `SECURITY.md` — versiones soportadas | `v0.17.x` activa | `v0.19.x` |
| `vscode-extension/package.json` | `"version": "0.9.0"` | Coherente con el producto, o política de versión independiente documentada |
| `release-windows.yml` — cuerpo del release | Describe funcionalidades de la versión 0.9 | Las de la versión que se publica |
| `docs/PLAN_MAESTRO.md` §I | "Solo 1 test unitario" · `app.rs` con "2 973 líneas" | 26 tests · 6 998 líneas |

**Recomendación.** Añadir estos cuatro puntos a la checklist de release
(`docs/PLAN_MAESTRO.md` §VI), o automatizar la comprobación en CI leyendo la versión de
`Cargo.toml` y contrastándola.

---

### R-18 · `automatic_actions_enabled` se declara pero nadie lo lee

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Categoría** | Claridad |
| **Impacto** | Quien lo active esperando remediación automática no obtendrá ningún cambio |
| **Probabilidad** | Baja |
| **Ubicación** | `src/config.rs` — `RemediationConfig` |
| **Prioridad** | **P4** |

**Evidencia.** `manual_actions_enabled` se lee en cuatro sitios.
`automatic_actions_enabled` **no se lee en ninguno** fuera de su propia definición.

Que exista y no haga nada es **correcto hoy** —el producto declara explícitamente no
aplicar remediación automática— pero conviene que se sepa.

**Recomendación.** Documentarlo como reservado en el propio campo, o retirarlo hasta que se
implemente.

---

### R-19 · Sin validación de coherencia en la configuración del usuario

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Robustez |
| **Impacto** | Umbrales incoherentes producen clasificaciones absurdas sin ningún aviso |
| **Probabilidad** | Media |
| **Ubicación** | `src/config.rs` |
| **Prioridad** | **P3** |

**Evidencia.** Nada impide `cpu_critical_percent: 10` con `cpu_warning_percent: 50`, ni
`history_limit: 0`, ni valores negativos. El test
`valores_por_defecto_son_razonables` verifica los **valores por defecto**, no los del
usuario.

Con `cpu_critical < cpu_warning`, la rama crítica del `if`/`else if` de `classify_process`
gana siempre y la de advertencia nunca se alcanza.

**Recomendación.** Añadir `RootCauseConfig::validate() -> Vec<String>` que compruebe los
invariantes y devuelva advertencias, mostradas como `Alert` igual que el fallback de
configuración. El patrón ya existe.

---

### R-20 · Interacción no advertida entre el intervalo y los umbrales

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Categoría** | Usabilidad |
| **Impacto** | Cambiar `refresh_interval_secs` altera la sensibilidad de todas las alertas de I/O y de red, en sentido contrario al intuitivo |
| **Probabilidad** | Media |
| **Ubicación** | `src/config.rs`, `src/app.rs` — tab Configuración |
| **Prioridad** | **P3** |

**Evidencia.** Las métricas de I/O son deltas **por intervalo**, y los umbrales también.
Subir el intervalo de 5 s a 30 s multiplica por seis los deltas observados, haciendo el
sistema **más** sensible.

**Recomendación.** Advertirlo en el tab Configuración junto al campo, o normalizar
internamente los deltas a MB/s y expresar los umbrales por segundo.

---

### R-21 · Los pesos de clasificación son números mágicos

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Categoría** | Legibilidad |
| **Impacto** | Los valores que gobiernan toda la severidad están dispersos sin nombre |
| **Probabilidad** | Baja |
| **Ubicación** | `src/services/rules.rs` — `classify_process` |
| **Prioridad** | **P4** |

**Evidencia.** `saturating_add(35)`, `(18)`, `(28)`, `(14)`, `(40)`, `(20)`, `(24)`, `(12)`
y los cortes `0..=24`, `25..=54` aparecen como literales.

`docs/PLAN_MAESTRO.md` §III ya registra "Constantes para umbrales" como tarea pendiente.

**Recomendación.** Constantes con nombre al inicio del módulo (`W_CPU_CRITICAL`,
`SEV_WARNING_MIN`…). Cambio puramente mecánico.

---

### R-22 · Funciones largas

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Categoría** | Mantenibilidad |
| **Ubicación** | `inspector::collect_snapshot` (~280 líneas), `AnomalyTracker::analyze` (~420 líneas) |
| **Prioridad** | **P4** |

Ambas están bien estructuradas y comentadas por bloques, lo que reduce el problema. La
recomendación es extraer cada bloque de `collect_snapshot` a un método privado, y cada
señal de `analyze` a una función `detect_*`, siguiendo el patrón que ya usan
`detect_respawn` y `detect_repetitive_script`.

---

### R-23 · El paso de verificación del release no comprueba el tamaño

> ✅ **RESUELTO.** El paso comprueba `Length -lt 1024` y aborta con
> `Artefacto vacio o truncado`.


| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Categoría** | Entrega |
| **Impacto** | Un artefacto de 0 bytes se publicaría |
| **Probabilidad** | Baja |
| **Ubicación** | `.github/workflows/release-windows.yml` |
| **Prioridad** | **P3** |

**Evidencia.** El paso comprueba `Test-Path` y **calcula** el tamaño para mostrarlo, pero
no lo compara con nada.

**Recomendación.** Añadir una línea:

```powershell
if ((Get-Item $path).Length -lt 1024) { Write-Error "Artefacto vacio o truncado: $path"; exit 1 }
```

---

### R-24 · Las reglas de firewall no se eliminan al desinstalar

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Categoría** | Higiene |
| **Impacto** | Las reglas `RootCause block <IP>` sobreviven a la desinstalación |
| **Probabilidad** | Baja |
| **Ubicación** | `packaging/windows/RootCause.iss` |
| **Prioridad** | **P4** |

**Recomendación.** Documentarlo en el desinstalador y en el manual, o añadir un comando
`rootcause unblock-ip <IP>` y una limpieza opcional en la desinstalación. El procedimiento
manual está en [14 · E-03](14-troubleshooting.md#e-03--cómo-eliminar-una-regla-de-firewall-creada-por-rootcause).

---

## 4. Riesgos potenciales (requieren validación)

### R-25 · Binario secundario innecesario en la compilación

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Estado** | `REQUIERE VALIDACIÓN` |
| **Ubicación** | `src/bin/rootcause-service.rs` |

Cargo descubre automáticamente los archivos de `src/bin/`, así que
`cargo build --release` produce también `rootcause-service.exe` — un binario que solo
imprime un mensaje y sale con código 1. Los scripts de empaquetado copian archivos por
nombre, así que hoy no llega a ningún paquete, pero copiar todo `target/release/` lo
incluiría.

**Recomendación.** Ponerlo tras una feature (`required-features = ["service"]` en una
sección `[[bin]]`), o mover el archivo fuera de `src/bin/` mientras sea solo documentación.

### R-26 · Fiabilidad de `wpr_is_recording` fuera de inglés y español

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Estado** | `REQUIERE VALIDACIÓN` |
| **Ubicación** | `src/services/windows.rs` |

La detección de grabación activa interpreta el **texto** de `wpr -status`, contemplando
cinco variantes en inglés y español más un código de error. En otro idioma podría reportar
una grabación inexistente.

**Recomendación.** Apoyarse en el código de salida o en el código de error hexadecimal,
que no dependen del idioma.

### R-27 · Enlaces simbólicos dentro de `%TEMP%`

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Estado** | `REQUIERE VALIDACIÓN` |
| **Ubicación** | `src/services/temp_scan.rs` — `clean_user_temp` |

`INFERENCIA`: un enlace simbólico de directorio dentro de `%TEMP%` apuntando fuera podría,
en teoría, hacer que `fs::remove_dir_all` borre fuera del ámbito previsto. Las versiones
recientes de Rust **no siguen** enlaces simbólicos de directorio en Windows para esa
operación, pero **no se verificó** el comportamiento concreto aquí.

**Recomendación.** Comprobar `metadata.is_symlink()` antes de borrar y saltar los enlaces,
o verificar explícitamente el comportamiento con un test.

### R-28 · Robustez del parseo de ETL sin parser XML

| | |
|---|---|
| **Severidad** | 🟢 Baja |
| **Estado** | `REQUIERE VALIDACIÓN` |
| **Ubicación** | `src/services/etl.rs` — `parse_xml_events` |

El XML se procesa línea a línea con búsqueda de subcadenas. Funciona porque `tracerpt`
produce un formato muy regular. Un XML con atributos partidos en varias líneas produciría
un resumen incompleto **sin ningún error visible**.

**Recomendación.** Si el resumen ETL gana peso en el producto, migrar a `quick-xml`. Hoy el
compromiso —una dependencia menos— es defendible.

### R-29 · Reproducibilidad del build

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Estado** | `REQUIERE VALIDACIÓN` |
| **Ubicación** | `rust-toolchain.toml` |

El toolchain se fija como canal `stable`, no como versión concreta. Dos compilaciones
separadas por meses pueden usar compiladores distintos. Para un producto forense donde la
trazabilidad del binario importe, es relevante.

**Recomendación.** Fijar `channel = "1.XX.Y"` y actualizarlo deliberadamente. Combinado con
la firma digital, permitiría afirmar qué produjo exactamente un binario dado.

### R-30 · Clave de IA visible en la línea de comandos del proceso hijo

| | |
|---|---|
| **Severidad** | 🟡 Media |
| **Estado** | Confirmado en el código; explotabilidad `REQUIERE VALIDACIÓN` |
| **Ubicación** | `src/services/ai.rs` — `invoke_openai_compatible` |

El script completo, con la clave, se pasa como argumento `-Command` a `powershell.exe`.
Durante la petición (hasta 25 s) la clave es visible para cualquier proceso del mismo
usuario que consulte `Win32_Process`.

**Recomendación.** Pasar la clave por variable de entorno al proceso hijo, o incluir un
cliente HTTP en Rust. Detalle en [11 · §7.2](11-security.md#72-el-punto-débil-la-clave-en-la-línea-de-comandos-de-un-proceso-hijo).

### R-31 · Ceguera dirigida vía el archivo de configuración

| | |
|---|---|
| **Severidad** | 🟠 Alta |
| **Estado** | Confirmado el vector; el impacto `REQUIERE VALIDACIÓN` |
| **Ubicación** | `rootcause-config.json` + `src/services/resilience.rs` |

Un proceso con la identidad del usuario puede editar la configuración para añadirse a
`trusted_process_names`, apagar `anomaly.enabled` o subir los umbrales. La detección
(`watch_config_integrity`) **avisa pero no impide**, y su huella es FNV-1a, no
criptográfica.

**Recomendación.** Sustituir FNV por SHA-256 para esta comprobación, y considerar mostrar
una alerta persistente —no solo una nota— cuando la configuración cambie durante la
ejecución.

---

## 5. Decisiones abiertas del autor

Registradas por el propio repositorio en `docs/PLAN_MAESTRO.md`, verificadas como aún
pendientes en el commit analizado:

| Decisión | Ubicación | Estado | Bloquea |
|---|---|---|---|
| `meta::EMAIL` está vacío | `src/meta.rs`, con `TODO` | Pendiente | Distribución pública |
| `meta::GITLAB` sin confirmar | `src/meta.rs`, con `TODO` | Pendiente | Distribución pública |
| ¿Migrar de SQLite a JSON? | — | Pendiente | Ahorraría ~1 MB; ver [07 · §12](07-database.md#12-alternativa-evaluada-json-en-lugar-de-sqlite) |
| Firma digital | — | Pendiente | Elimina la advertencia de SmartScreen. Objetivo de la versión 1.0 |
| Publicación real en Scoop/Winget/Chocolatey | Manifests listos, dos con hash de marcador | Pendiente | Instalación por gestor de paquetes |
| Nombre definitivo del producto | `docs/NOMBRES_PRODUCTO.md` | Pendiente | Publicación formal |

## 6. Deuda ya resuelta

Para constancia: varias tareas que `docs/PLAN_MAESTRO.md` §III lista como pendientes
**ya están resueltas** en el commit analizado. Conviene actualizarlo para no invertir
esfuerzo dos veces.

| Tarea registrada como pendiente | Estado verificado |
|---|---|
| "Consolidar `is_public_ip()` duplicada en `network.rs` + `etl.rs`" | ✅ **Resuelta.** `etl.rs` importa y reutiliza `network::is_public_ip` |
| "Fix `.expect(\"regex válida\")` en `etl.rs:372` → `OnceLock`" | ✅ **Resuelta.** `public_ipv4_regex` usa `OnceLock` |
| "Limpiar baselines I/O de PIDs muertos" | ✅ **Resuelta.** `retain` en `collect_snapshot` y en los tres mapas de `AnomalyTracker` |
| "Retención en SQLite (últimas 1 000 filas)" | ✅ **Resuelta.** `trim_snapshots` y `trim_incidents` |
| "Solo 1 test unitario" | ✅ **Superada.** Hay 26 (aunque persiste el hueco de distribución, R-05) |
| "Sin configuración de umbrales por el usuario" | ✅ **Resuelta.** Editables en el tab Configuración |
| "No monitorea entradas de autostart/registro" | ✅ **Resuelta** desde la versión 0.11 |

## 7. Plan de acción sugerido

| Fase | Contenido | Esfuerzo |
|---|---|---|
| **P1 — ahora** | R-01 (escapado del toast) · R-02 (fallo silencioso de baseline) · R-03 (`cargo audit` en CI) | ~1 día |
| **P2 — próxima versión** | R-04 (logs) · R-05 (tests críticos) · R-06 (dividir `app.rs`) · R-11 (timeout) · R-15 (aviso al resembrar) · R-17 (coherencia de versión) | ~1 semana |
| **P3 — cuando toque** | R-07 · R-08 · R-12 · R-13 · R-14 · R-16 · R-19 · R-20 · R-23 · R-26 · R-27 | ~1 semana |
| **P4 — opcional** | R-09 · R-10 · R-18 · R-21 · R-22 · R-24 · R-25 | ~2 días |

### 7.1 Recomendación de secuencia

Las tres tareas de **P1 suman menos de un día** y cierran los dos hallazgos críticos más
una brecha de cadena de suministro. Son el mejor punto de partida.

De P2, **R-04 (logs) desbloquea el diagnóstico de todo lo demás**: sin logs, cualquier
problema en el equipo de un usuario es una conjetura. Conviene hacerlo antes que R-06
(dividir `app.rs`), que es más visible pero menos habilitante.

---

[← 14 · Solución de problemas](14-troubleshooting.md) · [Índice](README.md) · [Siguiente: 16 · Glosario →](16-glossary.md)
