# 05 · Referencia técnica

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

Catálogo de consulta. Para entender *cómo* funciona el código, ver
[06 · Explicación profunda](06-deep-code-explanation.md).

## Índice

1. [Constantes del producto](#1-constantes-del-producto)
2. [Constantes técnicas](#2-constantes-técnicas)
3. [Variables de entorno](#3-variables-de-entorno)
4. [Tipos de datos](#4-tipos-de-datos)
5. [Estados y enumeraciones](#5-estados-y-enumeraciones)
6. [Identificadores de señal (`kind`)](#6-identificadores-de-señal-kind)
7. [Acciones auditadas](#7-acciones-auditadas)
8. [Funciones — capa de orquestación](#8-funciones--capa-de-orquestación)
9. [Funciones — capa de dominio](#9-funciones--capa-de-dominio)
10. [Funciones — capa de recolección](#10-funciones--capa-de-recolección)
11. [Funciones — capa de persistencia y salida](#11-funciones--capa-de-persistencia-y-salida)
12. [Funciones — transversales](#12-funciones--transversales)
13. [Comandos de la CLI](#13-comandos-de-la-cli)
14. [Códigos de salida](#14-códigos-de-salida)
15. [Archivos de configuración y datos](#15-archivos-de-configuración-y-datos)
16. [Rutas del sistema de archivos](#16-rutas-del-sistema-de-archivos)
17. [Comandos externos invocados](#17-comandos-externos-invocados)
18. [Mensajes de error](#18-mensajes-de-error)
19. [Atajos de teclado](#19-atajos-de-teclado)

---

## 1. Constantes del producto

Archivo: `src/meta.rs`

| Constante | Tipo | Valor | Notas |
|---|---|---|---|
| `VERSION` | `&str` | `env!("CARGO_PKG_VERSION")` → `"0.19.0"` | Siempre sincronizada con `Cargo.toml` en compilación |
| `DISPLAY_NAME` | `&str` | `"RootCause Windows Inspector"` | UI, CLI, instaladores |
| `DESCRIPTION` | `&str` | `"Monitor forense ligero para Windows…"` | Tab Acerca y `--help` |
| `AUTHOR` | `&str` | `"Vladimir Acuña"` | |
| `EMAIL` | `&str` | `""` | ⚠️ Vacío, con `TODO` en el código |
| `GITHUB` | `&str` | URL del repositorio | |
| `GITLAB` | `&str` | `"https://gitlab.com/vladimiracunadev-create"` | ⚠️ Pendiente de confirmar, con `TODO` |
| `LICENSE` | `&str` | `"Apache License 2.0"` | |

## 2. Constantes técnicas

| Constante | Archivo | Valor | Propósito |
|---|---|---|---|
| `APP_NAME` | `services/inspector.rs` | `"RootCauseInspector"` | Nombre de la carpeta de datos |
| `DEFAULT_APP_DIR` | `config.rs` | `"RootCauseInspector"` | Respaldo si el nombre llega vacío |
| `DEFAULT_CONFIG_FILE` | `config.rs` | `"rootcause-config.json"` | |
| `STATE_FILE` | `services/resilience.rs` | `"rootcause-agent-state.json"` | |
| `SERVICE_SURFACE` | `services/inspector.rs` | `SurfaceSpec { id: "service", … }` | Superficie vigilada de servicios |
| `NETWORK_SURFACE_ID` | `services/inspector.rs` | `"network-device"` | Superficie vigilada de red |
| `MAX_FILES_PER_ENTRY` | `services/temp_scan.rs` | `20_000` | Tope de archivos por carpeta escaneada |
| `PACK_SEP` | `services/netscan.rs` | `'\u{1f}'` | Separador para empaquetar `ip␟vendor␟hostname` |
| `CREATE_NO_WINDOW` | `services/docker.rs` | `0x0800_0000` | Evita que la consola de Docker parpadee |
| `SPI_GETWORKAREA` | `src/main.rs` | `0x0030` | Constante de la API de Windows |
| `STOPPABLE_SERVICES` | `src/app.rs` | `["wuauserv","bits","dosvc","sysmain"]` | Lista blanca de la UI |
| `NETWORK_SCAN_SCRIPT` | `services/windows.rs` | Script PowerShell completo | Parametrizado por `__DEEP__` |
| `W_NAME`, `W_PID`, `W_PCT`, `W_BAR`, `W_MB`, `W_SCORE`, `W_ACTION`, `W_PROTO`, `W_ADDR`, `W_STATE` | `src/app.rs` | `f32` | Anchos fijos de columnas de tabla |

### 2.1 Umbrales fijos en código (no configurables)

Los umbrales de `config.rs` son configurables por el usuario. Estos, en cambio, están
incrustados y **cambiarlos requiere recompilar**:

| Valor | Archivo · función | Significado |
|---|---|---|
| `+35 / +18` | `rules::classify_process` | Peso de CPU crítico / de advertencia |
| `+28 / +14` | `rules::classify_process` | Peso de memoria crítica / de advertencia |
| `+40 / +20` | `rules::classify_process` | Peso de escritura crítica / perceptible |
| `+24` | `rules::classify_process` | Peso de ejecutable en carpeta temporal |
| `+12` | `rules::classify_process` | Peso de nombre con patrón de instalador |
| `0–24 / 25–54 / 55+` | `rules::classify_process` | Corte de `Healthy` / `Warning` / `Critical` |
| `12` | `inspector::collect_snapshot` | Máximo de procesos a los que se pide la línea de comandos |
| `20.0` MB | `inspector::collect_snapshot` | Escritura mínima para pedir la línea de comandos |
| `0.7` | `inspector::collect_snapshot` | Factor sobre `cpu_sustained_percent` para el mismo criterio |
| `18` | `inspector::collect_snapshot` | Eventos de sistema recuperados por captura |
| `24` h | `inspector::clean_temp` | Antigüedad mínima para borrar una entrada de `%TEMP%` |
| `12` | `temp_scan::scan_temp_overview` | Entradas de temporales que se conservan tras ordenar |
| `60` | `app.rs` | Muestras del buffer de sparklines |
| `3` | `rules::build_alerts` | Anomalías que se convierten en alerta |
| `5` | `rules::derive_incident` | Anomalías consideradas para causas probables |
| `72 / 68 / 45` | `baseline::surface_change_event` | Score de ítem añadido / modificado / eliminado |
| `74 / 55` | `netscan::new_device_event` | Score de gateway suplantado / dispositivo nuevo |

## 3. Variables de entorno

| Variable | Lee | Obligatoria | Valor |
|---|---|:--:|---|
| `ROOTCAUSE_AI_API_KEY` | `services/ai.rs` | ❌ | Clave del proveedor IA. El nombre es configurable vía `ai.api_key_env_var` |
| `TEMP` | `services/temp_scan.rs` | ✅ de facto | Carpeta temporal del usuario |
| `ProgramData` | Script de `windows::persistence_entries` | ✅ de facto | Carpeta Startup de todos los usuarios |
| `PATH`, `LOCALAPPDATA`, `USERPROFILE` | Indirectas (`dirs`, `Command`) | ✅ de facto | Aportadas por Windows |
| `CARGO_TERM_COLOR` | Workflows de CI | ❌ | `always` |

## 4. Tipos de datos

Archivo: `src/models.rs` salvo indicación.

### 4.1 `SystemSnapshot` — tipo central

| Campo | Tipo | Descripción |
|---|---|---|
| `collected_at` | `DateTime<Utc>` | Instante de la captura |
| `overview` | `SystemOverview` | Métricas globales y veredicto |
| `alerts` | `Vec<Alert>` | Hallazgos priorizados, recortados a `max_alerts` |
| `agent_health` | `AgentHealth` | Salud del propio agente |
| `processes` | `Vec<ProcessInsight>` | Todos los procesos, ordenados por severidad |
| `temp` | `TempOverview` | Resumen de temporales |
| `connections` | `Vec<ConnectionInsight>` | Conexiones de `netstat` |
| `network` | `Option<NetworkScan>` | Equipos del segmento local |
| `events` | `Vec<EventRecord>` | Últimos 18 eventos del sistema |
| `services` | `Vec<ServiceState>` | Servicios relevantes |
| `persistence_entries` | `Vec<PersistenceEntry>` | Autoarranque con estado de cambio |
| `anomalies` | `Vec<AnomalyEvent>` | Señales detectadas, ordenadas por severidad y score |
| `incident` | `Option<IncidentSummary>` | Incidente derivado, si lo hay |
| `precision` | `PrecisionStatus` | Disponibilidad y estado de WPR/ETW |
| `trace_analysis` | `Option<TraceAnalysisSummary>` | Último ETL resumido |

### 4.2 `SystemOverview`

| Campo | Tipo | Unidad |
|---|---|---|
| `cpu_usage_percent` | `f32` | % |
| `memory_used_gb` / `memory_total_gb` | `f32` | GB |
| `network_rx_mb_delta` / `network_tx_mb_delta` | `f32` | MB entre muestreos |
| `io_read_mb_delta` / `io_write_mb_delta` | `f32` | MB entre muestreos |
| `temp_total_mb` | `f32` | MB |
| `primary_severity` | `Severity` | — |
| `primary_reason` | `String` | Texto del veredicto |

### 4.3 `ProcessInsight`

| Campo | Tipo | Notas |
|---|---|---|
| `pid` | `u32` | |
| `name` | `String` | |
| `exe_path` | `String` | Vacío si no se puede leer |
| `parent_pid` | `Option<u32>` | |
| `cpu_percent` | `f32` | Puede superar 100 en multinúcleo |
| `memory_mb` | `f32` | |
| `io_read_mb_delta` / `io_write_mb_delta` | `f32` | Delta contra el muestreo anterior |
| `status` | `String` | `Debug` del estado de `sysinfo` |
| `category` | `String` | 4 valores: `Temporal / instalador`, `Actualización / mantenimiento`, `Sistema operativo`, `Aplicación de usuario` |
| `severity` | `Severity` | |
| `score` | `u8` | Saturado |
| `can_terminate` | `bool` | Falso para procesos protegidos y para el propio |
| `reasons` | `Vec<String>` | Motivos legibles |
| `command_line` | `Option<String>` | Solo para procesos que lo justifican |

### 4.4 `Alert`

`severity: Severity` · `title: String` · `detail: String` · `pid: Option<u32>` ·
`path: Option<String>` · `hint: String`

### 4.5 `AnomalyEvent`

| Campo | Tipo | Notas |
|---|---|---|
| `event_id` | `String` | `anom-<millis>-<sufijo>` |
| `detected_at` | `DateTime<Utc>` | |
| `severity` | `RiskLevel` | |
| `score` | `u16` | |
| `status` | `String` | `"open"` en todos los eventos generados hoy |
| `kind` | `String` | Ver [§6](#6-identificadores-de-señal-kind) |
| `title` | `String` | |
| `process_name`, `pid`, `parent_pid`, `parent_name`, `user`, `exe_path`, `sha256` | `Option<…>` | ⚠️ `user` y `sha256` **nunca se rellenan** hoy |
| `cpu_percent`, `memory_mb`, `io_write_mb_delta` | `Option<f32>` | |
| `unique_public_remotes`, `unique_private_remotes` | `Option<usize>` | |
| `summary`, `root_cause_hypothesis`, `recommended_action` | `String` | |
| `evidence` | `Vec<IncidentEvidence>` | |

### 4.6 `IncidentSummary`

`incident_id` · `fingerprint` · `collected_at` · `severity` · `kind` · `title` ·
`summary` · `root_cause_hypothesis` · `probable_causes: Vec<String>` ·
`recommended_actions: Vec<String>` · `evidence: Vec<IncidentEvidence>` ·
`risk_level: Option<RiskLevel>` · `risk_score: u16` · `anomaly_count: usize` ·
`anomaly_types: Vec<String>` · `anomaly_events: Vec<AnomalyEvent>` ·
`ai_advice: Option<AiIncidentAdvice>`

> El `fingerprint` es la clave anti-duplicado: `persist_incident` compara con el
> fingerprint del último incidente guardado y descarta la inserción si coinciden.

### 4.7 `WatchedItem` — unidad del motor de baseline

| Campo | Tipo | Semántica |
|---|---|---|
| `key` | `String` | Identidad estable en el tiempo |
| `value` | `String` | Lo que se compara literalmente contra la baseline |
| `label` | `String` | Nombre legible |
| `detail` | `String` | Contexto (ruta, comando, estado) |
| `change_status` | `PersistenceChange` | Resultado del diff |

Valores por superficie:

| Superficie | `key` | `value` |
|---|---|---|
| Servicios | Nombre del servicio | `StartMode` + ruta del binario |
| Red | MAC normalizada (o `ip:<IP>` si no hay MAC) | **Vacío a propósito** — un cambio de IP por DHCP no debe alarmar |

### 4.8 `NetworkDevice` / `NetworkScan`

`NetworkDevice`: `ip` · `mac` · `hostname` · `vendor` · `state` · `interface` ·
`is_gateway: bool` · `is_self: bool` · `severity` · `reason` · `change_status`

`NetworkScan`: `scanned_at` · `adapter_name` · `local_ip` · `local_mac` ·
`subnet_prefix` · `gateway_ip` · `deep: bool` · `devices: Vec<NetworkDevice>` ·
`total_devices` · `new_devices` · `limitations: Vec<String>`

### 4.9 `PersistenceEntry`

`entry_kind` · `location` · `name` · `command` · `target_path: Option<String>` ·
`exists_on_disk: bool` · `severity: RiskLevel` · `note` · `change_status`

Valores de `entry_kind` producidos por `windows::persistence_entries`:

- `Registry Run (HKCU)` · `Registry RunOnce (HKCU)`
- `Registry Run (HKLM)` · `Registry RunOnce (HKLM)`
- `Startup Folder (Current User)` · `Startup Folder (All Users)`
- `Scheduled Task`

### 4.10 `AgentHealth`

`status: AgentStatus` · `summary` · `last_start_at` · `last_heartbeat_at` ·
`last_clean_shutdown_at: Option<String>` · `config_fingerprint` · `config_changed: bool` ·
`unexpected_shutdown_detected: bool` · `watchdog_backoff_active: bool` ·
`consecutive_unexpected_stops: u32` · `notes: Vec<String>`

### 4.11 Otros tipos

| Tipo | Campos |
|---|---|
| `ConnectionInsight` | `protocol` · `local_address` · `remote_address` · `state` · `pid` · `process_name` · `exe_path` · `severity` · `reason` · `is_public_remote` |
| `TempEntry` | `path` · `size_mb` · `file_count` · `severity` · `note` |
| `TempOverview` | `total_mb` · `roots_scanned` · `top_entries` · `limitations` |
| `TempCleanResult` | `freed_mb` · `deleted_count` · `skipped_in_use` · `skipped_recent` · `error_count` · `dry_run` |
| `EventRecord` | `timestamp` · `provider` · `id: u32` · `level` · `message` |
| `ServiceState` | `name` · `display_name` · `status` · `start_type` |
| `HardwareInfo` | `os_name` · `os_version` · `host_name` · `cpu_brand` · `cpu_cores` · `cpu_freq_mhz` · `total_ram_gb` · `architecture` |
| `SnapshotRow` | `id` · `collected_at` · `cpu_usage` · `memory_used_gb` · `memory_total_gb` · `io_write_mb_delta` · `temp_total_mb` · `dominant_process` · `alerts_count` · `has_critical` |
| `AuditRecord` | `occurred_at` · `action` · `target` · `success: bool` · `detail` |
| `IncidentEvidence` | `kind` · `label` · `value` |
| `AiIncidentAdvice` | `provider` · `model` · `summary` · `probable_causes` · `suggested_actions` · `confidence` · `warnings` · `generated_at` |
| `PrecisionStatus` | `wpr_available` · `wpa_available` · `tracerpt_available` · `is_recording` · `recommended_profile` · `traces_directory` · `last_trace_path` · `last_analysis_path` · `analyzer_label` · `status_detail` · `guidance` |
| `TraceAnalysisSummary` | `engine` · `analyzed_at` · `etl_path` · `output_directory` · `raw_xml_path` · `raw_summary_path` · `total_events` · `headline` · `confidence` · `findings` · `hot_processes` · `hot_paths` · `public_ips` · `providers` · `indicators` · `limitations` |
| `DockerScan` (`services/docker.rs`) | `available` · categorías · imágenes · volúmenes · mensaje |

### 4.12 Tipos de configuración

Archivo: `src/config.rs`. Ver [10 · Configuración](10-configuration.md) para valores.

`RootCauseConfig` → `CollectionConfig` · `ThresholdsConfig` (→ `ProcessThresholds`,
`TempThresholds`) · `AnomalyConfig` · `AlertingConfig` · `RemediationConfig` ·
`ResilienceConfig` · `AiConfig` · `UiConfig` (→ `Lang`, `ThemeMode`)

### 4.13 Tipos de parámetros

| Tipo | Archivo | Para qué |
|---|---|---|
| `AlertBuildInputs<'a>` | `rules.rs` | 6 referencias agrupadas para `build_alerts` |
| `DetectionInput<'a>` | `anomaly.rs` | 6 entradas para `AnomalyTracker::analyze` |
| `ProcessEventSpec<'a>` | `anomaly.rs` | Plantilla de evento de proceso (privado) |
| `SurfaceSpec` | `baseline.rs` | Política textual de una superficie vigilada |
| `StatusJson` | `cli.rs` | Proyección reducida para `status --json` |

## 5. Estados y enumeraciones

| Enum | Variantes | Serialización | Orden |
|---|---|---|---|
| `Severity` | `Healthy` · `Warning` · `Critical` | Nombre de la variante | Ascendente por gravedad |
| `RiskLevel` | `Low` · `Medium` · `High` · `Critical` | Nombre de la variante | Ascendente |
| `AgentStatus` | `Healthy` · `Degraded` · `Recovered` | Nombre de la variante | Sin orden |
| `PersistenceChange` | `Unchanged` · `Added` · `Modified` · `Removed` | Minúsculas | Sin orden |
| `Lang` | `Es` · `En` | Minúsculas (`es` / `en`) | Sin orden |
| `ThemeMode` | `Dark` · `Light` · `Windows` | Minúsculas | Sin orden |
| `Tab` (`app.rs`) | 12 variantes | No serializa | Orden de la barra lateral |
| `TrayAction` (`tray.rs`) | `Show` · `Refresh` · `Export` · `Quit` | No serializa | — |
| `PrecisionAction` (`app.rs`) | `Start` · `Stop` · `Cancel` · `Analyze` | No serializa | — |
| `DockerPruneKind` (`app.rs`) | `Images` · `Cache` | No serializa | — |
| `DockerUiAction` (`app.rs`) | `Scan` · `Prune(kind)` | No serializa | — |

**Etiquetas de `PersistenceChange::label()`**: `Unchanged` → `""` · `Added` → `"NUEVA"` ·
`Modified` → `"MODIFICADA"` · `Removed` → `"ELIMINADA"`.

**Conversión `RiskLevel::to_severity()`**: `Low` → `Healthy` · `Medium` → `Warning` ·
`High` y `Critical` → `Critical`.

## 6. Identificadores de señal (`kind`)

Los 17 tipos de señal que puede emitir el sistema. El `kind` es la clave estable para
integraciones y correlación.

| `kind` | Severidad base | Score base | Origen | Qué indica |
|---|---|---:|---|---|
| `sustained-high-cpu` | según score | 42 + 8·racha (máx 88) | `anomaly.rs` | CPU alta durante N muestras consecutivas |
| `memory-growth` | según score | 46 + 8·racha (máx 86) | `anomaly.rs` | Memoria creciendo de forma repetida |
| `aggressive-disk-write` | según score | 50 + 8·racha (máx 92) | `anomaly.rs` | Escritura intensa sostenida (compatible con ransomware) |
| `multi-destination-outbound` | según score | 56 + 4·destinos (máx 90) | `anomaly.rs` | Muchos destinos públicos distintos (compatible con C2) |
| `local-network-scan` | según score | 52 + 3·destinos (máx 88) | `anomaly.rs` | Muchos destinos privados distintos (movimiento lateral) |
| `suspicious-execution-path` | según score | variable | `anomaly.rs` | Ejecutable en `\temp\`, `\downloads\`, `\appdata\`… |
| `outside-trusted-baseline` | según score | variable | `anomaly.rs` | Proceso fuera de la lista y rutas confiables |
| `suspicious-parent-child` | según score | variable | `anomaly.rs` | Padre tipo LOLBin (`powershell`, `mshta`, Office…) |
| `rapid-respawn` | según score | 58 + 6·reapariciones | `anomaly.rs` | El proceso vuelve con PID nuevo dentro de la ventana |
| `repetitive-script-execution` | según score | 54 + 4·repeticiones | `anomaly.rs` | Misma firma de script repetida |
| `security-control-alteration` | según score | variable | `anomaly.rs` | Intento de alterar controles de seguridad locales |
| `suspicious-persistence` | según score | variable | `anomaly.rs` | Entrada de autoarranque con aspecto sospechoso |
| `persistence-change` | Alta / Media | variable | `anomaly.rs` | Autoarranque nuevo o modificado / eliminado |
| `security-service-disabled` | Alta | variable | `anomaly.rs` | Servicio de seguridad detenido o deshabilitado |
| `service-change` | Alta / Media | 72 / 68 / 45 | `baseline.rs` | Servicio nuevo / modificado / eliminado |
| `unknown-device` | Alta / Media | 74 / 55 | `netscan.rs` | Gateway con MAC nueva / dispositivo nuevo en el segmento |
| `correlated-anomaly` | según score | variable | `anomaly.rs` | Varias señales sobre el mismo contexto de proceso |

Conversión score → `RiskLevel` (`anomaly::risk_from_score`): ver
[06 · Explicación profunda](06-deep-code-explanation.md#5-anomalyrs).

## 7. Acciones auditadas

Valores del campo `action` en la tabla `audit_log`:

| Acción | Origen | Objetivo (`target`) |
|---|---|---|
| `agent-start` | `ResilienceMonitor::startup_audits` | `rootcause-agent` |
| `agent-stop` | `ResilienceMonitor::shutdown` | `rootcause-agent` |
| `agent-recovery` | `ResilienceMonitor::startup_audits` | `rootcause-agent` |
| `agent-watchdog-backoff` | `ResilienceMonitor::startup_audits` | `rootcause-agent` |
| `config-integrity-change` | `ResilienceMonitor` (arranque y heartbeat) | Ruta del archivo de configuración |
| `kill` | `InspectorService::terminate_process` | PID |
| `block-ip` | `InspectorService::block_remote_ip` | IP |
| `stop-service` | `InspectorService::stop_service` | Nombre del servicio |
| `accept-persistence-baseline` | `InspectorService::accept_persistence_baseline` | — |
| `accept-service-baseline` | `InspectorService::accept_service_baseline` | — |
| `accept-network-baseline` | `InspectorService::accept_network_baseline` | — |
| Acciones WPR | Métodos de precisión de `InspectorService` | Ruta o perfil |
| Acción IA | `InspectorService::explain_latest_incident_with_ai` | Incidente |

## 8. Funciones — capa de orquestación

Archivo: `src/services/inspector.rs`

### `InspectorService::new() -> Result<Self>`
**Propósito**: inicializar el motor completo.
**Parámetros**: ninguno.
**Retorna**: el servicio listo, o error si no se puede crear la carpeta de datos, abrir
SQLite o inicializar el monitor de resiliencia.
**Efectos secundarios**: crea `%LOCALAPPDATA%\RootCauseInspector\` y
`Documentos\RootCause\traces\{,analysis}`; crea el esquema SQLite; escribe el estado del
agente; registra auditorías de arranque.
**Riesgos al modificar**: es el único constructor; cualquier fallo aquí deja el producto
sin motor. Las carpetas se crean con `create_dir_all`, así que es idempotente.

### `InspectorService::collect_snapshot(&mut self) -> Result<SystemSnapshot>`
**Propósito**: ejecutar un ciclo completo de captura.
**Retorna**: la instantánea. Solo devuelve `Err` si falla algo verdaderamente
irrecuperable; los fallos parciales se convierten en alertas.
**Efectos secundarios**: heartbeat, actualización de baselines de I/O, escritura de
`snapshots` e `incidents`, siembra o diff de las tres baselines, auditorías.
**Llama a**: `resilience::heartbeat`, `sysinfo::refresh_all`, `rules::classify_process`,
`windows::{batch_process_cmdlines, netstat, network_scan_raw, persistence_entries,
recent_system_events, relevant_services, services_baseline_items}`,
`network::parse_netstat_output`, `netscan::scan_from_json`, `temp_scan::scan_temp_overview`,
`anomaly::analyze`, `rules::{build_alerts, derive_incident}`,
`persistence::{persist_incident, persist_snapshot}`.
**Riesgos al modificar**: **el orden importa**. El diff de baselines debe ocurrir antes de
`build_alerts` para que los cambios compitan por prioridad. Añadir una llamada a
PowerShell aquí encarece cada ciclo.

### `InspectorService::terminate_process(&self, pid: u32) -> Result<String>`
**Propósito**: finalizar un proceso.
**Precondiciones**: `remediation.manual_actions_enabled` activo; el PID no puede ser el
propio ni corresponder a un nombre de `protected_names`.
**Efectos secundarios**: ejecuta `taskkill /PID <pid> /T /F`; audita el resultado.
**Riesgos**: `/T` mata también el árbol de hijos. La validación de protección es por
**nombre**, no por PID, y se resuelve consultando la tabla de procesos actual.

### `InspectorService::block_remote_ip(&self, ip_or_endpoint: &str) -> Result<String>`
**Propósito**: crear una regla de firewall saliente que bloquee una IP.
**Precondiciones**: acciones manuales habilitadas; la IP debe pasar
`windows::is_valid_firewall_ip`.
**Efectos secundarios**: **crea una regla de firewall permanente** con nombre
`RootCause block <IP>`. No se elimina al desinstalar.
**Riesgos**: efecto persistente en el sistema fuera del control de la aplicación.

### `InspectorService::stop_service(&self, service_name: &str) -> Result<String>`
**Precondiciones**: acciones manuales habilitadas y el nombre debe estar en
`stoppable_services` (`bits`, `dosvc`, `sysmain`, `wuauserv`).
**Riesgos**: doble validación (lista permitida + saneado de caracteres). No quitar
ninguna de las dos.

### `InspectorService::clean_temp(&self, dry_run: bool) -> TempCleanResult`
**Propósito**: limpiar `%TEMP%` del usuario. Delega en `temp_scan::clean_user_temp` con
una ventana fija de 24 h.
**Efectos secundarios**: **borra archivos** si `dry_run` es `false`.

### `InspectorService::scan_network(&self, deep: bool) -> NetworkScan`
Con `deep = true` ejecuta un barrido activo del `/24` con pings. Es la única función del
sistema que **genera tráfico** hacia terceros, y solo bajo petición explícita.

### Aceptación de baselines

| Función | Superficie | Retorna |
|---|---|---|
| `accept_persistence_baseline` | Autoarranque | `Result<usize>` — ítems sembrados |
| `accept_service_baseline` | Servicios | `Result<usize>` |
| `accept_network_baseline` | Red conocida | `Result<usize>` |

Todas reemplazan **por completo** la baseline con el estado actual y auditan la acción.

### Resto de la API

| Función | Retorna | Notas |
|---|---|---|
| `get_hardware_info` | `HardwareInfo` | Estático; se recoge una vez al iniciar |
| `config` / `config_path` | `&RootCauseConfig` / `&Path` | Lectura |
| `save_config` | `Result<()>` | Persiste y actualiza el estado interno |
| `write_default_config_if_missing` | `Result<String>` | Ruta creada |
| `load_history(limit)` | `Vec<SnapshotRow>` | Vacío ante error (nunca falla) |
| `load_incidents(limit)` | `Vec<IncidentSummary>` | Ídem |
| `latest_incident` | `Option<IncidentSummary>` | |
| `latest_history_line` | `String` | Línea resumen para la barra de estado |
| `export_snapshot(&snapshot)` | `Result<String>` | Ruta escrita |
| `export_history_backup` | `Result<String>` | Ruta del respaldo JSON |
| `precision_status` | `PrecisionStatus` | Consulta disponibilidad de `wpr`/`wpa`/`tracerpt` |
| `start_precision_capture(hint)` | `Result<String>` | Falla si ya hay captura activa |
| `stop_precision_capture(desc)` | `Result<String>` | Guarda el ETL comprimido |
| `cancel_precision_capture` | `Result<String>` | Descarta sin guardar |
| `analyze_last_precision_trace` | `Result<String>` | Ejecuta `tracerpt` y resume |
| `explain_latest_incident_with_ai` | `Result<AiIncidentAdvice>` | Falla si la IA está desactivada |
| `autostart_entries_with_changes` | `Vec<PersistenceEntry>` | Para la CLI |
| `service_entries_with_changes` | `Vec<WatchedItem>` | Para la CLI |

**`Drop for InspectorService`**: registra el cierre limpio del agente. Consecuencia: si el
proceso muere sin desenrollar (crash, `kill`, `panic = "abort"`), **no se ejecuta**, y esa
es precisamente la señal que permite detectar el cierre abrupto en el siguiente arranque.

## 9. Funciones — capa de dominio

### `rules::classify_process(name, exe_path, cpu_percent, memory_mb, write_delta_mb, thresholds) -> (Severity, u8, Vec<String>, String)`
Función pura. Acumula penalizaciones y devuelve severidad, score, motivos y categoría.
Si no hay motivos, inserta `"Sin presión relevante en esta muestra"` para que la UI nunca
muestre una celda vacía.

### `rules::build_alerts(inputs: AlertBuildInputs, overview: &mut SystemOverview, max_alerts: usize) -> Vec<Alert>`
**Efecto secundario deliberado**: muta `overview.primary_severity` y
`overview.primary_reason` — es donde se fija el veredicto global.
**Orden de prioridad**: anomalías (hasta 3) → proceso crítico → conexión crítica →
temporal crítico → servicios de actualización activos → aviso de WPR ausente.
Si no se produjo ninguna alerta, inserta una de estado estable. Trunca a `max_alerts`.

### `rules::derive_incident(snapshot: &SystemSnapshot) -> Option<IncidentSummary>`
Deriva el incidente dominante. Prioriza la anomalía de mayor severidad; si no hay
anomalías, recurre a alertas críticas. Devuelve `None` si no hay nada que reportar.

### `AnomalyTracker::analyze(&mut self, input: DetectionInput) -> Vec<AnomalyEvent>`
**El método más complejo del proyecto.** Devuelve vacío inmediatamente si
`config.enabled` es `false`. Mantiene y purga tres mapas de estado. Detalle en
[06 · Explicación profunda](06-deep-code-explanation.md#5-anomalyrs).

### `baseline::diff_surface(store, surface_id, items: &mut Vec<WatchedItem>) -> bool`
**Contrato**: baseline vacía → siembra en silencio y devuelve `false`. Baseline existente
→ anota cada ítem, añade sintéticos para los desaparecidos y devuelve `true`.
**Riesgos**: si `load_baseline` falla, devuelve `false` sin sembrar — es decir, ante un
error de base de datos **no se reporta ningún cambio**. Falla en silencio hacia el lado
seguro (no genera falsos positivos), pero también hacia el lado ciego.

### `baseline::surface_change_event(detected_at, spec, item) -> Option<AnomalyEvent>`
Devuelve `None` para ítems sin cambio.

### `ResilienceMonitor::heartbeat(&mut self) -> Result<Vec<AuditRecord>>`
Actualiza la marca de vida, comprueba la huella de la configuración y persiste el estado
**como mucho** cada `heartbeat_interval_secs` (no en cada llamada). Si detecta que la
configuración cambió durante la ejecución, degrada el estado del agente y emite auditoría.

### Predicados de anomalía

| Función | Firma | Qué decide |
|---|---|---|
| `path_is_suspicious` | `(&str, &Option<String>, &AnomalyConfig) -> bool` | Ruta o línea de comandos con palabra clave sospechosa |
| `is_trusted_process` | `(&str, &str, &AnomalyConfig) -> bool` | Nombre o prefijo de ruta en la lista confiable |
| `looks_like_script_engine` | `(&str, Option<&str>) -> bool` | Es un motor de scripts |
| `suspicious_parent_child` | — | Padre en la lista de LOLBins |
| `security_control_score` | `(&ProcessInsight) -> Option<u16>` | El proceso toca controles de seguridad |
| `normalize_exe_key` | `(&ProcessInsight) -> String` | Clave estable para detectar reaparición |
| `normalize_script_signature` | `(&ProcessInsight) -> Option<String>` | Firma estable de un script |

## 10. Funciones — capa de recolección

### `windows::powershell(script: &str) -> Result<String>`
**La función más usada de la capa.** Antepone la fijación de codificación UTF-8 e invoca
`powershell -NoProfile -ExecutionPolicy Bypass -Command <script>`.
**Comportamiento no obvio**: un código de salida distinto de cero **no** se trata como
error si stdout trae contenido. Recorta el BOM inicial.
**Riesgos al modificar**: cualquier cambio afecta a *toda* la recolección. El escapado de
comillas es responsabilidad de quien construye el script, no de esta función.

### Recolección

| Función | Retorna | Herramienta |
|---|---|---|
| `netstat()` | `Result<String>` | `netstat -ano -n` |
| `network_scan_raw(deep: bool)` | `Result<String>` (JSON) | `Get-NetRoute` + `Get-NetNeighbor` (+ ping si `deep`) |
| `recent_system_events(limit)` | `Result<Vec<EventRecord>>` | `Get-WinEvent` |
| `relevant_services()` | `Result<Vec<ServiceState>>` | `Get-Service` / CIM |
| `services_baseline_items()` | `Result<Vec<WatchedItem>>` | Todos los servicios, para el diff |
| `persistence_entries()` | `Result<Vec<PersistenceEntry>>` | Registro + carpetas Startup + `Get-ScheduledTask` |
| `batch_process_cmdlines(pids: &[u32])` | `HashMap<u32, String>` | Una sola consulta para todos los PIDs |
| `command_exists(cmd)` | `bool` | `where` |

### Acciones

| Función | Herramienta | Validación previa |
|---|---|---|
| `terminate_process(pid)` | `taskkill /PID <pid> /T /F` | El PID es `u32`, no interpolable como texto arbitrario |
| `block_remote_ip(ip)` | `New-NetFirewallRule … -Action Block` | `is_valid_firewall_ip`: no vacía, ≤45 caracteres, solo hex/`.`/`:` |
| `stop_service(name)` | `Stop-Service -Name '<name>' -Force` | Solo alfanuméricos, `-` y `_` |

### Precisión ETW/WPR

| Función | Comando |
|---|---|
| `wpr_available` / `wpa_available` / `tracerpt_available` | `where <herramienta>` |
| `wpr_status` | `wpr -status` |
| `wpr_is_recording` | Interpreta `wpr -status` en inglés y español, y el código `0xc5583000` |
| `start_wpr_general_profile(dir, marker)` | `wpr -start GeneralProfile -filemode -recordtempto <dir>` + `wpr -marker` |
| `stop_wpr_capture(path, desc)` | `wpr -stop <path> <desc> -skipPdbGen -compress` |
| `cancel_wpr_capture` | `wpr -cancel` |
| `export_etl_with_tracerpt(etl, xml, summary)` | `tracerpt <etl> -o <xml> -of XML -lr -summary <summary>` |

### Red

| Función | Firma | Notas |
|---|---|---|
| `network::parse_netstat_output` | `(&str, &HashMap<u32,String>, &HashMap<u32,String>) -> Vec<ConnectionInsight>` | Correlaciona PID con nombre y ruta |
| `network::classify_connection` | `(&str,&str,&str,&str) -> (Severity, String, bool)` | 3 reglas: pública+temp+ESTABLISHED → crítica; pública+ESTABLISHED+no-navegador → advertencia; pública+UDP → advertencia |
| `network::extract_ip` | `(&str) -> Option<String>` | Maneja `ip:puerto` y `[ipv6]:puerto`; descarta `*:*` y `0.0.0.0:0` |
| `network::is_public_ip` | `(&str) -> bool` | Excluye loopback, `10.`, `192.168.`, `172.16–31.`, `169.254.`, `fe80:`, `fc`/`fd`, `::`, `::1` |
| `network::looks_like_browser` | `(&str) -> bool` | chrome, msedge, firefox, opera, brave, vivaldi |
| `netscan::scan_from_json` | `(&str, bool, &str) -> NetworkScan` | **Función pura**: JSON inválido → escaneo vacío con limitación anotada, nunca entra en pánico |
| `netscan::classify_device` | `(&mut NetworkDevice)` | Gateway con MAC nueva → `Critical`; dispositivo nuevo → `Warning` |
| `netscan::device_key` | `(&NetworkDevice) -> String` | MAC normalizada, o `ip:<IP>` si no hay MAC |
| `netscan::normalize_mac` | `(&str) -> String` | Forma canónica para comparar |
| `netscan::vendor_from_mac` | `(&str) -> &'static str` | Tabla OUI incrustada |

### Temporales y Docker

| Función | Notas |
|---|---|
| `temp_scan::scan_temp_overview(&TempThresholds)` | Ordena por tamaño y conserva 12 entradas |
| `temp_scan::candidate_roots()` | `%TEMP%`, `C:\Windows\Temp`, `SoftwareDistribution\Download`, `DeliveryOptimization\Cache` |
| `temp_scan::clean_user_temp(hours, dry_run)` | **Borra archivos.** Tres guardas de seguridad |
| `temp_scan::classify_temp_size(bytes, &TempThresholds)` | |
| `docker::scan()` | Devuelve `DockerScan::unavailable(...)` si Docker no responde |
| `docker::prune_dangling_images()` | Solo imágenes `<none>:<none>` |
| `docker::prune_build_cache()` | Solo caché de build. **Nunca toca volúmenes** |

### ETL

| Función | Notas |
|---|---|
| `etl::summarize_exported_etl(etl, xml, summary, out_dir)` | Lee el XML línea a línea y produce `TraceAnalysisSummary` |
| `etl::analysis_layout(base, etl)` | Calcula las tres rutas de salida |

## 11. Funciones — capa de persistencia y salida

### `PersistenceStore` (`services/persistence.rs`)

| Función | Firma | Efecto |
|---|---|---|
| `new(app_name)` | `Result<Self>` | Crea la carpeta y el esquema |
| `db_path()` | `&Path` | |
| `persist_snapshot(&snapshot, history_limit)` | `Result<()>` | INSERT + recorte |
| `persist_incident(&incident, incident_limit)` | `Result<bool>` | `false` si el fingerprint repite el último |
| `update_incident_ai(incident_id, &advice)` | `Result<()>` | UPDATE del `payload_json` |
| `load_recent(limit)` | `Result<Vec<SnapshotRow>>` | Cuenta alertas parseando `alerts_json` |
| `load_recent_incidents(limit)` | `Result<Vec<IncidentSummary>>` | Descarta silenciosamente el JSON que no parsea |
| `latest_incident()` | `Result<Option<IncidentSummary>>` | |
| `record_audit(&record)` | `Result<()>` | |
| `export_history_backup(limit)` | `Result<PathBuf>` | |
| `latest_summary_line()` | `Result<Option<String>>` | |
| `export_path()` | `PathBuf` | Descargas → Documentos → carpeta de datos |
| `load_persistence_baseline()` | `Result<HashMap<String, PersistenceEntry>>` | |
| `replace_persistence_baseline(&entries)` | `Result<()>` | Transaccional; **omite** ítems `Removed` |
| `load_baseline(surface)` | `Result<HashMap<String, WatchedItem>>` | |
| `replace_baseline(surface, &items)` | `Result<()>` | Transaccional; **omite** ítems `Removed` |
| `persistence_entry_key(&entry)` | `String` (función libre) | `entry_kind␟location␟name` — **no incluye el comando**, para que un cambio de comando sea *modificación* y no *eliminación + alta* |

### Reporte e IA

| Función | Notas |
|---|---|
| `report::reports_dir()` | `%LOCALAPPDATA%\RootCauseInspector\reports` |
| `report::build_report(&snap, &hw) -> String` | Markdown completo |
| `report::save_report(&content) -> io::Result<PathBuf>` | `rootcause-YYYYMMDD-HHMMSS.md` |
| `AiAdvisor::new(config)` | |
| `AiAdvisor::summarize_incident(&incident) -> Result<AiIncidentAdvice>` | Falla con mensaje explícito si está desactivada, si falta el endpoint o si falta la variable de entorno |
| `ai::strip_code_fences(&str) -> &str` | Quita ```` ```json ```` que algunos modelos añaden |

## 12. Funciones — transversales

| Función | Archivo | Notas |
|---|---|---|
| `i18n::tr(es, en) -> &'static str` | `i18n.rs` | Traducción local al punto de uso |
| `i18n::set_lang` / `current_lang` | `i18n.rs` | Sobre un `AtomicU8` global |
| `config::config_path(app_name) -> PathBuf` | `config.rs` | Con dos respaldos |
| `config::example_config_json() -> Result<String>` | `config.rs` | |
| `inspector::bytes_to_mb` / `bytes_to_gb` | `inspector.rs` | Divisores binarios (1 048 576 / 1 073 741 824) |
| `Tray::new() -> Option<Self>` | `tray.rs` | `None` si el SO rechaza la bandeja |
| `Tray::poll() -> Option<TrayAction>` | `tray.rs` | Drena el canal de eventos de menú |
| `Tray::set_state(level, label)` | `tray.rs` | Solo toca el SO si algo cambió |

## 13. Comandos de la CLI

| Comando | Flags | Descripción |
|---|---|---|
| `rootcause` | — | Abre la GUI (edición GUI) o muestra la ayuda (edición CLI-only) |
| `rootcause --gui` | — | Abre la GUI explícitamente |
| `rootcause --help` \| `-h` \| `help` | — | Ayuda completa |
| `rootcause --version` \| `-V` \| `version` | — | Nombre y versión |
| `rootcause status` | `--json` | Estado del sistema |
| `rootcause snapshot` | `--output PATH` | Captura completa en JSON |
| `rootcause history [N]` | `--json` | Últimas N capturas |
| `rootcause incidents [N]` | `--json` | Últimos incidentes |
| `rootcause export` | — | Exporta la última captura a archivo |
| `rootcause wpr start` | `--note NOTA` | Inicia captura WPR |
| `rootcause wpr stop` | `--note NOTA` | Detiene y guarda el ETL |
| `rootcause wpr cancel` | — | Cancela sin guardar |
| `rootcause wpr analyze` | — | Resume el último ETL |
| `rootcause autostart` | `--json`, `--accept` | Autoarranque y su baseline |
| `rootcause services` | `--json`, `--accept` | Cambios de servicios |
| `rootcause network` | `--json`, `--deep`, `--accept` | Equipos del segmento |
| `rootcause clean-temp` | `--yes` | Sin `--yes` es simulación |
| `rootcause docker` | `--json`, `--prune-images`, `--prune-cache` | Espacio de Docker |
| `rootcause report` | `--output PATH` | Reporte forense Markdown |
| `rootcause config show` | `--json` | Ruta y configuración efectiva |
| `rootcause config init` | — | Crea el archivo si no existe |
| `rootcause ai explain-latest` | `--json` | Enriquecimiento IA |
| `rootcause kill <PID>` | — | ⚠️ Requiere administrador |
| `rootcause block-ip <IP>` | — | ⚠️ Requiere administrador |
| `rootcause stop-service <nombre>` | — | ⚠️ Requiere administrador. Solo `bits`, `dosvc`, `sysmain`, `wuauserv` |

## 14. Códigos de salida

| Código | Significado |
|---|---|
| `0` | Éxito |
| `1` | Error: comando desconocido, argumento faltante o inválido, fallo del motor, fallo de la acción solicitada |

El programa **no distingue causas por código de salida**: todo error devuelve `1` y el
detalle va a `stderr`. Para automatización robusta conviene usar `--json` y comprobar el
contenido, no solo el código. Registrado como mejora en
[15 · Riesgos](15-risks-and-technical-debt.md).

## 15. Archivos de configuración y datos

| Archivo | Formato | Escribe | Lee |
|---|---|---|---|
| `rootcause-config.json` | JSON | `ConfigManager::save_to_path` | `ConfigManager::load_or_default` |
| `rootcause-history.db` | SQLite | `PersistenceStore` | `PersistenceStore` |
| `rootcause-history-backup.json` | JSON | `export_history_backup` | — |
| `rootcause-agent-state.json` | JSON | `ResilienceMonitor::persist` | `ResilienceMonitor::new` |
| `rootcause-<fecha>.md` | Markdown | `report::save_report` | — |
| `rootcause-snapshot-<fecha>.json` | JSON | `InspectorService::export_snapshot` | — |
| `trace-analysis.json` | JSON | `etl::summarize_exported_etl` | `load_last_trace_analysis` |
| Marcador de reporte diario | Texto | `app::write_last_daily_marker` | `app::read_last_daily_marker` |

## 16. Rutas del sistema de archivos

| Ruta | Contenido |
|---|---|
| `%LOCALAPPDATA%\RootCauseInspector\` | Configuración, base de datos, estado del agente, respaldo |
| `%LOCALAPPDATA%\RootCauseInspector\reports\` | Reportes forenses |
| `Documentos\RootCause\traces\` | Archivos `.etl` |
| `Documentos\RootCause\traces\analysis\` | XML, `summary.txt` y `trace-analysis.json` |
| Carpeta de descargas del usuario | Snapshots exportados (`export_path`) |
| `%TEMP%` | Archivo temporal de la petición IA (se borra tras la llamada) |

Todas se resuelven con el crate `dirs`, con cadenas de respaldo. En el peor caso se usa
el directorio de trabajo actual (`"."`).

## 17. Comandos externos invocados

| Comando | Módulo | Para qué | Obligatorio |
|---|---|---|:--:|
| `powershell` | `windows.rs`, `ai.rs` | Recolección, acciones, toast, IA | ✅ |
| `netstat -ano -n` | `windows.rs` | Conexiones | ✅ |
| `where` | `windows.rs` | Comprobar disponibilidad | ✅ |
| `taskkill` | `windows.rs` | Finalizar procesos | Para esa acción |
| `wpr` | `windows.rs` | Captura ETW | ❌ |
| `tracerpt` | `windows.rs` | Exportar ETL a XML | ❌ |
| `docker` | `docker.rs` | Uso de disco y purgas | ❌ |

Cmdlets de PowerShell usados: `Get-NetRoute`, `Get-NetIPAddress`, `Get-NetNeighbor`,
`Get-WinEvent`, `Get-Service`, `Get-ItemProperty`, `Get-ChildItem`, `Get-ScheduledTask`,
`Get-CimInstance`, `New-NetFirewallRule`, `Stop-Service`, `Invoke-RestMethod`,
`Test-Connection`, `ConvertTo-Json`.

## 18. Mensajes de error

Mensajes que el usuario puede encontrar, con su origen:

| Mensaje | Origen | Causa |
|---|---|---|
| `Error al inicializar el motor de inspección: …` | `cli::init_inspector` | Falló `InspectorService::new` |
| `Comando desconocido: '<x>'` | `cli::run` | Verbo no reconocido |
| `Configuración inválida en <ruta>. Se usan valores por defecto: …` | `ConfigManager::load_or_default` | JSON malformado |
| `Configuración con fallback` (alerta) | `collect_snapshot` | La misma causa, mostrada en la UI |
| `Persistencia con advertencia` (alerta) | `collect_snapshot` | Falló la escritura del historial |
| `Dirección IP no válida: '<x>'` | `windows::block_remote_ip` | La IP no pasó la validación |
| `Nombre de servicio no válido: '<x>'` | `windows::stop_service` | Caracteres no permitidos |
| `wpr.exe no está disponible…` | Funciones WPR | Falta Windows Performance Toolkit |
| `Ya existe una captura WPR activa…` | `start_wpr_general_profile` | Sesión previa sin cerrar |
| `No existe el ETL <ruta>` | `export_etl_with_tracerpt` | Archivo ausente |
| `La integración IA está desactivada en la configuración` | `AiAdvisor::summarize_incident` | `ai.enabled = false` |
| `Falta ai.endpoint en la configuración` | Ídem | Endpoint vacío |
| `No existe la variable de entorno <X> con la API key` | Ídem | Variable no definida |
| `La respuesta del proveedor IA no es JSON válido` | `parse_openai_compatible_response` | Respuesta inesperada |
| `No se encontró choices[0].message.content en la respuesta IA` | Ídem | Formato incompatible |
| `rootcause-service: este binario es un esqueleto de arquitectura.` | `bin/rootcause-service.rs` | Se ejecutó el binario no implementado |

## 19. Atajos de teclado

| Atajo | Acción |
|---|---|
| `F5` | Actualizar ahora |
| `Ctrl+E` | Exportar instantánea |
| `Ctrl+1` … `Ctrl+9` | Tabs Resumen … Historial |
| `Ctrl+0` | Configuración |
| — | Manual y Acerca: solo por clic en la barra lateral |

---

[← 04 · Mapa del código](04-code-map.md) · [Índice](README.md) · [Siguiente: 06 · Explicación profunda →](06-deep-code-explanation.md)
