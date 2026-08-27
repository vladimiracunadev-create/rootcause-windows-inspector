# 04 · Mapa completo del código

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Cómo leer este documento

Cada elemento se describe con: **ubicación**, **responsabilidad**, **dependencias**,
**quién lo usa**, **flujo en el que participa**, **importancia** y **estado aparente**.

Escala de importancia:

| Nivel | Significado |
|---|---|
| 🔴 **Crítico** | Si se rompe, el producto no funciona |
| 🟠 **Alto** | Si se rompe, se pierde una capacidad principal |
| 🟡 **Medio** | Si se rompe, se degrada una función secundaria |
| 🟢 **Bajo** | Auxiliar, cosmético o de conveniencia |

Estado aparente:

| Estado | Criterio aplicado |
|---|---|
| **Activo** | Se invoca desde el flujo principal en el commit analizado |
| **Legado** | Existe pero ya no participa del flujo vigente |
| **Duplicado** | Otro elemento cubre la misma responsabilidad |
| **Experimental** | Documentado como esqueleto o pendiente por el propio código |
| **No determinado** | No se pudo establecer con el análisis estático |

## 2. Árbol de directorios

```text
rootcause-windows-inspector/
├── .github/
│   └── workflows/                 3 workflows de GitHub Actions
├── assets/                        Icono del producto (.ico, .svg, .png)
├── build/                         Salida de empaquetado (ignorada por git salvo release histórico)
├── distribution/demo/             Textos de la distribución demo
├── docs/                          36 documentos de producto + requirements/ + images/
│   └── system-documentation/      ESTA documentación (20 docs + assets/ + pdf/)
├── landing/                       Página del producto (GitHub Pages)
├── packaging/
│   ├── chocolatey/                nuspec + script de instalación
│   ├── distribution/scoop/        Manifest Scoop
│   ├── distribution/winget/       Manifest Winget
│   ├── powershell/                RootCause.psm1 (9 cmdlets)
│   └── windows/                   Inno Setup (.iss) principal y demo
├── scripts/                       21 scripts de verificación, build, empaquetado y ETL
├── src/                           Código fuente Rust (17 535 líneas)
│   ├── bin/                       Binario secundario (esqueleto de servicio)
│   └── services/                  16 módulos de servicio
├── vscode-extension/              Extensión VS Code (TypeScript)
├── build.rs                       Script de build: icono y metadatos del .exe
├── Cargo.toml / Cargo.lock        Manifiesto y 317 paquetes fijados
├── rust-toolchain.toml            Toolchain estable + rustfmt + clippy
├── rustfmt.toml                   edition 2024, max_width 100
├── run_check.ps1 / run_fmt.ps1    Atajos locales con rutas absolutas del autor
├── README.md · LICENSE · SECURITY.md
└── check_out.txt                  Salida capturada de un cargo check (artefacto de trabajo)
```

## 3. Inventario de archivos fuente

| Archivo | Líneas | Capa | Importancia | Estado |
|---|---:|---|:--:|---|
| `src/app.rs` | 6 998 | Presentación | 🔴 | Activo |
| `src/cli.rs` | 1 233 | Presentación | 🔴 | Activo |
| `src/services/anomaly.rs` | 1 246 | Dominio | 🔴 | Activo |
| `src/services/inspector.rs` | 1 217 | Orquestación | 🔴 | Activo |
| `src/services/windows.rs` | 932 | Recolección | 🔴 | Activo |
| `src/services/rules.rs` | 622 | Dominio | 🔴 | Activo |
| `src/config.rs` | 642 | Transversal | 🟠 | Activo |
| `src/models.rs` | 590 | Transversal | 🔴 | Activo |
| `src/services/etl.rs` | 571 | Recolección | 🟡 | Activo |
| `src/services/persistence.rs` | 575 | Persistencia | 🔴 | Activo |
| `src/services/netscan.rs` | 458 | Recolección | 🟠 | Activo |
| `src/services/resilience.rs` | 383 | Dominio | 🟡 | Activo |
| `src/services/docker.rs` | 344 | Recolección | 🟢 | Activo |
| `src/services/temp_scan.rs` | 280 | Recolección | 🟠 | Activo |
| `src/services/report.rs` | 260 | Salida | 🟡 | Activo |
| `src/services/network.rs` | 232 | Recolección | 🟠 | Activo |
| `src/main.rs` | 189 | Arranque | 🔴 | Activo |
| `src/services/ai.rs` | 197 | Salida | 🟢 | Activo (opt-in) |
| `src/services/tray.rs` | 153 | Presentación | 🟢 | Activo (feature `gui`) |
| `src/services/baseline.rs` | 137 | Dominio | 🟠 | Activo |
| `src/bin/rootcause-service.rs` | 120 | — | 🟢 | **Experimental** |
| `src/i18n.rs` | 107 | Transversal | 🟡 | Activo |
| `src/meta.rs` | 30 | Transversal | 🟢 | Activo |
| `src/services/mod.rs` | 19 | Transversal | 🔴 | Activo |
| **Total** | **17 535** | | | |

## 4. Módulos raíz

### 4.1 `src/main.rs`

- **Responsabilidad**: punto de entrada. Decide entre modo GUI y modo CLI, construye la
  ventana y su icono, y calcula el tamaño inicial adaptado al monitor.
- **Dependencias**: `app` (solo con feature `gui`), `cli`, `config`, `i18n`, `meta`,
  `models`, `services`; `eframe`/`egui` bajo feature; APIs de Windows por FFI.
- **Usado por**: el sistema operativo.
- **Flujo**: primer eslabón de todo.
- **Elementos**:

| Símbolo | Responsabilidad | Notas |
|---|---|---|
| `main()` | Despacha: si `args.len() > 1 && args[1] != "--gui"` → CLI; si no → GUI | En la edición CLI-only sin argumentos, muestra la ayuda |
| `launch_gui()` | Configura `NativeOptions` y arranca `eframe::run_native` | Solo con feature `gui` |
| `work_area_points()` | Área de trabajo del monitor primario en puntos lógicos | Declara `SystemParametersInfoW` y `GetDpiForSystem` con `unsafe extern "system"`. Tiene versión de respaldo para no-Windows |
| `rootcause_icon()` | Dibuja el icono de la app (radar concéntrico) píxel a píxel | Evita depender de un decodificador de imágenes |

### 4.2 `src/models.rs`

- **Responsabilidad**: los 31 tipos de dominio compartidos. Todos derivan `Serialize`
  y/o `Deserialize` para atravesar UI, JSON, SQLite y reportes sin conversiones.
- **Dependencias**: `serde`, `chrono`. **No depende de ningún módulo del proyecto.**
- **Usado por**: todas las capas.
- **Importancia**: 🔴 — es el contrato del sistema.

**Enumeraciones**

| Tipo | Variantes | Uso |
|---|---|---|
| `Severity` | `Healthy`, `Warning`, `Critical` | Semáforo general; ordenable (`Ord`) para priorizar |
| `RiskLevel` | `Low`, `Medium`, `High`, `Critical` | Escala del módulo de anomalías; convierte a `Severity` con `to_severity()` |
| `AgentStatus` | `Healthy`, `Degraded`, `Recovered` | Salud del propio agente |
| `PersistenceChange` | `Unchanged`, `Added`, `Modified`, `Removed` | Resultado del diff contra baseline; serializa en minúsculas |

**Estructuras agrupadas por dominio**

| Dominio | Tipos |
|---|---|
| Estado global | `SystemOverview`, `SystemSnapshot`, `HardwareInfo`, `Alert` |
| Procesos | `ProcessInsight` |
| Temporales | `TempEntry`, `TempOverview`, `TempCleanResult` |
| Red | `ConnectionInsight`, `NetworkDevice`, `NetworkScan` |
| Sistema | `EventRecord`, `ServiceState` |
| Persistencia vigilada | `PersistenceEntry`, `WatchedItem` |
| Anomalías e incidentes | `AnomalyEvent`, `IncidentSummary`, `IncidentEvidence`, `AiIncidentAdvice` |
| Historial y auditoría | `SnapshotRow`, `AuditRecord` |
| Salud del agente | `AgentHealth` |
| Precisión ETW | `PrecisionStatus`, `TraceAnalysisSummary`, `TraceFinding`, `TraceProcessSummary`, `TracePathSummary` |

> `SystemSnapshot` es el tipo central: agrega a casi todos los demás y es lo que se
> serializa al exportar, lo que consume la UI y lo que alimenta el reporte.

### 4.3 `src/config.rs`

- **Responsabilidad**: definir la configuración operativa, cargarla con tolerancia a
  fallos y guardarla.
- **Dependencias**: `serde`, `serde_json`, `dirs`, `i18n::Lang`.
- **Usado por**: `inspector.rs`, `app.rs`, `cli.rs`, `rules.rs`, `anomaly.rs`.
- **Estructura**: 9 secciones anidadas bajo `RootCauseConfig` (`collection`, `thresholds`,
  `anomaly`, `alerting`, `remediation`, `resilience`, `ai`, `ui`) y 37 funciones
  `default_*` que alimentan `#[serde(default = "...")]`.
- **Patrón clave**: cada campo tiene `#[serde(default)]`, de modo que **un archivo de
  configuración parcial o de una versión anterior sigue cargando**; los campos ausentes
  toman su valor por defecto sin error.
- **Elementos principales**:

| Símbolo | Responsabilidad |
|---|---|
| `ConfigManager::load_or_default` | Devuelve `(manager, Option<advertencia>)`. Un JSON inválido **no** aborta: se usan defaults y se devuelve el mensaje para mostrarlo como alerta |
| `ConfigManager::write_default_if_missing` | Crea el archivo solo si no existe (`rootcause config init`) |
| `ConfigManager::save_to_path` | Serializa con formato legible y crea el directorio padre |
| `config_path` | Resuelve `%LOCALAPPDATA%\<app>\rootcause-config.json` con dos respaldos |
| `example_config_json` | Serializa la configuración por defecto completa |
| `ThemeMode` | `Dark` (por defecto), `Light`, `Windows` (sigue al sistema) |

### 4.4 `src/i18n.rs`

- **Responsabilidad**: internacionalización ES/EN.
- **Diseño deliberado**: no hay diccionario de claves. La función `tr(es, en)` recibe las
  dos variantes literales en el punto de uso y devuelve una referencia `'static`. El
  módulo lo justifica: es imposible que una clave quede huérfana o mal escrita, y las
  cadenas sin traducir simplemente se quedan en español.
- **Estado global**: `static CURRENT: AtomicU8`. Justificado porque la GUI de egui corre
  en un solo hilo y leerlo cada frame es trivialmente barato.
- **Elementos**: `Lang` (`Es`/`En`), `Lang::code`, `Lang::native_name`, `set_lang`,
  `current_lang`, `tr`.
- **Cobertura**: 2 tests unitarios.

### 4.5 `src/meta.rs`

- **Responsabilidad**: constantes de identidad del producto.
- **Elementos**: `VERSION` (leída de `CARGO_PKG_VERSION`, siempre sincronizada con
  `Cargo.toml`), `DISPLAY_NAME`, `DESCRIPTION`, `AUTHOR`, `EMAIL`, `GITHUB`, `GITLAB`,
  `LICENSE`.
- ⚠️ **Estado**: `EMAIL` está **vacío** y `GITLAB` marcado como pendiente de confirmar,
  ambos con un `TODO` explícito en el código. Bloquean la distribución pública según
  `docs/PLAN_MAESTRO.md`.

### 4.6 `src/cli.rs`

- **Responsabilidad**: interfaz de línea de comandos completa.
- **Dependencias**: `meta`, `models`, `services::docker`, `services::inspector`,
  `services::report`, `serde`.
- **Diseño**: sin librería de parseo de argumentos (no hay `clap`); despacho con `match`
  sobre `args[0]` y helpers propios `has_flag` / `option_value` / `extract_note`.
- **Comandos**:

| Comando | Función | Efecto |
|---|---|---|
| `--help` / `-h` / `help` | `print_help` | Ayuda completa |
| `--version` / `-V` / `version` | inline | Nombre y versión |
| `status [--json]` | `cmd_status` | Estado resumido; con `--json` usa `StatusJson::from_snapshot` |
| `snapshot [--output PATH]` | `cmd_snapshot` | Captura completa en JSON |
| `history [N] [--json]` | `cmd_history` | Últimas N filas del historial |
| `incidents [N] [--json]` | `cmd_incidents` | Últimos incidentes persistidos |
| `export` | `cmd_export` | Exporta la última captura a archivo |
| `wpr start\|stop\|cancel\|analyze` | `cmd_wpr` | Control del modo de precisión |
| `kill <PID>` | `cmd_kill` | Finaliza un proceso |
| `block-ip <IP>` | `cmd_block_ip` | Regla de firewall saliente |
| `stop-service <nombre>` | `cmd_stop_service` | Detiene uno de los 4 servicios permitidos |
| `ai explain-latest [--json]` | `cmd_ai` | Enriquecimiento IA del último incidente |
| `config show\|init [--json]` | `cmd_config` | Configuración efectiva o creación del archivo |
| `autostart [--json] [--accept]` | `cmd_autostart` | Entradas de autoarranque y su baseline |
| `services [--json] [--accept]` | `cmd_services` | Cambios de servicios vs baseline |
| `network [--json] [--deep] [--accept]` | `cmd_network` | Equipos del segmento y red conocida |
| `clean-temp [--yes]` | `cmd_clean_temp` | Simula o ejecuta la limpieza de `%TEMP%` |
| `docker [--json] [--prune-images] [--prune-cache]` | `cmd_docker` | Uso de disco y purgas seguras |
| `report [--output PATH]` | `cmd_report` | Reporte forense en Markdown |

- **Helpers**: `blank_dash`, `trunc_cli`, `print_history_row`, `print_incident`,
  `print_ai_advice`, `print_json<T: Serialize>`, `init_inspector`.
- **Tipo auxiliar**: `StatusJson` — proyección reducida de `SystemSnapshot` pensada para
  integraciones (es la que consume la extensión de VS Code).

### 4.7 `src/app.rs`

- **Responsabilidad**: la interfaz gráfica completa.
- **Importancia**: 🔴 · **Deuda estructural**: 6 998 líneas en un único archivo, el 40 %
  del código del proyecto. El propio `docs/PLAN_MAESTRO.md` lo registra como tarea de
  mantenibilidad pendiente (con una cifra desactualizada de 2 973 líneas).
- **Organización interna** (por bloques de responsabilidad, no por módulos):

| Bloque | Elementos representativos | Qué hace |
|---|---|---|
| Paleta y tema | `Palette`, `pal()`, `set_theme`, `apply_theme`, `system_prefers_dark`, `configure_fonts` | 4 paletas (`DARK`, `LIGHT`, `WIN_DARK`, `WIN_LIGHT`) y tipografía Segoe UI |
| Navegación | `Tab`, `Tab::ALL`, `tab_meta`, `tab_ic`, `sidebar_item`, `sidebar_group`, `nav`, `draw_sidebar` | 12 tabs en barra lateral estilo NavigationView |
| Estado | `RootCauseApp` (33 campos) | Instantánea, filtros, historial, confirmaciones de dos pasos, bandeja |
| Ciclo de vida | `RootCauseApp::new`, `update`, `clear_color` | Implementa `eframe::App` |
| Acciones | `refresh_now`, `export_snapshot`, `generate_report_now`, `maybe_generate_daily_report`, `terminate_process`, `block_remote_ip`, `stop_service`, `accept_persistence_baseline`, `accept_network_baseline`, `run_network_deep`, `execute_temp_clean` | Delegan en `InspectorService` |
| Precisión | `start_precision_capture`, `stop_precision_capture`, `cancel_precision_capture`, `analyze_last_trace`, `apply_precision_result` | Control WPR |
| Dibujo de tabs | `draw_tab_overview`, `draw_tab_processes`, `draw_tab_connections`, `draw_tab_network`, `draw_tab_temp`, `draw_tab_precision`, `draw_tab_services`, `draw_tab_autostart`, `draw_tab_history`, `draw_tab_config`, `draw_tab_manual`, `draw_tab_about` | Una función por sección |
| Docker | `draw_docker_section`, `docker_stat`, `docker_category_bar`, `docker_prune_row`, `DockerPruneKind`, `DockerUiAction` | Subsección del tab Temporales |
| Iconos vectoriales | `draw_ic`, `draw_logo_icon`, `draw_search_icon`, `draw_health_ring`, `draw_sev_icon`, `draw_proc_icon`, `draw_service_icon` | Dibujados a mano para evitar glifos "tofu" ausentes en la fuente |
| Widgets | `pill`, `alert_badge`, `pbar`, `action_btn`, `header_btn`, `table_header`, `sparkline_card`, `overview_card`, `health_score_card`, `mini_process_card`, `anomaly_summary_card`, `section_header`, `tool_chip`, `info_row`, `empty_state`, `loading_screen` | Componentes reutilizables |
| Utilidades | `compute_health_score`, `severity_for_value`, `sev_fg`, `sev_bg`, `trunc`, `matches_filter`, `fmt_size_mb`, `short_time`, `nonempty` | Cálculo y formateo |

- **Atajos de teclado**: `F5` actualizar · `Ctrl+E` exportar · `Ctrl+1…9` primeras nueve
  tabs · `Ctrl+0` Configuración. Manual y Acerca solo por clic.

## 5. Módulos de servicio (`src/services/`)

### 5.1 `mod.rs`
Declara los 16 submódulos. Sin lógica.

### 5.2 `inspector.rs` — el orquestador 🔴

- **Responsabilidad**: motor principal. Inicializa recursos persistentes, ejecuta el ciclo
  de captura, cruza baselines, expone las acciones seguras y audita todo.
- **Dependencias internas**: `ai`, `anomaly`, `baseline`, `etl`, `netscan`, `network`,
  `persistence`, `resilience`, `rules`, `temp_scan`, `windows`, `config`, `models`.
- **Usado por**: `app.rs` y `cli.rs`.
- **Campos de estado**: `system`, `networks`, `process_baselines`, `protected_names`
  (12 procesos), `stoppable_services` (4), `own_pid`, `store`, `config`, `config_path`,
  `config_warning`, `resilience_monitor`, `anomaly_tracker`, y 4 rutas de precisión.
- **API pública**:

| Grupo | Funciones |
|---|---|
| Ciclo de vida | `new`, `Drop::drop` (registra el cierre limpio) |
| Captura | `collect_snapshot`, `get_hardware_info` |
| Configuración | `config`, `config_path`, `save_config`, `write_default_config_if_missing` |
| Historial | `load_history`, `load_incidents`, `latest_incident`, `latest_history_line`, `export_history_backup`, `export_snapshot` |
| Precisión | `precision_status`, `start_precision_capture`, `stop_precision_capture`, `cancel_precision_capture`, `analyze_last_precision_trace` |
| Baselines | `accept_persistence_baseline`, `autostart_entries_with_changes`, `accept_service_baseline`, `service_entries_with_changes`, `accept_network_baseline`, `scan_network` |
| Acciones | `terminate_process`, `block_remote_ip`, `stop_service`, `clean_temp` |
| IA | `explain_latest_incident_with_ai` |

- **Funciones privadas relevantes**: `can_terminate_process`, `diff_persistence_baseline`,
  `detect_persistence_changes`, `detect_service_changes`, `annotate_network_changes`,
  `detect_network_changes`, `load_last_trace_analysis`, `audit_action`.
- **Funciones libres del módulo**: `apply_trace_analysis_to_snapshot`,
  `apply_agent_health_to_snapshot`, `latest_matching_file`,
  `latest_matching_file_recursive`, `os_str_to_string`, `bytes_to_mb`, `bytes_to_gb`.
- **Constantes**: `APP_NAME = "RootCauseInspector"`, `SERVICE_SURFACE` (`SurfaceSpec`),
  `NETWORK_SURFACE_ID = "network-device"`.
- **Tests**: 1 (`proceso_temporal_con_escritura_fuerte_es_critico`).

### 5.3 `windows.rs` — la frontera con el sistema 🔴

- **Responsabilidad**: **único punto** donde se invocan utilidades nativas de Windows.
- **Dependencias**: `std::process::Command`, `serde_json`, `models`.
- **Usado por**: `inspector.rs`, `ai.rs`.
- **Grupos de funciones**:

| Grupo | Funciones | Herramienta subyacente |
|---|---|---|
| Base | `powershell`, `command_exists`, `merge_output` | `powershell.exe`, `where` |
| Recolección | `netstat`, `network_scan_raw`, `recent_system_events`, `relevant_services`, `services_baseline_items`, `persistence_entries`, `batch_process_cmdlines` | `netstat`, `Get-NetNeighbor`, `Get-WinEvent`, `Get-Service`, registro, `Get-ScheduledTask`, CIM |
| Acciones | `terminate_process`, `block_remote_ip`, `stop_service` | `taskkill`, `New-NetFirewallRule`, `Stop-Service` |
| Precisión | `wpr_available`, `wpa_available`, `tracerpt_available`, `wpr_status`, `wpr_is_recording`, `start_wpr_general_profile`, `stop_wpr_capture`, `cancel_wpr_capture`, `export_etl_with_tracerpt` | `wpr.exe`, `tracerpt.exe` |
| Notificación | `show_toast_notification` | API de toast de Windows vía PowerShell |
| Mapeo | `map_event`, `map_service`, `map_service_item`, `map_persistence_entry`, `extract_target_path`, `parse_cmdline_json` | — |
| Validación | `is_valid_firewall_ip` | — |

- **Constante notable**: `NETWORK_SCAN_SCRIPT` — script PowerShell completo incrustado
  como literal, parametrizado sustituyendo el marcador `__DEEP__`.
- **Dos decisiones documentadas en el propio código**:
  1. `powershell()` antepone `[Console]::OutputEncoding = UTF8Encoding` a **cada** script,
     porque Windows PowerShell 5.1 emite en la página de códigos OEM y los acentos salían
     corruptos.
  2. Un código de salida distinto de cero **no** se considera error si hubo salida útil en
     stdout, porque PowerShell devuelve error por incidencias no terminantes aunque el
     pipeline haya producido JSON válido.
- **Tests**: 0 — es la capa menos testeable, por naturaleza.

### 5.4 `rules.rs` — clasificación y correlación 🔴

- **Responsabilidad**: convertir métricas en severidad, alertas priorizadas y un incidente.
- **Sin I/O.** Función pura sobre datos ya recolectados.
- **API**: `classify_process`, `build_alerts`, `derive_incident`, `AlertBuildInputs`.
- **Privadas**: `incident_kind`, `incident_title`, `incident_evidence`, `probable_causes`,
  `recommended_actions`, `dedupe_strings`.
- **Tests**: 2 (`proceso_critico_produce_incidente`, `anomalia_prioriza_incidente_de_riesgo`).

### 5.5 `anomaly.rs` — heurísticas con memoria 🔴

- **Responsabilidad**: detectar comportamiento anómalo usando estado entre muestras.
- **Estado**: `process_history` (rachas por PID), `respawn_history` (por ruta normalizada),
  `script_history` (por firma de script). Los tres se purgan al final de cada análisis.
- **API**: `AnomalyTracker::analyze`, `DetectionInput`, `persistence_change_event`.
- **Detectores privados**: `detect_respawn`, `detect_repetitive_script`.
- **Constructores de evento**: `build_process_event`, `persistence_event`,
  `security_service_event`, `correlate_anomalies`.
- **Predicados**: `path_is_suspicious`, `is_trusted_process`, `is_trusted_path_only`,
  `should_flag_untrusted_process`, `looks_like_script_engine`, `looks_like_script_command`,
  `suspicious_parent_child`, `security_control_score`.
- **Utilidades**: `summarize_network`, `risk_from_score`, `metric_evidence`,
  `normalize_exe_key`, `normalize_script_signature`, `command_line_evidence`, `dedupe`,
  `human_kind`.
- **Tests**: 3.

### 5.6 `baseline.rs` — motor genérico de diff 🟠

- **Responsabilidad**: comparar cualquier superficie vigilada contra su "estado bueno
  conocido" y clasificar cada ítem.
- **API**: `SurfaceSpec` (política textual de la superficie), `diff_surface`,
  `surface_change_event`.
- **Contrato clave**: si la baseline está vacía, la siembra y devuelve `false` (primera
  foto, sin alarmas). Si existe, marca `Added`/`Modified`/`Removed`/`Unchanged` y añade
  ítems sintéticos para los desaparecidos.
- **Superficies que lo usan hoy**: servicios (`SERVICE_SURFACE`) y dispositivos de red
  (`NETWORK_SURFACE_ID`). Autoarranque tiene su propia tabla y su propio diff por razones
  históricas — ver [15 · Riesgos](15-risks-and-technical-debt.md).
- **Tests**: 0 directos; cubierto indirectamente por los de `netscan.rs`.

### 5.7 `persistence.rs` — repositorio SQLite 🔴

- **Responsabilidad**: todo el acceso a la base de datos. Ningún otro módulo escribe SQL.
- **API**: `PersistenceStore::new`, `db_path`, `persist_snapshot`, `persist_incident`,
  `update_incident_ai`, `load_recent`, `load_recent_incidents`, `latest_incident`,
  `record_audit`, `export_history_backup`, `latest_summary_line`, `export_path`,
  `load_persistence_baseline`, `replace_persistence_baseline`, `load_baseline`,
  `replace_baseline`; función libre `persistence_entry_key`.
- **Privadas**: `ensure_schema`, `load_incident_by_id`, `trim_snapshots`, `trim_incidents`.
- **Patrón de conexión**: cada método abre su propia `Connection::open`. No hay pool ni
  conexión persistente.
- **Tests**: 0 — no hay tests de persistencia. Hueco relevante, ver
  [12 · Pruebas](12-testing-and-quality.md).

### 5.8 `netscan.rs` — red local 🟠

- **Responsabilidad**: parsear el JSON del recolector nativo y clasificar los equipos del
  segmento. **Parseo puro y testeable**, separado a propósito de la ejecución.
- **API**: `scan_from_json`, `classify_device`, `device_key`, `device_watch_items`,
  `device_from_watch_item`, `new_device_event`, `display_name`, `normalize_mac`,
  `vendor_from_mac`.
- **Decisión de diseño destacable**: `WatchedItem::value` se deja **vacío a propósito**
  para los dispositivos de red. La clave es la MAC y el valor es constante, de modo que
  un cambio de IP por DHCP —que es normal— nunca se marca como modificación. Solo importa
  que una MAC aparezca o desaparezca.
- **Tests**: 5, el módulo mejor cubierto del proyecto.

### 5.9 `network.rs` — conexiones 🟠

- **Responsabilidad**: parsear `netstat -ano -n` y clasificar cada conexión.
- **API**: `parse_netstat_output`, `classify_connection`, `extract_ip`, `is_public_ip`,
  `looks_like_browser`.
- **`is_public_ip` es la función más reutilizada del proyecto**: la usan `network.rs`,
  `anomaly.rs` (vía `summarize_network`) y `etl.rs`.
- **Tests**: 2.

### 5.10 `temp_scan.rs` — temporales 🟠

- **Responsabilidad**: medir carpetas temporales y limpiar `%TEMP%` de forma segura.
- **API**: `scan_temp_overview`, `candidate_roots`, `clean_user_temp`, `classify_temp_size`.
- **Privadas**: `scan_root`, `accumulate_path`, `note_for_path`, `bytes_to_mb`.
- **Guardas de seguridad en `clean_user_temp`** (tres, acumulativas): opera solo dentro de
  `%TEMP%` del usuario; solo borra entradas más antiguas que la ventana indicada; si no
  puede leer la fecha de modificación, **salta la entrada** en lugar de borrarla a ciegas.
  Los archivos en uso fallan al borrarse y se contabilizan como saltados.
- **Límite**: `MAX_FILES_PER_ENTRY = 20 000`.
- **Tests**: 2.

### 5.11 `etl.rs` — resumen de trazas 🟡

- **Responsabilidad**: leer el XML que produce `tracerpt` y resumirlo en hallazgos.
- **API**: `summarize_exported_etl`, `analysis_layout`.
- **Privadas**: 20 funciones de parseo y clasificación (`parse_xml_events`, `apply_event`,
  `extract_attr`, `extract_text`, `categorize_path`, `severity_for_path`,
  `is_temp_executable_path`, `is_windows_update_path`, `looks_like_update_process`,
  `build_headline`, `build_confidence`, `read_summary_excerpt`…).
- **Nota de implementación**: el XML se procesa **línea a línea con `BufReader`**, no con
  un parser XML completo. Es una decisión de peso: evita una dependencia más a cambio de
  robustez limitada ante XML con formato inesperado.
- **Tests**: 2.

### 5.12 `resilience.rs` — salud del agente 🟡

- **Responsabilidad**: heartbeat local, detección de cierre abrupto previo, integridad de
  la configuración y recomendación de backoff.
- **Estado externo**: `rootcause-agent-state.json`.
- **API**: `ResilienceMonitor::new`, `health`, `startup_audits`, `heartbeat`, `shutdown`.
- **Privadas**: `persist`, `load_state_file`, `prune_old_timestamps`, `fingerprint_of_file`,
  `fingerprint`.
- ⚠️ **`fingerprint` no es criptográfico.** Es una huella propia para detectar cambios, no
  para resistir manipulación deliberada. Ver [11 · Seguridad](11-security.md).
- **Tests**: 2.

### 5.13 `report.rs` — reporte forense 🟡

- **Responsabilidad**: construir un Markdown archivable desde una instantánea.
- **API**: `reports_dir`, `build_report`, `save_report`.
- **Usado por**: `app.rs` (botón y generación diaria) y `cli.rs` (`rootcause report`).
- **Tests**: 0.

### 5.14 `docker.rs` — espacio de Docker 🟢

- **Responsabilidad**: leer `docker system df` y ofrecer dos purgas seguras.
- **API**: `scan`, `prune_dangling_images`, `prune_build_cache`, y los tipos `DockerScan`,
  `DockerCategory`, `DockerImage`, `DockerVolume`.
- **Seguridad**: solo purga imágenes *dangling* y caché de build. **Los volúmenes nunca se
  borran automáticamente**: se muestran pero no se tocan, porque contienen datos.
- **Detalle de implementación**: usa `CREATE_NO_WINDOW = 0x0800_0000` para que la
  invocación no abra una consola visible.
- **Tests**: 3.

### 5.15 `ai.rs` — adaptador opcional 🟢

- **Responsabilidad**: enriquecer un incidente ya resumido con un proveedor externo
  compatible con la API de OpenAI.
- **API**: `AiAdvisor::new`, `AiAdvisor::summarize_incident`.
- **Privadas**: `invoke_openai_compatible`, `build_user_prompt`,
  `parse_openai_compatible_response`, `strip_code_fences`.
- **Estado**: apagado por defecto (`AiConfig::enabled = false`). Falla con mensaje claro si
  falta el endpoint o la variable de entorno con la clave.
- ⚠️ **Riesgo documentado**: la clave se interpola en un script PowerShell. Ver
  [11 · Seguridad](11-security.md#7-manejo-de-secretos).
- **Tests**: 1.

### 5.16 `tray.rs` — icono de bandeja 🟢

- **Responsabilidad**: punto de color en la bandeja según severidad, tooltip con el
  veredicto y menú de 4 acciones (Mostrar / Actualizar / Exportar / Salir).
- **Compilación**: `#![cfg(feature = "gui")]` — el módulo entero desaparece en la edición
  CLI-only.
- **API**: `Tray::new` (devuelve `Option`: si el SO lo rechaza, la app sigue sin bandeja),
  `Tray::poll`, `Tray::set_state`.
- **Optimización**: `set_state` solo toca el sistema operativo cuando el nivel o la
  etiqueta cambiaron respecto a la última vez.
- **Pendiente declarado en el propio módulo**: cerrar-a-bandeja (mantener el proceso vivo
  al cerrar la ventana) — objetivo de la versión 1.0.

### 5.17 `src/bin/rootcause-service.rs` — **Experimental** 🟢

- **Estado real**: no implementa nada. `main()` imprime un mensaje explicativo y termina
  con código 1.
- **Valor actual**: es documentación ejecutable. Contiene, en comentarios, el diseño
  completo del futuro servicio: responsabilidades, ciclo de vida, comandos `sc.exe` de
  instalación y un esqueleto de implementación con `windows-service`.
- ⚠️ **Nota no obvia**: Cargo **descubre automáticamente** los archivos de `src/bin/`, así
  que `cargo build --release` produce también `rootcause-service.exe`. Ese binario inútil
  se compila y podría acabar en un paquete si alguien copia todo `target/release/`. Los
  scripts de empaquetado del repositorio copian archivos por nombre, así que hoy no
  ocurre.

## 6. Infraestructura de build y empaquetado

### 6.1 `build.rs`

Ejecuta `winres` para incrustar en el `.exe`: el icono `assets/rootcause.ico`, el nombre
de producto, la descripción, la empresa, el nombre interno y el copyright. En plataformas
no-Windows es un `main()` vacío.

### 6.2 Workflows de GitHub Actions

| Workflow | Disparo | Runner | Qué hace |
|---|---|---|---|
| `ci.yml` | push/PR a `main`/`master`, manual | `windows-latest` | `fmt --check` → `clippy -D warnings` → `test` → `check` → `build --release` → sube artefacto |
| `release-windows.yml` | tag `v*`, manual | `windows-latest` | Quality gates → 5 artefactos + hashes → verifica que existan y pesen → publica GitHub Release |
| `deploy-landing.yml` | push a `master` que toque `landing/`, manual | `ubuntu-latest` | Despliega `landing/` en GitHub Pages |

### 6.3 Scripts (`scripts/`, 21 archivos)

| Grupo | Scripts | Propósito |
|---|---|---|
| Verificación | `verify-environment.ps1`, `verify-environment.bat` | Comprueba 12 herramientas |
| Calidad | `ci-local.ps1`, `quality-gates.ps1` | Réplica local de CI |
| Build | `build-release.ps1`, `build-release.bat`, `clean.ps1` | Compilación y limpieza |
| Empaquetado | `package-portable.ps1`, `package-cli-portable.ps1`, `package-inno.ps1`, `package-inno-demo.ps1`, `package-powershell-module.ps1`, `package-vscode-extension.ps1`, `hash-artifacts.ps1` | Un artefacto por script |
| Release | `release-product.ps1`, `release-product.sh` | Orquestación completa |
| ETL | `wpr-start-general.ps1`, `wpr-stop-general.ps1`, `analyze-last-etl.ps1`, `analyze-last-etl.bat`, `wpa-open-latest.ps1` | Captura y análisis manual de trazas |

### 6.4 Adaptadores

| Adaptador | Ubicación | Contenido | Estado |
|---|---|---|---|
| Módulo PowerShell | `packaging/powershell/RootCause.psm1` | 9 cmdlets: `Get-RootCauseStatus`, `Get-RootCauseProcesses`, `Get-RootCauseHistory`, `Invoke-RootCauseExport`, `Stop-RootCauseProcess`, `Block-RootCauseIp`, `Stop-RootCauseService`, `Start-RootCauseCapture`, `Stop-RootCauseCapture` + helper `Resolve-RootCauseExe` | Activo |
| Extensión VS Code | `vscode-extension/src/extension.ts` | Barra de estado, 3 comandos, 4 opciones de configuración | Activo. ⚠️ `package.json` declara `"version": "0.9.0"`, desincronizada del producto (0.19.0) |

### 6.5 Empaquetado de distribución

| Canal | Archivo | Estado del hash |
|---|---|---|
| Inno Setup | `packaging/windows/RootCause.iss` y `RootCause-Demo.iss` | — |
| Scoop | `packaging/distribution/scoop/rootcause.json` | ✅ Hash real |
| Winget | `packaging/distribution/winget/rootcause.yaml` | ⚠️ `UPDATE_SHA256_ON_RELEASE` |
| Chocolatey | `packaging/chocolatey/rootcause.nuspec` + `tools/chocolateyInstall.ps1` | ⚠️ `UPDATE_SHA256_ON_RELEASE` |

## 7. Elementos sin uso, duplicados o dudosos

| Elemento | Ubicación | Observación | Estado |
|---|---|---|---|
| `rootcause-service.rs` | `src/bin/` | No implementado; se compila igualmente | Experimental |
| `Severity::label()` | `src/models.rs` | Marcado `#[allow(dead_code)]` — no se usa hoy | Legado |
| `SnapshotRow::id` | `src/models.rs` | Marcado `#[allow(dead_code)]` | Legado |
| `check_out.txt` | Raíz | Salida capturada de un `cargo check`; artefacto de trabajo versionado | No determinado |
| `build/release-0.9.0/` | `build/` | Artefactos de un release antiguo dentro del repositorio | Legado |
| `dist-preview/` | Raíz | Ignorado por `.gitignore`, presente en disco | No determinado |
| Diff de autoarranque propio | `inspector.rs::diff_persistence_baseline` + tabla `persistence_baseline` | Duplica conceptualmente el motor genérico de `baseline.rs` | Duplicado funcional |
| `RemediationConfig::automatic_actions_enabled` | `src/config.rs` | Se declara y serializa, pero **ningún código lo lee** para actuar | Sin uso |

> Sobre el último punto: que exista y no se lea es **correcto y deseable** hoy —es un
> interruptor reservado para una capacidad futura que aún no debe existir—, pero conviene
> que quien lo active sepa que hoy no hace nada.

---

[← 03 · Arquitectura](03-architecture.md) · [Índice](README.md) · [Siguiente: 05 · Referencia técnica →](05-technical-reference.md)
