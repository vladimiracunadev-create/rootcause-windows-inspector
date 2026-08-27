# 19 · Matriz de trazabilidad

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Propósito y cómo leerla

Permite seguir **cualquier funcionalidad desde la interfaz hasta la persistencia y sus
pruebas**, en una sola fila.

Columnas:

| Columna | Contenido |
|---|---|
| **Funcionalidad** | Qué hace el sistema, desde la perspectiva del usuario |
| **Regla de negocio** | La política que gobierna esa funcionalidad |
| **Interfaz / comando** | Dónde la ejecuta el usuario |
| **Módulo** | Archivo principal |
| **Función** | Símbolo concreto |
| **Persistencia** | Dónde queda el dato |
| **Prueba** | Test que la cubre, o ❌ |
| **Documento** | Dónde se explica |
| **Validación** | Estado de verificación |

Estados de validación:

| Estado | Significa |
|---|---|
| ✅ **Verificado** | Comprobado por lectura del código en el commit analizado |
| 🧪 **Con prueba** | Además, cubierto por un test unitario |
| ⚠️ **Sin prueba** | Verificado en código, sin cobertura de pruebas |
| 🔍 **Requiere ejecución** | Necesita Windows real para confirmarse |

---

## 2. Observación del sistema

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Captura del estado global | Cada `refresh_interval_secs` (5 s) o bajo demanda | Tab Resumen · `F5` · `rootcause status` | `services/inspector.rs` | `collect_snapshot` | `snapshots` | ❌ | [06 · §3](06-deep-code-explanation.md#3-inspectorrs--el-ciclo-de-captura) | ⚠️ |
| Métricas globales de CPU y RAM | Lectura directa de `sysinfo` | Tab Resumen | `services/inspector.rs` | `collect_snapshot` | `snapshots.cpu_usage`, `memory_used_gb` | ❌ | [08 · §2](08-data-flow.md#2-de-dónde-provienen-los-datos) | ⚠️ |
| Delta de I/O por proceso | Diferencia contra el muestreo anterior, con `saturating_sub` | Tab Procesos | `services/inspector.rs` | `collect_snapshot` | Solo el agregado | ❌ | [08 · §4.1](08-data-flow.md#41-la-transformación-central-acumulado--delta) | ⚠️ |
| Clasificación de severidad de procesos | Acumulación de penalizaciones; cortes 0–24 / 25–54 / 55+ | Tab Procesos | `services/rules.rs` | `classify_process` | En `alerts_json` si genera alerta | ❌ | [06 · §4.1](06-deep-code-explanation.md#41-classify_process--acumulación-de-indicios) | ⚠️ |
| Proceso temporal con escritura fuerte es crítico | Ruta en `\temp\` (+24) y escritura crítica (+40) | Tab Procesos | `services/inspector.rs` | `collect_snapshot` → `classify_process` | — | 🧪 `proceso_temporal_con_escritura_fuerte_es_critico` | [06 · §4.1](06-deep-code-explanation.md#41-classify_process--acumulación-de-indicios) | 🧪 |
| Línea de comandos bajo demanda | Solo procesos que cumplan criterios, máximo 12 | Tab Procesos | `services/windows.rs` | `batch_process_cmdlines` | En la evidencia del incidente | ❌ | [06 · §3.4](06-deep-code-explanation.md#34-bloque-4--líneas-de-comandos-selectivas) | 🔍 |
| Filtro por severidad | Filtro de interfaz, no altera los datos | Tab Procesos | `src/app.rs` | `draw_tab_processes` | — | ❌ | [04 · §4.7](04-code-map.md) | ⚠️ |
| Sparklines de tendencia | Buffer circular de 60 muestras (~5 min) | Tab Resumen | `src/app.rs` | `sparkline_card`, `metric_history` | Solo en memoria | ❌ | [03 · §10](03-architecture.md#10-manejo-de-estado) | ⚠️ |
| Información de hardware | Se recoge una sola vez al iniciar | Tabs Resumen y Acerca | `services/inspector.rs` | `get_hardware_info` | — | ❌ | [05 · §4.11](05-technical-reference.md) | ⚠️ |
| Veredicto global del sistema | La severidad solo sube, nunca baja | Tab Resumen | `services/rules.rs` | `build_alerts` | `snapshots.alerts_json` | ❌ | [06 · §4.2](06-deep-code-explanation.md#42-build_alerts--prioridad-y-veredicto) | ⚠️ |
| Puntuación de salud | 0–100 con anillo de color | Tab Resumen | `src/app.rs` | `compute_health_score` | — | ❌ | [04 · §4.7](04-code-map.md) | ⚠️ |

## 3. Red

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Conexiones activas por proceso | `netstat -ano -n` correlacionado con PID | Tab Conexiones | `services/network.rs` | `parse_netstat_output` | En la evidencia del incidente | 🧪 `parsea_lineas_tcp_y_udp` | [06 · §9](06-deep-code-explanation.md#9-networkrs--parseo-y-clasificación-de-conexiones) | 🧪 |
| Distinguir IP pública de privada | Lista de exclusión de rangos privados y especiales | Tab Conexiones | `services/network.rs` | `is_public_ip` | — | 🧪 `detecta_ip_publica_correctamente` | [06 · §9.1](06-deep-code-explanation.md#91-is_public_ip) | 🧪 |
| Clasificar riesgo de una conexión | 3 reglas en orden; los navegadores se excluyen | Tab Conexiones | `services/network.rs` | `classify_connection` | — | ❌ | [06 · §9.2](06-deep-code-explanation.md#92-classify_connection--tres-reglas-en-orden) | ⚠️ |
| Descubrir equipos del segmento | Lectura pasiva de la tabla de vecinos | Tab Red · `rootcause network` | `services/netscan.rs` | `scan_from_json` | — | 🧪 `parsea_y_marca_self_y_gateway` | [06 · §10](06-deep-code-explanation.md#10-netscanrs--red-local) | 🧪 |
| JSON de red inválido no rompe nada | Escaneo vacío con limitación anotada | Tab Red | `services/netscan.rs` | `scan_from_json` | — | 🧪 `json_invalido_no_paniquea` | [06 · §10.2](06-deep-code-explanation.md#102-robustez-ante-entrada-inválida) | 🧪 |
| Barrido activo de descubrimiento | Solo bajo demanda; pings al `/24` | Tab Red · `rootcause network --deep` | `services/windows.rs` | `network_scan_raw(true)` | — | ❌ | [06 · §8.2](06-deep-code-explanation.md#82-el-script-de-red) | 🔍 |
| Identificar el fabricante | Prefijo OUI de la MAC | Tab Red | `services/netscan.rs` | `vendor_from_mac` | `baseline.detail` | ❌ | [05 · §10](05-technical-reference.md) | ⚠️ |
| Normalizar la MAC | Forma canónica para poder comparar | — | `services/netscan.rs` | `normalize_mac` | `baseline.entry_key` | 🧪 `normaliza_mac` | [06 · §10](06-deep-code-explanation.md#10-netscanrs--red-local) | 🧪 |
| Bloquear una IP remota | Validación estricta + acciones manuales habilitadas | Tab Conexiones · `rootcause block-ip` | `services/windows.rs` | `block_remote_ip` | `audit_log` | ❌ | [11 · §5.1](11-security.md#51-lo-que-sí-se-valida) | 🔍 |

## 4. Detección de cambios contra línea base

**La capacidad diferencial del producto.** Tres superficies, dos mecanismos.

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| **La primera foto se siembra en silencio** | Sin baseline previa → sembrar y no alertar | Automático | `services/baseline.rs` | `diff_surface` | `baseline` | ❌ | [06 · §6.2](06-deep-code-explanation.md#62-diff_surface--el-algoritmo-paso-a-paso) | ⚠️ |
| **Los cambios son pegajosos** | Se reportan hasta que el usuario acepta | Automático | `services/baseline.rs` | `diff_surface` | — | ❌ | [06 · §6](06-deep-code-explanation.md#6-baselines--el-motor-de-estado-bueno-conocido) | ⚠️ |
| **Los ítems eliminados nunca se siembran** | Guarda contra el bucle de falsa alarma | Al aceptar | `services/persistence.rs` | `replace_baseline`, `replace_persistence_baseline` | `baseline`, `persistence_baseline` | ❌ | [06 · §6.3](06-deep-code-explanation.md#63-la-regla-que-impide-corromper-la-baseline) | ⚠️ |
| Vigilar el autoarranque | Registro `Run`/`RunOnce` + carpetas Startup + tareas no-Microsoft | Tab Autostart · `rootcause autostart` | `services/windows.rs` | `persistence_entries` | `persistence_baseline` | ❌ | [05 · §4.9](05-technical-reference.md) | 🔍 |
| Clasificar cambios de autoarranque | NUEVA / MODIFICADA / ELIMINADA comparando el comando | Tab Autostart | `services/inspector.rs` | `diff_persistence_baseline` | `persistence_baseline` | ❌ | [06 · §3.6](06-deep-code-explanation.md#36-bloque-6--diffs-de-baseline) | ⚠️ |
| Clave estable de autoarranque | `entry_kind␟location␟name` — **sin el comando** | — | `services/persistence.rs` | `persistence_entry_key` | `persistence_baseline.entry_key` | ❌ | [07 · §4.4](07-database.md#44-tabla-persistence_baseline) | ⚠️ |
| Aceptar la baseline de autoarranque | Reemplazo completo + auditoría | Tab Autostart · `rootcause autostart --accept` | `services/inspector.rs` | `accept_persistence_baseline` | `persistence_baseline`, `audit_log` | ❌ | [05 · §8](05-technical-reference.md#8-funciones--capa-de-orquestación) | ⚠️ |
| Vigilar servicios de Windows | Valor comparado: `StartMode` + ruta del binario | `rootcause services` | `services/windows.rs` | `services_baseline_items` | `baseline` (`surface='service'`) | ❌ | [05 · §4.7](05-technical-reference.md) | 🔍 |
| Aceptar la baseline de servicios | Reemplazo completo + auditoría | `rootcause services --accept` | `services/inspector.rs` | `accept_service_baseline` | `baseline`, `audit_log` | ❌ | [05 · §8](05-technical-reference.md#8-funciones--capa-de-orquestación) | ⚠️ |
| Vigilar la red conocida | Clave = MAC; `value` **vacío a propósito** (DHCP no alarma) | Tab Red · `rootcause network` | `services/netscan.rs` | `device_watch_items` | `baseline` (`surface='network-device'`) | 🧪 `watch_item_roundtrip_de_removido` | [06 · §10.3](06-deep-code-explanation.md#103-la-decisión-más-interesante-del-módulo) | 🧪 |
| Aceptar la red conocida | Reemplazo completo + auditoría | Tab Red · `rootcause network --accept` | `services/inspector.rs` | `accept_network_baseline` | `baseline`, `audit_log` | ❌ | [05 · §8](05-technical-reference.md#8-funciones--capa-de-orquestación) | ⚠️ |
| Reconstruir un equipo desaparecido | Desempaquetar `ip␟vendor␟hostname` de la baseline | Tab Red | `services/netscan.rs` | `device_from_watch_item` | — | 🧪 `watch_item_roundtrip_de_removido` | [08 · §4.5](08-data-flow.md#45-empaquetado-y-desempaquetado) | 🧪 |

## 5. Señales de anomalía

Las 17 señales del sistema. Todas emiten un `AnomalyEvent` que, si domina, acaba en un
`IncidentSummary` persistido.

| `kind` | Regla de negocio | Módulo | Función | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|
| `sustained-high-cpu` | Racha ≥ `cpu_sustained_samples` (3) | `anomaly.rs` | `analyze` | ❌ | [06 · §5.2](06-deep-code-explanation.md#52-las-once-señales-por-proceso) | ⚠️ |
| `memory-growth` | Racha ≥ `memory_growth_samples` (2) | `anomaly.rs` | `analyze` | ❌ | Ídem | ⚠️ |
| `aggressive-disk-write` | Racha ≥ `aggressive_write_samples` (2) — compatible con ransomware | `anomaly.rs` | `analyze` | ❌ | Ídem | ⚠️ |
| `multi-destination-outbound` | Destinos públicos ≥ 4 — compatible con mando y control | `anomaly.rs` | `analyze` + `summarize_network` | 🧪 `summarize_network_counts_private_and_public_destinations` | Ídem | 🧪 |
| `local-network-scan` | Destinos privados ≥ 8 — movimiento lateral | `anomaly.rs` | `analyze` + `summarize_network` | 🧪 (parcial, el resumen) | Ídem | 🧪 |
| `suspicious-execution-path` | Ruta con palabra clave sospechosa | `anomaly.rs` | `path_is_suspicious` | 🧪 `analyze_detects_suspicious_temp_process` | Ídem | 🧪 |
| `outside-trusted-baseline` | Fuera de nombres y prefijos confiables | `anomaly.rs` | `is_trusted_process` | ❌ | Ídem | ⚠️ |
| `suspicious-parent-child` | Padre en la lista de LOLBins | `anomaly.rs` | `suspicious_parent_child` | ❌ | Ídem | ⚠️ |
| `rapid-respawn` | Mismo ejecutable, PID distinto, dentro de la ventana | `anomaly.rs` | `detect_respawn` | ❌ | [06 · §5.3](06-deep-code-explanation.md#53-detect_respawn--reconocer-al-que-vuelve) | ⚠️ |
| `repetitive-script-execution` | Misma firma de script ≥ 3 veces | `anomaly.rs` | `detect_repetitive_script` | ❌ | [06 · §5.4](06-deep-code-explanation.md#54-detect_repetitive_script--la-misma-orden-una-y-otra-vez) | ⚠️ |
| `security-control-alteration` | El proceso toca controles de seguridad | `anomaly.rs` | `security_control_score` | ❌ | [06 · §5.2](06-deep-code-explanation.md#52-las-once-señales-por-proceso) | ⚠️ |
| `suspicious-persistence` | Entrada de autoarranque con aspecto sospechoso | `anomaly.rs` | `persistence_event` | ❌ | [05 · §6](05-technical-reference.md#6-identificadores-de-señal-kind) | ⚠️ |
| `persistence-change` | Cambio vs baseline. Alta si nueva/modificada, Media si eliminada | `anomaly.rs` | `persistence_change_event` | ❌ | Ídem | ⚠️ |
| `security-service-disabled` | Servicio de `security_service_names` detenido | `anomaly.rs` | `security_service_event` | ❌ | Ídem | ⚠️ |
| `service-change` | Cambio de `StartMode` o ruta. Score 72/68/45 | `baseline.rs` | `surface_change_event` | ❌ | [06 · §6.4](06-deep-code-explanation.md#64-severidad-de-los-cambios) | ⚠️ |
| `unknown-device` | MAC nueva. **Crítica si es la del gateway** | `netscan.rs` | `new_device_event` | 🧪 `dispositivo_nuevo_genera_evento_y_removido_no` | [06 · §10.4](06-deep-code-explanation.md#104-classify_device--cuándo-es-crítico) | 🧪 |
| `correlated-anomaly` | ≥ 2 señales sobre el mismo contexto; score acotado a 100 | `anomaly.rs` | `correlate_anomalies` | 🧪 `correlation_event_is_generated_for_same_process_context` | [06 · §5.6](06-deep-code-explanation.md#56-correlate_anomalies--el-paso-que-da-valor-real) | 🧪 |

**Cobertura de señales**: 6 de 17 tienen prueba directa o parcial (35 %).

## 6. Incidentes y persistencia

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Derivar el incidente dominante | Prioriza la anomalía más grave; si no hay, alertas críticas | Tab Resumen · `rootcause incidents` | `services/rules.rs` | `derive_incident` | `incidents` | 🧪 `proceso_critico_produce_incidente` | [06 · §4.3](06-deep-code-explanation.md#43-derive_incident--el-incidente-dominante) | 🧪 |
| La anomalía tiene prioridad sobre la alerta | Regla de precedencia | — | `services/rules.rs` | `derive_incident` | — | 🧪 `anomalia_prioriza_incidente_de_riesgo` | Ídem | 🧪 |
| Evitar incidentes duplicados | Compara el fingerprint **solo con el último** | — | `services/persistence.rs` | `persist_incident` | `incidents.fingerprint` | ❌ | [06 · §7.2](06-deep-code-explanation.md#72-persist_incident--el-anti-duplicado) | ⚠️ |
| Retención del historial | 1 000 filas · recorte en cada inserción | — | `services/persistence.rs` | `trim_snapshots` | `snapshots` | ❌ | [07 · §6](07-database.md#6-retención-y-recorte) | ⚠️ |
| Retención de incidentes | 300 filas | — | `services/persistence.rs` | `trim_incidents` | `incidents` | ❌ | Ídem | ⚠️ |
| Comparación A vs B del historial | Deltas de CPU, RAM, I/O y alertas entre dos capturas | Tab Historial | `src/app.rs` | `draw_tab_history` | Lectura de `snapshots` | ❌ | [04 · §4.7](04-code-map.md) | ⚠️ |
| Auditoría de acciones | Toda acción se registra con éxito o fallo | — | `services/persistence.rs` | `record_audit` | `audit_log` | ❌ | [11 · §10](11-security.md#10-registro-y-auditoría) | ⚠️ |
| ⚠️ **La auditoría no se lee desde el producto** | — | — | — | **No existe** | `audit_log` | ❌ | [15 · R-08](15-risks-and-technical-debt.md) | ✅ Confirmado |
| Respaldo del historial | Últimas N filas a JSON | — | `services/persistence.rs` | `export_history_backup` | Archivo JSON | ❌ | [07 · §9](07-database.md#9-respaldo-y-recuperación) | ⚠️ |
| Exportar la captura completa | `SystemSnapshot` serializado | `Ctrl+E` · `rootcause snapshot` | `services/inspector.rs` | `export_snapshot` | Archivo JSON | ❌ | [09 · §2.2](09-apis-and-integrations.md#22-catálogo-de-comandos) | ⚠️ |

## 7. Recursos y limpieza

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Medir carpetas temporales | 4 raíces, máx. 20 000 archivos, top 12 | Tab Temporales | `services/temp_scan.rs` | `scan_temp_overview` | `snapshots.temp_total_mb` | 🧪 `incluye_rutas_clave_de_windows` | [06 · §11.1](06-deep-code-explanation.md#111-el-escaneo-acotado) | 🧪 |
| Clasificar el peso de temporales | Umbrales configurables | Tab Temporales | `services/temp_scan.rs` | `classify_temp_size` | — | 🧪 `clasifica_severidad_de_temporales` | [05 · §10](05-technical-reference.md) | 🧪 |
| 🔴 **Limpiar `%TEMP%`** | **3 guardas: solo `%TEMP%`, solo > 24 h, saltar lo bloqueado y lo de fecha ilegible** | Tab Temporales · `rootcause clean-temp --yes` | `services/temp_scan.rs` | `clean_user_temp` | `audit_log` | ❌ **Sin prueba** | [06 · §11.2](06-deep-code-explanation.md#112-clean_user_temp--tres-guardas-acumulativas) | ⚠️ **Hueco crítico** |
| Simulación de limpieza | Sin `--yes` no borra nada | `rootcause clean-temp` | `services/temp_scan.rs` | `clean_user_temp(dry_run=true)` | — | ❌ | Ídem | ⚠️ |
| Medir el espacio de Docker | `docker system df` | Tab Temporales · `rootcause docker` | `services/docker.rs` | `scan` | — | 🧪 `parse_categories_de_system_df` | [06 · §15](06-deep-code-explanation.md#15-dockerrs--espacio-de-docker) | 🧪 |
| Interpretar los tamaños de Docker | Normaliza B, kB, MB, GB, TB | — | `services/docker.rs` | `parse_size_mb` | — | 🧪 `parse_size_variantes` | Ídem | 🧪 |
| Purgar imágenes colgantes | **Solo** `<none>:<none>` | Tab Temporales · `--prune-images` | `services/docker.rs` | `prune_dangling_images` | — | 🧪 `parse_images_marca_dangling_y_ordena` | Ídem | 🧪 |
| **Los volúmenes nunca se borran** | Contienen datos del usuario | — | `services/docker.rs` | — (ausencia deliberada) | — | ❌ | Ídem | ✅ |

## 8. Acciones sobre el sistema

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Finalizar un proceso | No PID 0/4/propio; no protegido; acciones habilitadas | Tab Procesos · `rootcause kill` | `services/inspector.rs` → `windows.rs` | `terminate_process` | `audit_log` | ❌ | [06 · §3.2](06-deep-code-explanation.md#32-bloque-2--refresco-y-recorrido-de-procesos) | 🔍 |
| Lista de procesos protegidos | 12 procesos críticos de Windows | — | `services/inspector.rs` | `protected_names` | — | ❌ | [11 · §3.1](11-security.md#31-restricciones-que-la-aplicación-añade-por-encima-de-windows) | ⚠️ |
| Detener un servicio | Solo `bits`, `dosvc`, `sysmain`, `wuauserv` | Tab Servicios · `rootcause stop-service` | `services/inspector.rs` → `windows.rs` | `stop_service` | `audit_log` | ❌ | Ídem | 🔍 |
| Validar la IP del firewall | Lista blanca: hex, `.` y `:`, ≤ 45 caracteres | — | `services/windows.rs` | `is_valid_firewall_ip` | — | ❌ | [11 · §5.1](11-security.md#51-lo-que-sí-se-valida) | ⚠️ |
| Interruptor de acciones manuales | `manual_actions_enabled` gobierna las tres | — | `services/inspector.rs` | Las tres acciones | — | ❌ | [10 · §10](10-configuration.md#10-remediation--acciones) | ⚠️ |
| Confirmación de dos pasos | Limpieza, purga de Docker y optimización | Interfaz | `src/app.rs` | Campos `*_confirm` | — | ❌ | [06 · §19.5](06-deep-code-explanation.md#195-confirmaciones-de-dos-pasos) | ⚠️ |

## 9. Modo de precisión ETW/WPR

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Detectar disponibilidad | `where wpr` / `wpa` / `tracerpt` | Tab ETW/WPR | `services/windows.rs` | `wpr_available` y familia | — | ❌ | [05 · §10](05-technical-reference.md) | 🔍 |
| Iniciar captura | Falla si ya hay una activa | Tab ETW/WPR · `rootcause wpr start` | `services/windows.rs` | `start_wpr_general_profile` | Archivo `.etl` | ❌ | [05 · §10](05-technical-reference.md) | 🔍 |
| Detectar grabación activa | Interpreta el texto de `wpr -status` (inglés y español) | — | `services/windows.rs` | `wpr_is_recording` | — | ❌ | [06 · §8.4](06-deep-code-explanation.md#84-wpr_is_recording--heurística-de-texto) | 🔍 **Frágil fuera de esos idiomas** |
| Resumir la traza | XML de `tracerpt` línea a línea | Tab ETW/WPR · `rootcause wpr analyze` | `services/etl.rs` | `summarize_exported_etl` | `trace-analysis.json` | ❌ | [06 · §12](06-deep-code-explanation.md#12-etlrs--resumen-de-trazas) | ⚠️ |
| Reconocer rutas temporales en la traza | Heurística de ruta | — | `services/etl.rs` | `is_temp_executable_path` | — | 🧪 `reconoce_ruta_temporal_ejecutable` | Ídem | 🧪 |
| Clasificar rutas de actualización | `SoftwareDistribution`, `DeliveryOptimization` | — | `services/etl.rs` | `categorize_path` | — | 🧪 `clasifica_actualizacion` | Ídem | 🧪 |
| Extraer IPs públicas de la traza | Regex compilada una vez + `is_public_ip` | — | `services/etl.rs` | `extract_public_ips` | — | ❌ | [06 · §12.3](06-deep-code-explanation.md#123-la-regex-compilada-una-sola-vez) | ⚠️ |

## 10. Salud del propio agente

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Heartbeat | Persistido como mucho cada 15 s | Automático | `services/resilience.rs` | `heartbeat` | `rootcause-agent-state.json` | ❌ | [06 · §13](06-deep-code-explanation.md#13-resiliencers--salud-del-propio-agente) | ⚠️ |
| Detectar cierre abrupto | `clean_shutdown = false` al arrancar; solo `Drop` lo pone en `true` | Tab Resumen | `services/resilience.rs` | `new` + `Drop` | Archivo de estado | ❌ | [06 · §13.1](06-deep-code-explanation.md#131-el-mecanismo-de-detección-de-cierre-abrupto) | ⚠️ |
| Backoff recomendado | ≥ 3 cierres abruptos en 600 s. **Informativo, no restrictivo** | Tab Resumen · `status --json` | `services/resilience.rs` | `prune_old_timestamps` | Archivo de estado | 🧪 `prune_descarta_timestamps_viejos` | [06 · §13.2](06-deep-code-explanation.md#132-el-backoff) | 🧪 |
| Integridad de configuración | Huella FNV-1a; si cambia, agente degradado | Tab Resumen | `services/resilience.rs` | `fingerprint_of_file` | `audit_log` | 🧪 `fingerprint_es_estable_para_el_mismo_texto` | [06 · §13.3](06-deep-code-explanation.md#133-la-huella-de-configuración) | 🧪 ⚠️ **No criptográfica** |

## 11. Configuración, interfaz e integraciones

| Funcionalidad | Regla de negocio | Interfaz / comando | Módulo | Función | Persistencia | Prueba | Documento | Validación |
|---|---|---|---|---|---|---|---|---|
| Configuración tolerante a fallos | JSON inválido → valores por defecto + alerta | `rootcause config show` | `src/config.rs` | `load_or_default` | `rootcause-config.json` | ❌ | [06 · §2.1](06-deep-code-explanation.md#21-tres-niveles-de-tolerancia) | ⚠️ |
| Compatibilidad con configuraciones antiguas | Todo campo con `#[serde(default)]` | — | `src/config.rs` | Atributos de serde | — | ❌ | [06 · §2.2](06-deep-code-explanation.md#22-el-cuarto-nivel-serdedefault-en-todos-los-campos) | ⚠️ |
| Valores por defecto coherentes | Crítico > advertencia; IA apagada | — | `src/config.rs` | Las 37 funciones `default_*` | — | 🧪 `valores_por_defecto_son_razonables` | [10 · §14](10-configuration.md#14-archivo-de-configuración-completo-por-defecto) | 🧪 |
| Guardar la configuración sin reiniciar | Persiste y actualiza el estado interno | Tab Configuración | `services/inspector.rs` | `save_config` | `rootcause-config.json` | ❌ | [05 · §8](05-technical-reference.md#8-funciones--capa-de-orquestación) | ⚠️ |
| Interfaz bilingüe | Traducción local al punto de uso | Tab Configuración | `src/i18n.rs` | `tr` | `ui.language` | 🧪 `tr_respeta_el_idioma_activo` | [06 · §17](06-deep-code-explanation.md#17-i18nrs--traducción-local-al-punto-de-uso) | 🧪 |
| Persistencia del idioma | Round-trip `Lang` ↔ `u8`, con respaldo a español | — | `src/i18n.rs` | `Lang::from_u8` | — | 🧪 `lang_roundtrip_u8` | Ídem | 🧪 |
| Tres modos de tema | `windows` sigue al sistema | Tab Configuración | `src/app.rs` | `set_theme`, `system_prefers_dark` | `ui.theme` | ❌ | [04 · §4.7](04-code-map.md) | ⚠️ |
| Reporte forense | Markdown archivable con marca de tiempo | Botón · `rootcause report` | `services/report.rs` | `build_report`, `save_report` | Archivo `.md` | ❌ | [06 · §16](06-deep-code-explanation.md#16-reportrs--reporte-forense) | ⚠️ |
| Reporte diario automático | Al cambiar el día, si `ui.daily_report` | Automático | `src/app.rs` | `maybe_generate_daily_report` | Archivo marcador | ❌ | [06 · §19.6](06-deep-code-explanation.md#196-el-reporte-diario) | ⚠️ |
| Icono de bandeja por severidad | Solo toca el sistema si algo cambió | Bandeja | `services/tray.rs` | `set_state` | — | ❌ | [06 · §18](06-deep-code-explanation.md#18-trayrs--icono-de-bandeja) | 🔍 |
| Notificación emergente | Solo en `Critical`, con enfriamiento de 90 s | Automático | `services/windows.rs` | `show_toast_notification` | — | ❌ | [11 · §8.2](11-security.md#82-inyección-de-comandos--un-punto-real) | 🔴 **Ver R-01** |
| Contrato de integración | `StatusJson`, proyección estable y reducida | `rootcause status --json` | `src/cli.rs` | `StatusJson::from_snapshot` | — | ❌ | [09 · §2.2](09-apis-and-integrations.md#22-catálogo-de-comandos) | ⚠️ |
| Enriquecimiento con IA | Apagado por defecto; 3 verificaciones previas | `rootcause ai explain-latest` | `services/ai.rs` | `summarize_incident` | `incidents.payload_json` | ❌ | [06 · §14](06-deep-code-explanation.md#14-airs--adaptador-opcional) | ⚠️ |
| Tolerancia a respuestas con bloque Markdown | Desenvolver ```` ```json ```` | — | `services/ai.rs` | `strip_code_fences` | — | 🧪 `remueve_code_fences` | [06 · §14.3](06-deep-code-explanation.md#143-robustez-del-parseo-de-respuesta) | 🧪 |
| Barra de estado en VS Code | Consume 4 de los 24 campos de `StatusJson` | Extensión | `vscode-extension/src/extension.ts` | `fetchStatus` | — | ❌ | [09 · §4](09-apis-and-integrations.md#4-extensión-de-vs-code) | 🔍 |
| Módulo PowerShell | 9 cmdlets sobre el binario | `Import-Module` | `packaging/powershell/RootCause.psm1` | 9 funciones | — | ❌ | [09 · §3](09-apis-and-integrations.md#3-módulo-powershell) | 🔍 |

## 12. Trazabilidad de los requisitos formales

El repositorio mantiene dos requisitos de seguridad formalizados en `docs/requirements/`.

| Requisito | Alcance declarado | Implementación verificada | Estado |
|---|---|---|---|
| **REQ-SEC-001** — Detección de comportamiento anómalo y posible actividad maliciosa | Heurísticas, correlación de señales, evidencia técnica y sugerencias de mitigación | 17 tipos de señal en `anomaly.rs`, `baseline.rs` y `netscan.rs`; correlación en `correlate_anomalias`; evidencia en `IncidentEvidence`; recomendación en cada evento | ✅ **V1 implementada.** Cobertura de pruebas parcial (6/17 señales) |
| **REQ-SEC-002** — Autoprotección y resiliencia del agente | Heartbeat local, detección de cierre abrupto, integridad de configuración, backoff, exposición en interfaz y consola | `resilience.rs` completo; expuesto en `AgentHealth`, en el tab Resumen y en `status --json` | ✅ **Base inicial implementada.** Limitaciones: la huella no es criptográfica y el backoff es informativo |

**Coherencia con la declaración del producto**: el `README.md` describe ambos requisitos
como implementaciones "iniciales y honestas" que "aún no prometen invulnerabilidad ni un
supervisor persistente de nivel servicio". **El código respalda esa descripción.**

## 13. Trazabilidad amenaza → detección

Resumen de `docs/DETECCION_AMENAZAS.md`, contrastado con el código.

| Familia de amenaza | Señal que la haría visible | Verificado en código | Límite honesto |
|---|---|:--:|---|
| Ransomware | `aggressive-disk-write` | ✅ | Detecta el patrón de escritura, **no impide el cifrado** |
| Minería no autorizada | `sustained-high-cpu` | ✅ | Indistinguible de una carga legítima intensa sin más contexto |
| Persistencia | `persistence-change`, `suspicious-persistence` | ✅ | Solo las superficies vigiladas: `Run`/`RunOnce`, Startup y tareas |
| Secuestro de binario de servicio | `service-change` | ✅ | Compara `StartMode` + ruta, **no el hash del binario** |
| Desactivación de controles de seguridad | `security-service-disabled`, `security-control-alteration` | ✅ | Solo los 4 servicios de la lista configurable |
| Mando y control | `multi-destination-outbound` | ✅ | Cuenta destinos, **no inspecciona el contenido** |
| Movimiento lateral | `local-network-scan` | ✅ | Se basa en `netstat`, no en captura de paquetes |
| Uso de binarios legítimos como vector | `suspicious-parent-child` | ✅ | Lista de padres configurable; genera falsos positivos por diseño |
| Ejecución desde rutas de usuario | `suspicious-execution-path` | ✅ | Heurística de palabras clave |
| Intruso o punto de acceso pirata en la red | `unknown-device` | ✅ | Descubre quién está cerca, **no inspecciona su tráfico** |
| Malware con firma conocida | ❌ Fuera de alcance | ✅ | Declarado: eso lo hace el antivirus |
| Rootkit de kernel | ❌ Fuera de alcance | ✅ | Declarado: no hay driver |
| Exfiltración por canales no observados | ❌ Fuera de alcance | ✅ | Declarado |

**Verificación de coherencia**: las 10 detecciones que el documento de producto declara
existen realmente en el código con el `kind` indicado, y las 3 exclusiones también están
declaradas. **No se encontró ninguna afirmación del documento sin respaldo en el código.**

## 14. Resumen de cobertura

| Área | Funcionalidades | Con prueba | Cobertura |
|---|---:|---:|---:|
| Observación del sistema | 11 | 4 | 36 % |
| Red | 9 | 5 | 56 % |
| Detección de cambios (baseline) | 12 | 7 | 58 % |
| Señales de anomalía | 17 | 6 | 35 % |
| Incidentes y persistencia | 10 | 2 | 20 % |
| Recursos y limpieza | 8 | 5 | 63 % |
| Acciones sobre el sistema | 6 | 2 | 33 % |
| Modo de precisión | 7 | 2 | 29 % |
| Salud del agente | 4 | 2 | 50 % |
| Configuración e integraciones | 17 | 5 | 29 % |
| **Total** | **101** | **40** | **40 %** |

> 📌 Cifras **posteriores** a la corrección de hallazgos, que añadió 11 tests (37 en
> total). Antes de esa pasada la cobertura era del 31 %, con las acciones sobre el
> sistema y el motor de baseline al 0 %.

> Las cifras cuentan funcionalidades **cubiertas por alguna prueba**, no líneas de código.
> No sustituyen a una medición de cobertura real, que el proyecto no realiza.

### 14.1 Lecturas del cuadro

**Las tres áreas mejor cubiertas** —recursos (63 %), red (56 %) y salud del agente (50 %)—
comparten un rasgo: su lógica está en **funciones puras**, separadas de la ejecución. Es la
consecuencia directa del patrón que estrenó `netscan.rs`.

**Las acciones sobre el sistema siguen siendo el hueco de mayor riesgo.** Ya está
cubierta la validación de IP del firewall, pero **`clean_user_temp` —la única operación
que destruye datos del usuario— sigue sin una sola prueba.** Es la primera que hay que
escribir.

**La observación del sistema subió del 9 % al 36 %** al cubrir `classify_process`, que
fija la severidad de todos los procesos. El resto de esa área depende de `sysinfo` y de
Windows, difíciles de probar sin ejecutar.

Plan priorizado en [12 · §13](12-testing-and-quality.md#13-plan-de-pruebas-recomendado).

---

[← 18 · Guía para un nuevo desarrollador](18-new-developer-guide.md) · [Índice](README.md)
