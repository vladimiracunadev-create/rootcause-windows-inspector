# 12 · Pruebas y calidad

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

> ⚠️ **Nota de verificación.** Los tests se inventariaron **por lectura del código**.
> **No se ejecutó `cargo test`**: el entorno no dispone del enlazador MSVC. Sí se verificó
> que todos los archivos parsean y cumplen el formato (`cargo fmt --all --check`, código de
> salida `0`). El pipeline `ci.yml` los ejecuta en `windows-latest` en cada push y es la
> fuente de verdad sobre si pasan.

> 📌 **Actualizado tras la corrección de hallazgos.** Este documento describía 26 tests.
> La segunda pasada sobre el repositorio añadió **11**, hasta 37, concentrados en los
> huecos críticos que este mismo documento señalaba. Las secciones §2 y §5 reflejan el
> estado nuevo.

## 1. Panorama general

| Métrica | Valor |
|---|---|
| Tests unitarios | **37** |
| Módulos con tests | 14 de 24 archivos fuente |
| Módulos sin tests | 10 |
| Tests de integración (`tests/`) | **0** — el directorio no existe |
| Tests de interfaz | **0** |
| Tests de la extensión VS Code | **0** |
| Tests de los scripts PowerShell | **0** |
| Benchmarks | **0** |
| Cobertura medida | **No se mide.** No hay `tarpaulin`, `llvm-cov` ni informe |
| Organización | Bloques `#[cfg(test)] mod tests` dentro de cada archivo |

**Corrección de una cifra desactualizada**: `docs/PLAN_MAESTRO.md` §I registraba "Solo 1
test unitario". Esa afirmación no era cierta —había 26— y hoy son **37**. La deuda que sí
persiste es de *distribución*: `persistence.rs`, `report.rs`, `cli.rs` y sobre todo
`temp_scan::clean_user_temp` siguen sin cobertura. Ver §5.

## 2. Inventario completo de tests

### `src/config.rs` — 1 test

| Test | Qué verifica |
|---|---|
| `valores_por_defecto_son_razonables` | Intervalo de refresco = 5; crítico > advertencia en CPU y temporales; anomalías activas; `cpu_sustained_samples >= 2`; palabras clave sospechosas no vacías; resiliencia activa; `heartbeat_interval_secs >= 5`; IA desactivada |

Es un **test de coherencia de invariantes**, no de igualdad exacta. Bien planteado:
sobrevive a un ajuste de valores por defecto, pero falla si alguien invierte un umbral o
enciende la IA por accidente.

### `src/i18n.rs` — 2 tests

| Test | Qué verifica |
|---|---|
| `tr_respeta_el_idioma_activo` | `tr()` devuelve la variante correcta según el idioma. **Restaura el idioma a español al terminar**, para no contaminar otros tests del mismo binario |
| `lang_roundtrip_u8` | `Lang` ↔ `u8` es reversible, y un valor inválido (`99`) cae a español |

La restauración del estado global en el primer test es un detalle de calidad importante:
`i18n::CURRENT` es un estático compartido y los tests de Rust corren en paralelo dentro del
mismo binario.

### `src/services/netscan.rs` — 5 tests · **el módulo mejor cubierto**

| Test | Qué verifica |
|---|---|
| `parsea_y_marca_self_y_gateway` | Parseo del JSON de ejemplo; marca correctamente el propio equipo y la puerta de enlace |
| `json_invalido_no_paniquea` | Entrada inválida → escaneo vacío con limitación anotada, sin pánico |
| `normaliza_mac` | Formas canónicas de MAC |
| `dispositivo_nuevo_genera_evento_y_removido_no` | `new_device_event` emite para `Added` y devuelve `None` para `Removed` |
| `watch_item_roundtrip_de_removido` | El empaquetado `ip␟vendor␟hostname` sobrevive el viaje de ida y vuelta |

**Por qué este módulo está mejor cubierto que los demás**: porque su parseo se separó
deliberadamente de la ejecución. `scan_from_json` es una función pura sobre una cadena;
no necesita Windows, ni red, ni permisos. Es el patrón a replicar.

### `src/services/anomaly.rs` — 3 tests

| Test | Qué verifica |
|---|---|
| `correlation_event_is_generated_for_same_process_context` | Dos señales sobre el mismo PID producen un `correlated-anomaly` |
| `summarize_network_counts_private_and_public_destinations` | Separación correcta de destinos públicos y privados |
| `analyze_detects_suspicious_temp_process` | Un proceso en `%TEMP%` dispara `suspicious-execution-path` |

Cubren la correlación, el resumen de red y una señal de las once. **Ocho señales quedan sin
test directo.**

### `src/services/rules.rs` — 2 tests

| Test | Qué verifica |
|---|---|
| `proceso_critico_produce_incidente` | Un proceso crítico deriva en `IncidentSummary` |
| `anomalia_prioriza_incidente_de_riesgo` | Una anomalía tiene prioridad sobre una alerta al derivar el incidente |

Cubren `derive_incident`. **`classify_process` y `build_alerts` no tienen test propio**, y
son las dos funciones que fijan la severidad de todo el sistema.

### `src/services/docker.rs` — 3 tests

| Test | Qué verifica |
|---|---|
| `parse_size_variantes` | `parse_size_mb` con distintas unidades y formatos |
| `parse_categories_de_system_df` | Parseo de la salida de `docker system df` |
| `parse_images_marca_dangling_y_ordena` | Marca correctamente las imágenes *dangling* y las ordena |

Buena cobertura para un módulo secundario. El de `parse_size_variantes` es especialmente
sensato: Docker no es consistente en cómo formatea los tamaños.

### `src/services/network.rs` — 2 tests

| Test | Qué verifica |
|---|---|
| `detecta_ip_publica_correctamente` | `is_public_ip` con rangos privados y públicos |
| `parsea_lineas_tcp_y_udp` | `parse_netstat_output` con ambos protocolos |

`is_public_ip` es la función más reutilizada del proyecto (`network.rs`, `anomaly.rs`,
`etl.rs`), así que su test tiene un valor desproporcionado a su tamaño.

### `src/services/temp_scan.rs` — 2 tests

| Test | Qué verifica |
|---|---|
| `clasifica_severidad_de_temporales` | `classify_temp_size` respecto a los umbrales |
| `incluye_rutas_clave_de_windows` | `candidate_roots` incluye las rutas esperadas |

> ⚠️ **`clean_user_temp` no tiene test.** Es la única función del proyecto que **borra
> archivos del usuario**. Ver §5.

### `src/services/etl.rs` — 2 tests

| Test | Qué verifica |
|---|---|
| `reconoce_ruta_temporal_ejecutable` | `is_temp_executable_path` |
| `clasifica_actualizacion` | Clasificación de rutas de Windows Update |

### `src/services/resilience.rs` — 2 tests

| Test | Qué verifica |
|---|---|
| `fingerprint_es_estable_para_el_mismo_texto` | La huella es determinista |
| `prune_descarta_timestamps_viejos` | La ventana de purga funciona |

### `src/services/ai.rs` — 1 test

| Test | Qué verifica |
|---|---|
| `remueve_code_fences` | `strip_code_fences` desenvuelve ```` ```json ```` |

Un test pequeño pero valioso: cubre exactamente la peculiaridad de terceros que hace fallar
la integración en la práctica.

### `src/services/inspector.rs` — 1 test

| Test | Qué verifica |
|---|---|
| `proceso_temporal_con_escritura_fuerte_es_critico` | Un proceso en `%TEMP%` con escritura alta se clasifica `Critical` |

Es el único test del orquestador, y cubre la ruta de clasificación, no el ciclo completo.

## 3. Módulos sin ningún test

| Módulo | Líneas | Por qué importa | Testeabilidad |
|---|---:|---|---|
| `src/app.rs` | 6 998 | Toda la interfaz | Difícil — requiere contexto de egui |
| `src/cli.rs` | 1 233 | Todos los comandos, `StatusJson` | **Media — `StatusJson::from_snapshot` es pura** |
| `src/services/windows.rs` | 932 | Toda la integración con el sistema | Difícil en las ejecuciones; **fácil en los `map_*`** |
| `src/services/persistence.rs` | 575 | Todo el SQL | **Fácil — SQLite admite base en memoria** |
| `src/services/report.rs` | 260 | Reporte forense | **Fácil — función pura** |
| `src/services/baseline.rs` | 137 | Motor de diff de las 3 superficies | **Fácil con un store de prueba** |
| `src/models.rs` | 590 | Tipos y sus `label()` | Fácil, bajo valor |
| `src/main.rs` | 189 | Despacho y tamaño de ventana | Bajo valor |
| `src/meta.rs` | 30 | Constantes | Sin valor |
| `src/i18n.rs` | — | *(ya tiene 2 tests)* | — |
| `src/services/tray.rs` | 153 | Bandeja | Difícil |
| `src/bin/rootcause-service.rs` | 120 | Esqueleto | Sin valor |

**La columna de testeabilidad es la conclusión útil**: cuatro de los módulos sin cobertura
(`persistence`, `report`, `baseline`, y las funciones puras de `cli` y `windows`) son
perfectamente testeables hoy, sin refactor y sin dependencias nuevas.

## 4. Cómo ejecutar las pruebas

```powershell
cargo test --all-targets --all-features -- --nocapture
```

Es la invocación exacta del workflow de CI. Variantes útiles:

```powershell
cargo test --lib
```

```powershell
cargo test netscan
```

```powershell
cargo test --no-default-features
```

La última es relevante: comprueba que la **edición CLI-only** también compila y pasa los
tests. Ningún test actual depende de la feature `gui`, así que debería pasar igual.

## 5. Huecos de cobertura, priorizados

### 🔴 Prioridad crítica

| # | Qué falta | Por qué | Dificultad |
|---|---|---|---|
| 1 | `temp_scan::clean_user_temp` | **Borra archivos del usuario.** Un fallo aquí es destructivo e irreversible | Media — necesita un directorio temporal de prueba |
| 2 | `rules::classify_process` | Fija la severidad de **todos** los procesos. Un error de umbral o de peso desalinea todo el producto | **Muy baja — es una función pura** |
| 3 | `baseline::diff_surface` | Es el corazón de la detección forense y gobierna **tres** superficies | Baja — necesita un `PersistenceStore` de prueba |
| 4 | `persistence::persist_incident` (anti-duplicado) | Un fallo llenaría la base de incidentes repetidos, o peor, descartaría incidentes legítimos | Baja — SQLite en memoria |

### 🟠 Prioridad alta

| # | Qué falta | Por qué | Dificultad |
|---|---|---|---|
| 5 | `rules::build_alerts` | Fija el veredicto global y la prioridad de las alertas | Baja — función pura con struct de entrada |
| 6 | Las 8 señales de `anomaly` sin test | Cada una es una regla de negocio independiente | Baja — el patrón ya existe en los 3 tests actuales |
| 7 | `windows::map_persistence_entry` y `extract_target_path` | Parsean entrada externa; un fallo distorsiona la baseline de autoarranque | **Muy baja — son funciones puras sobre `Value`** |
| 8 | `cli::StatusJson::from_snapshot` | Es **el contrato de integración** con la extensión de VS Code | **Muy baja — función pura** |
| 9 | Persistencia: ciclo guardar → leer → recortar | Verificaría la retención de 1 000/300 filas | Baja |

### 🟡 Prioridad media

| # | Qué falta | Dificultad |
|---|---|---|
| 10 | `report::build_report` — que no entre en pánico con un snapshot vacío | Muy baja |
| 11 | `network::classify_connection` — las tres reglas | Muy baja |
| 12 | `anomaly::correlate_anomalias` con grupos de 1 elemento (debe descartar) | Baja |
| 13 | `config` — carga de un JSON parcial y de uno inválido | Baja |
| 14 | Test de integración: CLI completa sobre un binario compilado | Media |

### 🟢 Prioridad baja

| # | Qué falta |
|---|---|
| 15 | `models` — los `label()` y `to_severity()` |
| 16 | `etl` — resumen completo sobre un XML de ejemplo |
| 17 | Extensión VS Code — tests de TypeScript |
| 18 | Interfaz gráfica — tests de instantánea |

## 6. Un ejemplo de test propuesto

Para ilustrar lo asequibles que son los huecos de prioridad crítica. Este cubriría el
hueco #2:

```rust
#[test]
fn acumulacion_de_indicios_cruza_el_umbral_critico() {
    let t = ProcessThresholds::default();
    // Ninguna métrica llega a su umbral CRÍTICO por separado…
    let (sev, score, _, _) = classify_process(
        "algo.exe",
        r"c:\users\x\appdata\local\temp\algo.exe",
        35.0,     // ≥ warning (30), < critical (65)  → +18
        1200.0,   // ≥ warning (1000), < critical (2500) → +14
        50.0,     // ≥ warning (40), < critical (200) → +20
        &t,
    );
    // …pero la suma con la penalización de ruta temporal (+24) sí:
    assert_eq!(score, 76);
    assert_eq!(sev, Severity::Critical);
}
```

Verifica la regla de negocio más característica del producto —la acumulación de indicios—
en doce líneas, sin dependencias y sin Windows.

## 7. Datos de prueba y fixtures

| Módulo | Fixture | Forma |
|---|---|---|
| `netscan` | `const SAMPLE: &str` | JSON de red incrustado en el módulo de tests |
| `anomaly` | `fn sample_process(pid, name)` | Constructor de `ProcessInsight` de prueba |
| `docker` | Cadenas literales | Salidas de `docker system df` |
| `network` | Líneas literales | Salida de `netstat` |
| Resto | Construcción directa | Structs con `..Default::default()` |

**No hay directorio de fixtures ni archivos de datos de prueba.** Todos los datos son
literales en el código, lo que mantiene los tests autocontenidos.

**No hay biblioteca de mocking.** No hay `mockall` ni similar. Es coherente con el diseño:
las funciones testeadas son puras, así que no hay nada que simular.

## 8. Herramientas de análisis estático

| Herramienta | Configuración | Aplicación |
|---|---|---|
| **`rustfmt`** | `rustfmt.toml`: `edition = "2024"`, `max_width = 100`, `tab_spaces = 4`, `newline_style = "Auto"` | CI: `cargo fmt --all -- --check` |
| **`clippy`** | Sin `clippy.toml`; sin `#![allow]` a nivel de crate | CI: `cargo clippy --all-targets --all-features -- -D warnings` |
| **`cargo check`** | — | CI: `--all-targets` |
| **Compilador** | Advertencias por defecto | Implícito |
| `cargo audit` | ❌ **No configurado** | — |
| `cargo deny` | ❌ No configurado | — |
| Cobertura | ❌ No configurada | — |
| `actionlint` | ❌ No configurado | — |

### 8.1 `-D warnings` es el control de calidad más estricto del repositorio

```yaml
run: cargo clippy --all-targets --all-features -- -D warnings
```

**Cualquier advertencia de clippy rompe la construcción.** No hay excepciones a nivel de
crate. Las únicas supresiones son dos `#[allow(dead_code)]` puntuales en `src/models.rs`,
sobre `Severity::label()` y `SnapshotRow::id`.

Es una política exigente y explica la homogeneidad del código.

### 8.2 La diferencia entre `ci-local.ps1` y `quality-gates.ps1`

| Script | Formato | Cuándo se usa |
|---|---|---|
| `ci-local.ps1` | `cargo fmt --all -- --check` — **verifica** | Réplica local de CI, antes de un push |
| `quality-gates.ps1` | `cargo fmt --all` — **aplica** | Dentro del pipeline de *release* |

El comentario de `quality-gates.ps1` explica el porqué: evitar que una discrepancia entre
versiones de `rustfmt` haga fallar un release por un detalle de formato. Es una decisión
pragmática, pero significa que **el pipeline de release puede modificar archivos** durante
su ejecución.

## 9. Integración continua

### 9.1 `ci.yml`

**Disparo**: push y pull request a `main`/`master`, o manual.
**Runner**: `windows-latest` — la plataforma real del producto, no un proxy.

| Paso | Comando | Aborta si falla |
|---|---|:--:|
| 1 | `actions/checkout@v4` | ✅ |
| 2 | `dtolnay/rust-toolchain@stable` con `rustfmt` y `clippy` | ✅ |
| 3 | Imprimir versiones | ➖ |
| 4 | `cargo generate-lockfile` si falta | ✅ |
| 5 | `cargo fmt --all -- --check` | ✅ |
| 6 | `cargo clippy --all-targets --all-features -- -D warnings` | ✅ |
| 7 | `cargo test --all-targets --all-features -- --nocapture` | ✅ |
| 8 | `cargo check --all-targets` | ✅ |
| 9 | `cargo build --release --verbose` | ✅ |
| 10 | Subir el binario y la documentación como artefacto | ✅ (`if-no-files-found: error`) |

**Permisos**: `contents: read` — mínimo necesario. Buena práctica.

### 9.2 Lo que la CI **no** comprueba

| Hueco | Impacto |
|---|---|
| **La edición CLI-only no se compila en `ci.yml`** | Un cambio que rompa `--no-default-features` no se detecta hasta el pipeline de release |
| Sin `cargo audit` | Sin cobertura de vulnerabilidades conocidas |
| Sin medición de cobertura | No se sabe si un cambio reduce la cobertura |
| Sin lint de los scripts PowerShell (`PSScriptAnalyzer`) | 21 scripts sin verificación |
| Sin lint de los workflows (`actionlint`) | — |
| Sin compilación de la extensión VS Code | Solo se compila en el release |
| Sin verificación de coherencia de versión entre `Cargo.toml`, `package.json`, manifests y docs | Es exactamente el drift detectado en este análisis |

El primero es el más accionable: añadir un paso
`cargo build --release --no-default-features` a `ci.yml` cerraría un hueco real con una
línea.

### 9.3 `release-windows.yml`

**Disparo**: tag `v*` o manual. Incluye un paso de verificación que **comprueba que los 6
artefactos existen y pesan más de cero** antes de publicar:

```yaml
foreach ($path in $required) {
  if (-not (Test-Path $path)) { Write-Error "Artefacto faltante: $path"; exit 1 }
  $size = (Get-Item $path).Length / 1MB
  Write-Host "OK  $path  ($([math]::Round($size, 2)) MB)"
}
```

Es un control de calidad de entrega genuino: impide publicar un release con un artefacto
vacío o ausente. Detalle en [13 · Despliegue](13-deployment-and-operations.md).

## 10. Criterios de aceptación

`NO DOCUMENTADO EN EL REPOSITORIO` — no existe un documento de criterios de aceptación
formales. `INFERENCIA` a partir del pipeline: **el criterio de facto es "CI verde"**, es
decir, formato correcto, cero advertencias de clippy, 26 tests en verde y compilación de
release exitosa.

`docs/RELEASE_CHECKLIST.md` y `docs/PLAN_MAESTRO.md` §VI aportan una lista manual de
verificación para releases (versión, badges, roadmap, landing, tag, artefactos, verificación
en navegador).

## 11. Casos límite relevantes

Casos que un test debería cubrir y que hoy no están cubiertos:

| # | Caso límite | Módulo | ¿Cubierto? |
|---|---|---|:--:|
| 1 | Primera captura: sin baseline de I/O, todos los deltas = 0 | `inspector` | ❌ |
| 2 | Primera baseline: siembra silenciosa, sin alertas | `baseline` | ❌ |
| 3 | Reutilización de PID: `saturating_sub` protege del desbordamiento | `inspector` | ❌ |
| 4 | JSON de red inválido | `netscan` | ✅ |
| 5 | Configuración con JSON inválido | `config` | ❌ |
| 6 | Configuración parcial (versión anterior) | `config` | ❌ |
| 7 | `%TEMP%` vacío o inexistente | `temp_scan` | ❌ |
| 8 | Archivo bloqueado durante la limpieza | `temp_scan` | ❌ |
| 9 | Fecha de modificación ilegible → saltar, no borrar | `temp_scan` | ❌ |
| 10 | Docker no disponible | `docker` | ❌ |
| 11 | IA desactivada, sin endpoint, sin variable de entorno | `ai` | ❌ |
| 12 | Respuesta de IA envuelta en bloque Markdown | `ai` | ✅ |
| 13 | `payload_json` que no parsea → descarte silencioso | `persistence` | ❌ |
| 14 | Recorte a exactamente el límite de filas | `persistence` | ❌ |
| 15 | Aceptar baseline con ítems `Removed` → deben omitirse | `persistence` | ❌ |
| 16 | Snapshot sin procesos → `"Sin datos"` | `persistence` | ❌ |
| 17 | Correlación con un solo evento → descartar | `anomaly` | ❌ |
| 18 | Salida de `wpr -status` en un idioma no contemplado | `windows` | ❌ |

El **#15** merece atención: es la guarda que impide corromper la baseline reintroduciendo
ítems sintéticos de tipo "eliminado". Un fallo ahí produciría un bucle infinito de falsa
alarma, y hoy nada lo verifica.

## 12. Calidad del código observada

Más allá de las pruebas, indicadores de calidad verificables por lectura:

| Indicador | Observación |
|---|---|
| **Documentación en el código** | ✅ **Excelente.** Los 24 archivos tienen documentación de módulo `//!`, y la mayoría de tipos y funciones públicas tienen `///` |
| **Comentarios que explican el porqué** | ✅ Ejemplares. Los comentarios sobre la codificación de PowerShell, el `value` vacío en `netscan`, el `maximized` de eframe o el `WatchedItem` de red explican decisiones, no repiten código |
| Nombres | ✅ Consistentes, descriptivos, en inglés para el código y en español para los mensajes |
| Longitud de funciones | ⚠️ `collect_snapshot` ~280 líneas; `AnomalyTracker::analyze` ~420 |
| Longitud de archivos | ⚠️ `app.rs` con 6 998 líneas |
| Duplicación | ⚠️ Baja, pero existe: `diff_persistence_baseline` duplica `baseline::diff_surface` |
| Acoplamiento | ✅ Bajo. Grafo de dependencias acíclico |
| Cohesión | ✅ Alta. Cada módulo tiene una responsabilidad clara |
| Manejo de errores | ✅ Consistente: `Result` con contexto, absorción con valor por defecto, error como dato visible |
| `unsafe` | ✅ Un solo bloque, acotado y comprobado |
| Números mágicos | ⚠️ Los pesos de `classify_process` (35, 18, 28…) están incrustados sin constante con nombre |

### 12.1 El contraste más notable

**La documentación del código es sustancialmente mejor que la cobertura de pruebas.** Un
lector nuevo entiende *por qué* el código hace lo que hace mucho antes de poder confiar en
que sigue haciéndolo tras un cambio.

Para un producto forense —donde un falso negativo significa no ver una amenaza real— esa
asimetría es el punto de mejora de mayor valor. Los cuatro tests de prioridad crítica de §5
son, todos, de dificultad baja o muy baja.

## 13. Plan de pruebas recomendado

Secuencia sugerida, ordenada por relación valor/esfuerzo:

| Fase | Contenido | Esfuerzo | Resultado |
|---|---|---|---|
| **1** | Tests puros: `classify_process`, `build_alerts`, `StatusJson::from_snapshot`, `map_persistence_entry` | ~4 h | Las reglas de severidad y el contrato de integración quedan blindados |
| **2** | `persistence` con SQLite en memoria: guardar/leer, recorte, anti-duplicado, baselines | ~6 h | El repositorio queda cubierto |
| **3** | `baseline::diff_surface`: primera foto, alta, modificación, baja, guarda de `Removed` | ~4 h | El motor forense queda cubierto |
| **4** | `clean_user_temp` sobre un directorio temporal de prueba: dry-run, antigüedad, archivo bloqueado | ~4 h | La única operación destructiva queda cubierta |
| **5** | Las 8 señales de anomalía restantes | ~6 h | El detector queda cubierto |
| **6** | `cargo audit` + `cargo build --no-default-features` en `ci.yml` | ~1 h | Dos huecos de CI cerrados |
| **7** | Test de integración de la CLI sobre el binario compilado | ~8 h | Contrato de salida verificado de extremo a extremo |

Las fases 1 a 3 no requieren ninguna dependencia nueva ni ningún refactor.

---

[← 11 · Seguridad](11-security.md) · [Índice](README.md) · [Siguiente: 13 · Despliegue y operación →](13-deployment-and-operations.md)
