# 06 · Explicación profunda del código

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

Este documento explica **cómo funciona por dentro** cada módulo relevante: su objetivo,
sus entradas y salidas, su flujo interno, sus decisiones condicionales, sus reglas de
negocio y sus casos límite.

Los fragmentos de código son mínimos y se incluyen solo cuando el texto no basta. Siempre
se indica archivo y símbolo.

## Índice

1. [`main.rs` — arranque y despacho](#1-mainrs--arranque-y-despacho)
2. [`config.rs` — configuración tolerante a fallos](#2-configrs--configuración-tolerante-a-fallos)
3. [`inspector.rs` — el ciclo de captura](#3-inspectorrs--el-ciclo-de-captura)
4. [`rules.rs` — clasificación, alertas e incidentes](#4-rulesrs--clasificación-alertas-e-incidentes)
5. [`anomaly.rs` — heurísticas con memoria](#5-anomalyrs--heurísticas-con-memoria)
6. [`baseline.rs` — el motor de "estado bueno conocido"](#6-baselines--el-motor-de-estado-bueno-conocido)
7. [`persistence.rs` — el repositorio SQLite](#7-persistencers--el-repositorio-sqlite)
8. [`windows.rs` — la frontera con el sistema](#8-windowsrs--la-frontera-con-el-sistema)
9. [`network.rs` — parseo y clasificación de conexiones](#9-networkrs--parseo-y-clasificación-de-conexiones)
10. [`netscan.rs` — red local](#10-netscanrs--red-local)
11. [`temp_scan.rs` — medir y limpiar temporales](#11-temp_scanrs--medir-y-limpiar-temporales)
12. [`etl.rs` — resumen de trazas](#12-etlrs--resumen-de-trazas)
13. [`resilience.rs` — salud del propio agente](#13-resiliencers--salud-del-propio-agente)
14. [`ai.rs` — adaptador opcional](#14-airs--adaptador-opcional)
15. [`docker.rs` — espacio de Docker](#15-dockerrs--espacio-de-docker)
16. [`report.rs` — reporte forense](#16-reportrs--reporte-forense)
17. [`i18n.rs` — traducción local al punto de uso](#17-i18nrs--traducción-local-al-punto-de-uso)
18. [`tray.rs` — icono de bandeja](#18-trayrs--icono-de-bandeja)
19. [`app.rs` — la interfaz gráfica](#19-apprs--la-interfaz-gráfica)
20. [`cli.rs` — la consola](#20-clirs--la-consola)

---

## 1. `main.rs` — arranque y despacho

**Objetivo**: decidir en qué modo corre el proceso y, si es GUI, construir la ventana.

**Entrada**: `std::env::args()`. **Salida**: código de salida del proceso, o una ventana.

### 1.1 La regla de despacho

```rust
if args.len() > 1 && args[1] != "--gui" {
    std::process::exit(cli::run(&args[1..]));
}
```

Tres caminos posibles:

| Invocación | Resultado |
|---|---|
| `rootcause` | Cae al bloque GUI |
| `rootcause --gui` | Cae al bloque GUI (la condición es falsa por el segundo término) |
| `rootcause <cualquier otra cosa>` | CLI, y el proceso termina ahí mismo |

**Caso límite relevante**: en la edición CLI-only, el bloque GUI no existe. El
`#[cfg(not(feature = "gui"))]` toma el control y muestra la ayuda. Es decir, el mismo
código fuente produce dos comportamientos distintos para `rootcause` sin argumentos, y
ambos son correctos para su edición.

### 1.2 `work_area_points` — por qué existe

La aplicación quiere abrirse ocupando la pantalla útil. El flag `maximized` de eframe 0.27
no se honra de forma fiable en este backend (comentado en el propio código), pero
`with_inner_size` sí. El problema es que ese tamaño se expresa en **puntos lógicos**,
mientras que `SPI_GETWORKAREA` devuelve **píxeles físicos**.

La solución es un cociente:

```rust
let dpi = unsafe { GetDpiForSystem() }.max(96);
let scale = dpi as f32 / 96.0;
let work_w = (rect.right - rect.left) as f32 / scale;
```

Ambas llamadas son coherentes entre sí respecto al estado de conciencia de DPI del
proceso, así que el cociente da puntos válidos tanto al 100 % como al 150 % o 200 %.
Después se resta el grosor aproximado de la barra de título y los bordes (16 y 48 puntos)
para que la ventana **entera** quepa con la esquina en (0,0), y se acota con `clamp` entre
760–3200 y 560–2000.

**Caso límite**: si `SystemParametersInfoW` falla, devuelve `None` y el llamador usa
1200×700, un tamaño que cabe incluso en portátiles de 1366×768.

### 1.3 `rootcause_icon` — dibujar en vez de decodificar

El icono de la ventana se genera píxel a píxel: para cada uno de los 64×64 píxeles se
calcula la distancia al centro y se pinta azul de marca si cae sobre uno de los dos
anillos (radios 26 y 13, grosor 3) o sobre el punto central (radio 4); si no, fondo
oscuro. **Motivo**: evita añadir una dependencia de decodificación de imágenes solo para
mostrar un icono.

## 2. `config.rs` — configuración tolerante a fallos

**Objetivo**: que una configuración ausente, parcial o rota **nunca** impida arrancar.

### 2.1 Tres niveles de tolerancia

`ConfigManager::load_or_default` devuelve `(Self, Option<String>)` — nunca `Result`. Los
tres caminos de error se resuelven todos con valores por defecto:

| Situación | Qué devuelve | Advertencia |
|---|---|---|
| Archivo leído y parseado | Configuración del usuario | `None` |
| Archivo con JSON inválido | Configuración por defecto | `Some("Configuración inválida en <ruta>…")` |
| Archivo no existe | Configuración por defecto | `None` — es el caso normal en la primera ejecución |
| Error de lectura (permisos, disco) | Configuración por defecto | `Some("No se pudo leer <ruta>…")` |

La advertencia viaja hasta `collect_snapshot`, que la convierte en una `Alert` de severidad
`Warning` con la pista *"Corrige el JSON o genera un archivo limpio con
`rootcause config init`"*. El usuario ve el problema sin que el producto deje de funcionar.

### 2.2 El cuarto nivel: `#[serde(default)]` en todos los campos

Cada campo lleva `#[serde(default = "…")]` o `#[serde(default)]`. La consecuencia práctica
es que **un archivo de configuración de una versión anterior sigue cargando**: los campos
que no existían toman su valor por defecto en lugar de provocar un error de parseo.

Esto es lo que hace que añadir un campo nuevo —como `watch_network_devices` en la versión
0.19— sea una operación sin migración.

### 2.3 Resolución de la ruta

```rust
dirs::data_local_dir()
    .or_else(dirs::data_dir)
    .unwrap_or_else(|| PathBuf::from("."))
    .join(resolved_app)
    .join(DEFAULT_CONFIG_FILE)
```

Cadena de tres respaldos. En el peor caso escribe junto al ejecutable. Además, si
`app_name` llega vacío se sustituye por `DEFAULT_APP_DIR`, evitando crear la configuración
directamente en la raíz de datos del usuario.

## 3. `inspector.rs` — el ciclo de captura

Es el módulo más importante para entender el sistema. `collect_snapshot` tiene ~280 líneas
y se explica aquí bloque a bloque.

### 3.1 Bloque 1 — heartbeat antes que nada

```rust
let heartbeat_audits = self.resilience_monitor.heartbeat().unwrap_or_default();
for record in &heartbeat_audits { let _ = self.store.record_audit(record); }
```

**Por qué primero**: la evidencia de que el agente estaba vivo debe existir aunque el
resto de la captura falle. Nótese el doble descarte de errores (`unwrap_or_default` y
`let _ =`): un fallo de heartbeat no puede impedir un diagnóstico.

### 3.2 Bloque 2 — refresco y recorrido de procesos

`self.system.refresh_all()` y `self.networks.refresh(true)` actualizan los datos de
`sysinfo`. Después, para cada proceso vivo:

1. Se extraen PID, nombre, ruta, PID padre, memoria, CPU y uso de disco acumulado.
2. **Se calcula el delta de I/O** contra la muestra anterior:

```rust
let baseline = self.process_baselines.entry(pid).or_default();
let read_delta = disk_usage.total_read_bytes.saturating_sub(baseline.read_total_bytes);
```

`saturating_sub` es esencial: si un PID se reutiliza para un proceso nuevo, el total
acumulado puede ser **menor** que el guardado, y una resta normal desbordaría.

3. Se clasifica con `rules::classify_process`.
4. Se decide si el proceso puede terminarse (`can_terminate_process`).

**Regla de negocio en `can_terminate_process`**: devuelve `false` en tres casos —
(a) el PID es `0`, `4` (System) o el del propio proceso; (b) el nombre en minúsculas está
en `protected_names` (12 procesos críticos de Windows); (c) la ruta empieza por
`c:\windows\system32` **y además** el nombre contiene `svchost`. Es una salvaguarda **de
la aplicación**, adicional a la de Windows.

### 3.3 Bloque 3 — purga y ordenación

```rust
self.process_baselines.retain(|pid, _| active_pids.contains(pid));
```

Evita que el mapa crezca indefinidamente con PIDs muertos.

La ordenación es en cascada de cuatro criterios: severidad descendente → escritura →
memoria → CPU. Usa `total_cmp` en lugar de `partial_cmp`, lo que evita tener que
manejar el caso `NaN` con un `unwrap`.

### 3.4 Bloque 4 — líneas de comandos selectivas

Este bloque merece atención porque es donde el diseño equilibra información y coste.
Pedir la línea de comandos de un proceso es caro (requiere una consulta CIM). Por eso
solo se piden las de los procesos que lo justifican:

| Criterio | Umbral |
|---|---|
| Severidad crítica | — |
| Escritura del intervalo | > 20 MB |
| CPU | ≥ 70 % del umbral `cpu_sustained_percent` |
| Ruta contiene | `\temp\` o `\downloads\` |
| Nombre contiene | `powershell`, `cmd.exe`, `wscript`, `cscript`, `mshta`, `python` |

Y de los que pasan el filtro, **como máximo 12** (`.take(12)`). Después, una única llamada
a `windows::batch_process_cmdlines` resuelve todas de golpe.

**Consecuencia**: un proceso sin línea de comandos en la salida no es sospechoso — es que
no cumplía ninguno de esos criterios.

### 3.5 Bloque 5 — recolección del resto

Seis llamadas al sistema, todas con absorción de error:

```rust
let connections = match windows::netstat() {
    Ok(output) => network::parse_netstat_output(&output, &process_names, &process_paths),
    Err(_) => Vec::new(),
};
```

El patrón se repite con `unwrap_or_default()` para red local, temporales, eventos,
servicios y autoarranque. **Ninguna de estas fuentes puede tumbar la captura.**

### 3.6 Bloque 6 — diffs de baseline

Aquí ocurre la parte forense. Tres superficies, dos mecanismos:

```mermaid
flowchart LR
    A["persistence_entries()"] --> B["detect_persistence_changes()"]
    B --> C["diff_persistence_baseline()<br/>tabla persistence_baseline"]
    D["services_baseline_items()"] --> E["detect_service_changes()"]
    E --> F["baseline::diff_surface()<br/>tabla baseline · surface='service'"]
    G["network_scan_raw()"] --> H["detect_network_changes()"]
    H --> I["annotate_network_changes()"]
    I --> F2["baseline::diff_surface()<br/>tabla baseline · surface='network-device'"]
```

**Por qué autoarranque usa su propio camino.** Es histórico: la baseline de persistencia
llegó en la versión 0.12 con su tabla propia, y el motor genérico se extrajo en la 0.13.
Ambos implementan exactamente el mismo algoritmo. El valor comparado difiere: para
autoarranque es `entry.command`, para el motor genérico es `item.value`. La clave también:
`persistence_entry_key` compone `entry_kind␟location␟name` **sin incluir el comando**,
precisamente para que un cambio de comando se clasifique como *modificación* y no como
*eliminación + alta*.

**El contrato de la primera foto**, idéntico en ambos:

```rust
if baseline.is_empty() {
    let _ = self.store.replace_persistence_baseline(entries);
    return false;   // ← devuelve false: NO hay baseline previa contra la que comparar
}
```

Ese `false` es lo que impide que la primera ejecución genere una avalancha de alertas.

**Caso límite importante**: si `load_persistence_baseline` devuelve `Err`, la función
devuelve `false` **sin sembrar**. Ante un fallo de base de datos, el sistema no reporta
cambios en lugar de reportar cambios falsos. Es la elección correcta, pero significa que
un problema persistente de SQLite deja la detección de cambios silenciosamente ciega.

### 3.7 Bloque 7 — anomalías y reordenación

```rust
let mut anomalies = self.anomaly_tracker.analyze(DetectionInput { … });
let mut change_events = persistence_change_events;
change_events.extend(service_change_events);
change_events.extend(network_change_events);
if !change_events.is_empty() {
    anomalies.extend(change_events);
    anomalies.sort_by(|l, r| r.severity.cmp(&l.severity)
        .then_with(|| r.score.cmp(&l.score))
        .then_with(|| l.kind.cmp(&r.kind)));
}
```

La reordenación tiene un motivo explícito en el comentario del código: que un cambio de
alta severidad **no quede fuera** del recorte de alertas por haber llegado después. El
tercer criterio (`kind` ascendente) garantiza orden determinista ante empates, lo que hace
que la salida sea reproducible.

### 3.8 Bloque 8 — alertas, salud, traza e incidente

```rust
let mut alerts = rules::build_alerts(AlertBuildInputs { … }, &mut overview, max_alerts);
```

Después se aplican dos post-procesos que pueden añadir más alertas y ajustar el veredicto:
`apply_agent_health_to_snapshot` (si el agente está degradado) y
`apply_trace_analysis_to_snapshot` (si hay hallazgos en la última traza).

Finalmente, `rules::derive_incident` decide si hay incidente. Si lo hay, se persiste — y
`persist_incident` puede devolver `false` si el fingerprint repite el del anterior, en cuyo
caso simplemente no se inserta nada.

### 3.9 Bloque 9 — persistencia con error visible

```rust
if let Err(error) = self.store.persist_snapshot(&snapshot, history_limit) {
    snapshot.alerts.push(Alert { severity: Warning, title: "Persistencia con advertencia", … });
}
```

El error **no se propaga**: se convierte en información para el usuario. Este es el patrón
de manejo de errores más característico del proyecto.

## 4. `rules.rs` — clasificación, alertas e incidentes

### 4.1 `classify_process` — acumulación de indicios

Función pura de cinco entradas y una salida de cuatro valores. Pesos exactos:

| Condición | Peso | Motivo generado |
|---|---:|---|
| `cpu >= cpu_critical_percent` | +35 | "CPU alto (X %)" |
| `cpu >= cpu_warning_percent` | +18 | "CPU sostenido (X %)" |
| `memory >= memory_critical_mb` | +28 | "Memoria elevada (X MB)" |
| `memory >= memory_warning_mb` | +14 | "Memoria moderada-alta (X MB)" |
| `write >= io_write_critical_mb` | +40 | "Escritura intensa (X MB en el intervalo)" |
| `write >= io_write_warning_mb` | +20 | "Escritura perceptible (X MB)" |
| Ruta contiene `\temp\` o `\appdata\local\temp\` | +24 | "Ejecutable lanzado desde carpeta temporal" |
| Nombre contiene `update`, `installer`, `setup`, `msiexec`, `trustedinstaller`, `dism` | +12 | "Patrón de actualización/instalación detectado" |

Los tres primeros grupos son excluyentes entre sí (`if`/`else if`), los dos últimos son
aditivos. Máximo teórico: 35 + 28 + 40 + 24 + 12 = **139**.

Corte de severidad: `0..=24` Healthy · `25..=54` Warning · `55..` Critical.

**Regla de negocio clave**: un proceso puede ser crítico **sin superar ningún umbral
crítico individual**. CPU sostenido (18) + memoria moderada (14) + escritura perceptible
(20) + ruta temporal (24) = 76 → Critical. Eso es intencional: el producto busca
acumulación de indicios, no un disparador único.

**Categoría** (cuatro valores, evaluados en orden):
1. Ruta con `\temp\` → `"Temporal / instalador"`
2. Ruta con `\windows\softwaredistribution` o nombre con `update` → `"Actualización / mantenimiento"`
3. Ruta que empieza por `c:\windows` → `"Sistema operativo"`
4. Resto → `"Aplicación de usuario"`

**Caso límite**: si no se acumuló ningún motivo, se inserta `"Sin presión relevante en
esta muestra"` para que la interfaz nunca muestre una celda vacía.

### 4.2 `build_alerts` — prioridad y veredicto

Recibe `overview` por `&mut` y **lo muta**: es donde se fija el veredicto global del
sistema. El orden de evaluación es el orden de prioridad:

```mermaid
flowchart TD
    A["¿Hay anomalías?"] -->|sí| A1["veredicto = severidad de la primera<br/>razón = su hipótesis de causa<br/>+ hasta 3 alertas"]
    A -->|no| B
    A1 --> B["¿Hay proceso Critical?"]
    B -->|sí| B1["veredicto = Critical<br/>+ 1 alerta"]
    B -->|no| C
    B1 --> C["¿Hay conexión Critical?"]
    C -->|sí| C1["si veredicto < Critical, subirlo<br/>+ 1 alerta"]
    C -->|no| D
    C1 --> D["¿Hay temporal Critical?"]
    D -->|sí| D1["si veredicto < Warning, subirlo<br/>+ 1 alerta"]
    D -->|no| E
    D1 --> E["Servicios wuauserv/BITS/DoSvc corriendo"]
    E --> F["¿Falta WPR?"]
    F --> G["¿Lista vacía?"]
    G -->|sí| G1["veredicto = Healthy<br/>+ alerta 'Estado estable'"]
    G -->|no| H["truncate(max_alerts)"]
    G1 --> H
```

**Detalle sutil**: las comparaciones son `if overview.primary_severity < Severity::Critical`,
no asignaciones incondicionales. Gracias a que `Severity` deriva `Ord`, el veredicto solo
**sube**, nunca baja. Una anomalía crítica no queda pisada por una conexión de advertencia
evaluada después.

**Caso límite**: si tras todo el recorrido no hay ninguna alerta, se fuerza el veredicto a
`Healthy` y se inserta una alerta de estado estable. La UI nunca muestra una lista vacía
sin explicación.

### 4.3 `derive_incident` — el incidente dominante

Prioriza la primera anomalía (que, tras la ordenación, es la más grave). Toma hasta 5
anomalías para construir `probable_causes`, deduplicando. Si no hay anomalías, recurre a
las alertas críticas. Devuelve `None` si no hay nada reportable — y en ese caso el
snapshot queda con `incident: None` y no se inserta nada en la tabla `incidents`.

## 5. `anomaly.rs` — heurísticas con memoria

**Objetivo**: detectar lo que una sola muestra no puede revelar.

**Entrada**: `DetectionInput` con instante, procesos, conexiones, servicios, entradas de
autoarranque y configuración. **Salida**: `Vec<AnomalyEvent>`.

### 5.1 El estado que hace posible la detección

```rust
pub struct AnomalyTracker {
    process_history: HashMap<u32, ProcessHistory>,      // rachas por PID
    respawn_history: HashMap<String, RespawnState>,     // por ruta normalizada
    script_history: HashMap<String, ScriptState>,       // por firma de script
}
```

`ProcessHistory` guarda `last_memory_mb` y tres contadores de racha: `high_cpu_streak`,
`memory_growth_streak`, `aggressive_write_streak`.

**Mecánica de racha** (idéntica para las tres):

```rust
if process.cpu_percent >= config.cpu_sustained_percent {
    history.high_cpu_streak = history.high_cpu_streak.saturating_add(1);
} else {
    history.high_cpu_streak = 0;   // ← se reinicia a la primera muestra por debajo
}
```

El reinicio a cero es la regla de negocio importante: **la racha exige muestras
consecutivas**. Un pico aislado de CPU no dispara nada; tres seguidos, sí. Es lo que
distingue "el equipo está ocupado" de "algo está corriendo sostenidamente".

### 5.2 Las once señales por proceso

Para cada proceso de la muestra se evalúan, en este orden:

| # | Señal | Disparador | Score |
|---|---|---|---|
| 1 | `sustained-high-cpu` | racha CPU ≥ `cpu_sustained_samples` | `min(42 + 8·racha, 88)` |
| 2 | `memory-growth` | racha de crecimiento ≥ `memory_growth_samples` | `min(46 + 8·racha, 86)` |
| 3 | `aggressive-disk-write` | racha de escritura ≥ `aggressive_write_samples` | `min(50 + 8·racha, 92)` |
| 4 | `multi-destination-outbound` | destinos públicos únicos ≥ `public_destination_count` | `min(56 + 4·destinos, 90)` |
| 5 | `suspicious-execution-path` | `path_is_suspicious` | variable, mayor si es `\temp\` o `\downloads\` |
| 6 | `outside-trusted-baseline` | `!is_trusted_process` y otras condiciones | variable |
| 7 | `suspicious-parent-child` | padre en `suspicious_parent_names` | variable |
| 8 | `rapid-respawn` | `detect_respawn` | `58 + 6·reapariciones` |
| 9 | `repetitive-script-execution` | `detect_repetitive_script` | `54 + 4·repeticiones` |
| 10 | `security-control-alteration` | `security_control_score` | variable |
| 11 | `local-network-scan` | destinos privados únicos ≥ `local_scan_destination_count` | `min(52 + 3·destinos, 88)` |

Un mismo proceso puede disparar varias a la vez — y eso es precisamente lo que alimenta la
correlación.

### 5.3 `detect_respawn` — reconocer al que vuelve

```rust
if state.last_pid != process.pid && now - state.last_seen <= window {
    state.rapid_respawns = state.rapid_respawns.saturating_add(1);
} else if now - state.last_seen > window {
    state.rapid_respawns = 0;
}
```

La clave es `normalize_exe_key`: identifica al proceso por su **ruta normalizada**, no por
su PID. Si la misma ruta aparece con un PID distinto dentro de la ventana
(`respawn_window_secs`, 180 s por defecto), es que el proceso murió y volvió. Superado
`respawn_count` (2 por defecto), se emite la señal.

**Por qué importa**: el respawn rápido es el comportamiento típico de un componente con
watchdog — lo cual puede ser legítimo (un servicio) o no serlo en absoluto (persistencia
de malware que se reinyecta).

### 5.4 `detect_repetitive_script` — la misma orden una y otra vez

Solo se evalúa si `looks_like_script_engine` acepta el proceso. La firma la produce
`normalize_script_signature`, que normaliza la línea de comandos para que dos ejecuciones
del mismo script con distinto PID produzcan la misma cadena. Si se repite
`repetitive_script_count` veces (3 por defecto) dentro de la ventana, se emite la señal.

### 5.5 `summarize_network` — cuántos destinos distintos

Agrupa las conexiones por PID y cuenta **destinos únicos** separando públicos de privados,
usando `network::is_public_ip`. La distinción es lo que separa dos señales muy distintas:

- Muchos destinos **públicos** → patrón compatible con comunicación con infraestructura de
  mando y control.
- Muchos destinos **privados** → patrón compatible con exploración del segmento local, es
  decir, movimiento lateral.

### 5.6 `correlate_anomalies` — el paso que da valor real

Agrupa los eventos por contexto, con una cadena de tres claves de respaldo:

```rust
anomaly.pid.map(|pid| format!("pid:{pid}"))
    .or_else(|| anomaly.exe_path.as_ref().map(|p| format!("path:{p}")))
    .or_else(|| anomaly.process_name.as_ref().map(|n| format!("name:{n}")))
```

Los grupos con **menos de 2 eventos se descartan**: una señal aislada no es correlación.
Para los que quedan:

- **Score** = suma de los 3 primeros, acotada a 100.
- **Severidad** = `risk_from_score(score)`.
- **Hipótesis** = `"riesgo <nivel> por combinacion de <señal A> + <señal B> + …"`, usando
  `human_kind` para traducir cada `kind` técnico a una frase legible.
- **Evidencia** = los 4 primeros eventos del grupo.

Aquí es donde el sistema pasa de "hay tres avisos" a "**estos tres avisos son el mismo
problema**". Un proceso que corre desde `%TEMP%`, escribe agresivamente y habla con seis
destinos públicos produce tres señales sueltas de score medio y **una** correlacionada de
score 100 y riesgo crítico.

### 5.7 Escala de riesgo

`risk_from_score`: `0..=24` → `Low` · `25..=49` → `Medium` · `50..=79` → `High` ·
`80..` → `Critical`.

### 5.8 Purga del estado

Al final de `analyze`:

```rust
self.process_history.retain(|pid, _| process_map.contains_key(pid));
self.respawn_history.retain(|_, s| input.collected_at - s.last_seen <= respawn_window);
self.script_history.retain(|_, s| input.collected_at - s.last_seen <= respawn_window);
```

Dos estrategias distintas y ambas correctas: el historial por PID se purga por
**presencia** (si el proceso ya no existe, su racha no tiene sentido); los de respawn y
script se purgan por **antigüedad**, porque su clave sobrevive deliberadamente a la muerte
del proceso — es justamente lo que permite detectar que volvió.

### 5.9 Campos que nunca se rellenan

`AnomalyEvent` declara `user: Option<String>` y `sha256: Option<String>`. Ambos se
construyen siempre como `None` (verificado en las cinco funciones constructoras de evento).
Solo `correlate_anomalies` propaga `user` desde el evento origen — que también es `None`.

Son campos **reservados para una capacidad futura**: identificar el usuario propietario del
proceso y calcular el hash del ejecutable. Quien integre con el JSON debe saber que hoy
esos campos nunca traen valor.

## 6. `baseline.rs` — el motor de "estado bueno conocido"

**Objetivo**: convertir "¿esto cambió?" en una operación reutilizable para cualquier
superficie vigilada.

### 6.1 `SurfaceSpec` — la política, separada del algoritmo

```rust
pub struct SurfaceSpec {
    pub id: &'static str,             // "service" → kind "service-change", clave de tabla
    pub title_added: &'static str,
    pub title_modified: &'static str,
    pub title_removed: &'static str,
    pub summary_noun: &'static str,   // "El servicio", "La tarea"
}
```

Añadir una superficie nueva (el archivo `hosts`, una clave de registro, las extensiones del
navegador) requiere: una función que produzca `Vec<WatchedItem>`, una `SurfaceSpec` y dos
líneas en `collect_snapshot`. **El algoritmo de diff no se toca.**

### 6.2 `diff_surface` — el algoritmo, paso a paso

1. Cargar la baseline de la superficie. **Si falla la carga → `return false`** (ciego, no
   ruidoso).
2. Si está vacía → sembrarla con el estado actual y `return false` (primera foto).
3. Para cada ítem actual: `Added` si la clave no estaba, `Modified` si estaba pero el
   `value` difiere, `Unchanged` si coincide.
4. Para cada clave de la baseline que **no** está en el estado actual: clonar el ítem de la
   baseline, marcarlo `Removed` y **añadirlo a la lista**.
5. `return true`.

El paso 4 es el que hace que la interfaz pueda mostrar "este servicio desapareció" con
todos sus datos, sin haberlo vuelto a escanear: los datos vienen de la baseline guardada.

### 6.3 La regla que impide corromper la baseline

Tanto `replace_baseline` como `replace_persistence_baseline` **omiten explícitamente** los
ítems marcados `Removed`:

```rust
if matches!(item.change_status, PersistenceChange::Removed) {
    // Nunca sembrar ítems sintéticos de tipo "eliminado".
    continue;
}
```

Sin esta guarda, aceptar la baseline reintroduciría en ella los ítems sintéticos que
representan cosas que **ya no existen**, y el sistema los reportaría como eliminados otra
vez en el siguiente ciclo — un bucle infinito de falsa alarma.

### 6.4 Severidad de los cambios

| Cambio | Riesgo | Score | Verbo |
|---|---|---:|---|
| `Added` | `High` | 72 | "apareció" |
| `Modified` | `High` | 68 | "cambió" |
| `Removed` | `Medium` | 45 | "desapareció" |

**Por qué "eliminado" es menos grave**: que algo desaparezca del arranque suele ser una
desinstalación legítima. Que algo aparezca o cambie es lo que merece atención. Nótese que
el módulo declara explícitamente que estos eventos **no dependen de sospecha**: cualquier
cambio se reporta, porque el objetivo es dar control explícito al usuario, no adivinar.

## 7. `persistence.rs` — el repositorio SQLite

### 7.1 El patrón de conexión

Cada método abre su propia conexión con `Connection::open(&self.db_path)`. No hay pool, no
hay conexión persistente, no hay `Mutex`.

**Ventaja**: sin estado compartido, sin problemas de concurrencia, sin conexiones colgadas.
**Coste**: abrir una conexión SQLite por operación. En un ciclo de captura son unas 6
aperturas. Para una base local de un solo usuario el coste es despreciable; sería
inaceptable en un servidor.

### 7.2 `persist_incident` — el anti-duplicado

```rust
let last_fingerprint: Option<String> = connection.query_row(
    "SELECT fingerprint FROM incidents ORDER BY id DESC LIMIT 1", [], |r| r.get(0)).optional()?;
if last_fingerprint.as_deref() == Some(incident.fingerprint.as_str()) {
    return Ok(false);
}
```

Compara **solo con el último**, no con todos. Consecuencia: si el sistema alterna entre dos
incidentes (A, B, A, B…), **los dos se insertan cada vez**. La deduplicación es contra
repetición inmediata, no contra recurrencia. Es coherente con el propósito —un problema
persistente no debe generar 720 filas por hora, pero un problema que va y viene sí debe
quedar registrado cada vez—.

### 7.3 El recorte de retención

```sql
DELETE FROM snapshots WHERE id NOT IN (
    SELECT id FROM snapshots ORDER BY id DESC LIMIT ?1
)
```

Se ejecuta **en cada inserción**. Mantiene como máximo `history_limit` filas (1 000 por
defecto) y `incident_limit` incidentes (300).

**Nota de rendimiento**: `NOT IN` con subconsulta se evalúa en cada `INSERT`. Con 1 000
filas es irrelevante; si alguien subiera el límite a 100 000, dejaría de serlo.

### 7.4 El JSON dentro de SQL

Dos columnas guardan JSON serializado:

| Columna | Contiene | Se lee para |
|---|---|---|
| `snapshots.alerts_json` | El array completo de `Alert` | Contar alertas y detectar si alguna es `Critical` |
| `incidents.payload_json` | El `IncidentSummary` completo | Reconstruir el incidente entero |

`load_recent` parsea `alerts_json` **dos veces** por fila (una para contar, otra para
buscar críticas) usando `serde_json::Value`. Es ineficiente pero legible, y con 60 filas en
pantalla no se nota.

`load_recent_incidents` **descarta en silencio** las filas cuyo `payload_json` no parsea:

```rust
if let Ok(incident) = serde_json::from_str::<IncidentSummary>(&payload) {
    incidents.push(incident);
}
```

Esto hace el sistema resistente a cambios de formato entre versiones —un incidente
guardado con un esquema antiguo simplemente no aparece— pero también significa que una
corrupción silenciosa no produce ningún aviso.

## 8. `windows.rs` — la frontera con el sistema

### 8.1 `powershell` — dos decisiones no obvias

**Decisión 1: forzar UTF-8 en cada invocación.**

```rust
let wrapped = format!(
    "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); \
     $OutputEncoding = [Console]::OutputEncoding; {script}"
);
```

Windows PowerShell 5.1 emite por defecto en la página de códigos OEM (CP850 en sistemas
en español). Al decodificar esa salida como UTF-8, los acentos se corrompían y aparecían
como "□" en nombres de servicios, mensajes de eventos y rutas. Anteponer la fijación de
codificación lo arregla en **todo** el texto que la aplicación obtiene de PowerShell.

**Decisión 2: el código de salida no manda.**

```rust
if !output.status.success() && stdout.is_empty() {
    bail!(merge_output(&output));
}
Ok(stdout)
```

PowerShell devuelve código distinto de cero ante un error **no terminante** —por ejemplo
`Get-Service -Name Sense` cuando ese servicio no existe en esa edición de Windows— aunque
el resto del pipeline haya producido JSON perfectamente válido. Tratarlo como fallo dejaba
los tabs de Servicios y Eventos vacíos. La regla actual es: **solo es error si además no
hubo salida útil**.

También se recorta un posible BOM inicial (`\u{feff}`), que rompería el parseo JSON.

### 8.2 El script de red

`NETWORK_SCAN_SCRIPT` es un literal completo de PowerShell, mantenido fuera de `format!`
precisamente porque usa muchas llaves (`{}`) que `format!` interpretaría como marcadores.
Su único parámetro se sustituye con un `replace` explícito:

```rust
let deep_literal = if deep { "$true" } else { "$false" };
let script = NETWORK_SCAN_SCRIPT.replace("__DEEP__", deep_literal);
```

Como el valor sustituido solo puede ser una de dos constantes literales, no hay riesgo de
inyección por esta vía.

El script hace, en una sola pasada: localizar la ruta por defecto (`0.0.0.0/0`) con menor
métrica, obtener el índice de interfaz, IP y MAC locales, deducir el prefijo `/24`,
opcionalmente barrer el segmento con pings asíncronos (250 ms cada uno, tope global 4 s),
leer la tabla de vecinos y devolver todo como un único JSON.

### 8.3 Validación de entrada en las acciones

Las tres acciones privilegiadas construyen scripts con interpolación, así que la validación
es la única defensa:

| Acción | Validación | Suficiencia |
|---|---|---|
| `terminate_process` | El PID es `u32`; se formatea como número | ✅ Estructuralmente seguro |
| `block_remote_ip` | `is_valid_firewall_ip`: no vacía, ≤ 45 caracteres, **solo** dígitos hexadecimales, `.` y `:` | ✅ Ningún metacarácter de shell pasa el filtro |
| `stop_service` | Solo alfanuméricos ASCII, `-` y `_` | ✅ Ídem |

`is_valid_firewall_ip` **no valida que la IP sea sintácticamente correcta** —`":::::"` la
pasaría—, pero eso es aceptable: la validación es una lista blanca de caracteres para
prevenir inyección, no un parser de direcciones. Una IP mal formada la rechazará
`New-NetFirewallRule`.

### 8.4 `wpr_is_recording` — heurística de texto

No existe una consulta limpia de estado, así que se interpreta la salida de `wpr -status`
buscando cinco variantes de "no hay perfiles en ejecución" (en inglés y español) más el
código de error `0xc5583000`. Si ninguna coincide, se asume que hay grabación activa.

**Fragilidad conocida**: en un Windows con un idioma distinto de inglés o español, la
detección puede fallar y reportar una grabación inexistente. `REQUIERE VALIDACIÓN`.

## 9. `network.rs` — parseo y clasificación de conexiones

### 9.1 `is_public_ip`

Lista de exclusión, evaluada en orden: vacía, `*`, `0.0.0.0`, `::`, `::1`, prefijos `127.`,
`10.`, `192.168.`, `169.254.`, `fe80:`, `fc`, `fd`. Después, el caso especial de
`172.16.0.0/12`:

```rust
if let Some(rest) = ip.strip_prefix("172.")
    && let Some(second_octet) = rest.split('.').next()
    && let Ok(value) = second_octet.parse::<u8>()
    && (16..=31).contains(&value)
{
    return false;
}
```

Cadena de `let` encadenados, sintaxis de la edición 2024. Todo lo que no cae en la lista se
considera público.

**Limitación honesta**: es una heurística de prefijos, no una implementación completa de
RFC 1918 / RFC 4193. No cubre `100.64.0.0/10` (CGNAT), ni `198.18.0.0/15`, ni multicast.
Para el propósito —distinguir "sale a Internet" de "se queda en casa"— es suficiente.

### 9.2 `classify_connection` — tres reglas en orden

| Orden | Condición | Severidad |
|---|---|---|
| 1 | pública **y** ruta en `\temp\` **y** estado `ESTABLISHED` | `Critical` |
| 2 | pública **y** `ESTABLISHED` **y** no es navegador | `Warning` |
| 3 | pública **y** protocolo UDP | `Warning` |
| — | resto | `Healthy` |

La exclusión de navegadores (`looks_like_browser`) es puramente práctica: sin ella, cada
pestaña abierta generaría una advertencia y la señal se ahogaría en ruido.

### 9.3 `extract_ip` — dos formatos y dos descartes

Maneja `ip:puerto` con `rsplit_once(':')` —que es lo correcto, porque IPv6 tiene múltiples
dos puntos— y `[ipv6]:puerto` con `strip_prefix('[')`. Descarta explícitamente `*:*` y
`0.0.0.0:0`, que son sockets en escucha sin destino real.

## 10. `netscan.rs` — red local

### 10.1 La separación que hace el módulo testeable

`windows::network_scan_raw` ejecuta. `netscan::scan_from_json` parsea. Esa separación es la
razón de que este sea el módulo mejor cubierto del proyecto (5 tests): el parseo se puede
probar con un JSON literal, sin Windows y sin red.

### 10.2 Robustez ante entrada inválida

```rust
let value: Value = match serde_json::from_str(raw.trim()) {
    Ok(value) if !raw.trim().is_empty() => value,
    _ => {
        scan.limitations.push("No se pudo leer la red local (…)");
        return scan;
    }
};
```

JSON vacío o inválido produce un escaneo vacío **con la limitación anotada en el propio
modelo**. Nunca entra en pánico. Hay un test dedicado a esto (`json_invalido_no_paniquea`).

### 10.3 La decisión más interesante del módulo

```rust
.map(|device| WatchedItem {
    key: device_key(device),      // la MAC normalizada
    value: String::new(),         // ← vacío A PROPÓSITO
    …
})
```

El motor de baseline marca `Modified` cuando el `value` cambia. Al dejarlo constantemente
vacío, **un dispositivo nunca puede marcarse como modificado**: solo puede aparecer
(`Added`) o desaparecer (`Removed`).

**Por qué**: la IP de un equipo cambia cada vez que el router renueva el DHCP. Si el
`value` fuera la IP, el sistema alertaría de "cambio" cada mañana por algo perfectamente
normal. Lo que importa en seguridad es que aparezca una MAC que no estaba.

El `detail` empaqueta `ip␟vendor␟hostname` con el separador ASCII 0x1F (unidad), elegido
porque no aparece en IPs, nombres de fabricante ni hostnames. Eso permite reconstruir un
dispositivo desaparecido (`device_from_watch_item`) sin volver a escanear.

### 10.4 `classify_device` — cuándo es crítico

| Condición | Severidad | Razón |
|---|---|---|
| Es el propio equipo | `Healthy` | "Este equipo (tú)." |
| `Added` **y** es gateway | `Critical` | La puerta de enlace cambió de MAC: posible suplantación de router o punto de acceso pirata |
| `Added` y no es gateway | `Warning` | Dispositivo nuevo respecto a la baseline |
| `Removed` | `Healthy` | Estaba y ya no responde: apagado o desconectado |
| Es gateway conocido | `Healthy` | Router del segmento |
| Resto | `Healthy` | Dispositivo conocido |

**La regla del gateway es la de mayor valor de seguridad del módulo.** Si la MAC asociada a
la IP de la puerta de enlace cambia, o bien el router se reemplazó legítimamente, o bien
alguien está suplantándolo (ARP spoofing, punto de acceso pirata) para interceptar todo el
tráfico. El sistema no puede distinguir ambos casos —y no pretende hacerlo—: eleva la
severidad a crítica y le dice al usuario exactamente qué comprobar.

## 11. `temp_scan.rs` — medir y limpiar temporales

### 11.1 El escaneo acotado

`candidate_roots` devuelve cuatro rutas conocidas: `%TEMP%`, `C:\Windows\Temp`,
`SoftwareDistribution\Download` y `DeliveryOptimization\Cache`. Solo se escanean las que
existen.

`MAX_FILES_PER_ENTRY = 20_000` acota el recorrido de `walkdir`. El resultado se ordena por
tamaño descendente y se recorta a 12 entradas.

**Diseño explícito** (comentado en el módulo): el objetivo es no convertir el monitor en
otra carga pesada. Un escaneo completo del disco daría más información a costa de ser
exactamente el problema que el producto intenta diagnosticar.

### 11.2 `clean_user_temp` — tres guardas acumulativas

Es la única función del proyecto que **borra archivos del usuario**, así que sus guardas
merecen detalle:

**Guarda 1 — ámbito.** Solo opera dentro de `%TEMP%`. Nunca toca `C:\Windows\Temp`,
`SoftwareDistribution` ni ninguna ruta del sistema, aunque esas carpetas sí se *midan*.

**Guarda 2 — antigüedad, con sesgo seguro.**

```rust
let too_recent = match (entry.metadata().and_then(|m| m.modified()).ok(), cutoff) {
    (Some(modified), Some(cut)) => modified > cut,
    _ => true,     // ← si no se puede leer la fecha, se considera reciente y se salta
};
```

El caso `_ => true` es la decisión importante: **ante la duda, no borrar**. Si no se puede
leer la fecha de modificación, la entrada se cuenta como saltada.

**Guarda 3 — el propio Windows.** Un archivo con un handle abierto no se puede borrar: la
llamada falla y se contabiliza en `skipped_in_use`. Los códigos 32
(`ERROR_SHARING_VIOLATION`) y 33 (`ERROR_LOCK_VIOLATION`) se distinguen de los errores
genéricos, que van a `error_count`. Como dice el comentario del código, *"no en uso" es
intrínsecamente seguro*.

**Guarda 4 — el usuario.** La interfaz exige confirmación de dos pasos y la CLI exige
`--yes`; sin él, `clean-temp` es una simulación (`dry_run`) que cuenta pero no borra.

## 12. `etl.rs` — resumen de trazas

**Objetivo declarado en el módulo**: *"no es reemplazar a WPA; es reducir el tiempo hasta
el primer hallazgo útil"*.

### 12.1 El parseo línea a línea

`parse_xml_events` lee el XML con `BufReader` y procesa línea por línea, extrayendo
atributos con `extract_attr` y texto con `extract_text` mediante búsqueda de subcadenas.
**No usa un parser XML.**

**Compromiso consciente**: evita añadir una dependencia (`quick-xml` o similar) a cambio de
robustez limitada. Funciona porque `tracerpt` produce un XML con formato muy regular, una
etiqueta por línea. Un XML con formato distinto —atributos partidos en varias líneas—
produciría un resumen incompleto sin ningún error visible.

### 12.2 Clasificación de rutas

| Categoría | Detección | Severidad |
|---|---|---|
| `windows-update` | Ruta bajo `SoftwareDistribution` | Informativa |
| `delivery-optimization` | Ruta bajo `DeliveryOptimization` | Informativa |
| Ejecutable en temporal | `is_temp_executable_path` | Elevada |
| Otras | — | Según `severity_for_path` |

### 12.3 La regex, compilada una sola vez

```rust
fn public_ipv4_regex() -> &'static Regex {
    static IPV4_REGEX: OnceLock<Regex> = OnceLock::new();
    IPV4_REGEX.get_or_init(|| Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").expect("…"))
}
```

`OnceLock` garantiza una única compilación en toda la vida del proceso. Es la corrección de
una deuda que `docs/PLAN_MAESTRO.md` registraba como pendiente (`.expect("regex válida")`
en cada llamada); **ya está resuelta** en el commit analizado.

La regex encuentra candidatos y `network::is_public_ip` filtra los privados, reutilizando
la misma heurística que el resto del sistema en lugar de duplicarla.

### 12.4 `push_finding_once`

Evita hallazgos repetidos en el resumen final: antes de añadir, comprueba que no exista ya
uno con el mismo título.

## 13. `resilience.rs` — salud del propio agente

**Premisa** (declarada en `docs/requirements/REQ-SEC-002`): una herramienta forense puede
convertirse en objetivo de manipulación. Debe poder decir algo sobre su propio estado.

### 13.1 El mecanismo de detección de cierre abrupto

El estado vive en `rootcause-agent-state.json`:

```json
{
  "last_start_at": "…", "last_heartbeat_at": "…", "last_shutdown_at": "…",
  "clean_shutdown": false, "config_fingerprint": "…", "unexpected_stop_times": []
}
```

El ciclo completo:

```mermaid
sequenceDiagram
    participant N as Arranque
    participant F as Archivo de estado
    participant H as Heartbeat
    participant D as Drop

    N->>F: leer estado previo
    alt clean_shutdown == false
        N->>N: unexpected_shutdown_detected = true
        N->>F: registrar timestamp en unexpected_stop_times
        N->>N: si N stops en la ventana ≥ max → watchdog_backoff_active
    end
    N->>F: escribir clean_shutdown = false, last_start_at = ahora
    loop cada captura
        H->>F: actualizar last_heartbeat_at (persistido cada N s)
    end
    D->>F: escribir clean_shutdown = true, last_shutdown_at = ahora
```

**La clave está en el orden**: al arrancar se escribe `clean_shutdown = false`; solo el
`Drop` lo pone en `true`. Si el proceso muere sin desenrollado —crash, `taskkill`, corte de
energía, o un `panic` con `panic = "abort"`— el `Drop` no corre y el archivo queda con
`false`. El siguiente arranque lo lee y sabe que hubo un cierre abrupto.

### 13.2 El backoff

`prune_old_timestamps` descarta las marcas anteriores a `restart_window_secs` (600 s por
defecto). Si quedan `max_restarts_in_window` o más (3), se activa
`watchdog_backoff_active`.

**Importante — es una recomendación, no una restricción.** El campo se expone en la
interfaz y en `status --json`, pero **nada en el código impide arrancar** cuando está
activo. El propio README lo describe como "backoff recomendado".

### 13.3 La huella de configuración

`fingerprint_of_file` calcula una huella del contenido del archivo de configuración. Si
cambia entre el arranque y un heartbeat posterior, el agente se marca `Degraded`, añade una
nota y emite una auditoría `config-integrity-change`.

⚠️ **`fingerprint` no es una función hash criptográfica.** Es FNV-1a de 64 bits
(constantes `0xcbf29ce484222325` y `0x100000001b3`), apta para detectar cambios
accidentales o rutinarios, **no** para resistir a alguien que quiera modificar la
configuración manteniendo la huella: FNV no tiene resistencia a colisiones deliberadas.
Documentado en [11 · Seguridad](11-security.md).

Detalle adicional: si el archivo de configuración **no existe**, `fingerprint_of_file`
calcula la huella de la cadena literal `"missing-config"`. Es decir, "sin configuración"
es un estado con huella estable y no se confunde con un error.

## 14. `ai.rs` — adaptador opcional

### 14.1 Las tres verificaciones antes de salir a la red

```rust
if !self.config.enabled { bail!("La integración IA está desactivada…"); }
if self.config.endpoint.trim().is_empty() { bail!("Falta ai.endpoint…"); }
let api_key = env::var(&self.config.api_key_env_var).with_context(…)?;
```

Cada una con su mensaje propio, de modo que el usuario sepa exactamente qué le falta.

### 14.2 Cómo se hace la petición HTTPS

**No hay cliente HTTP en el proyecto.** El adaptador:

1. Serializa el cuerpo de la petición a un archivo temporal en `%TEMP%`.
2. Construye un script PowerShell con `Invoke-RestMethod`, la cabecera `Authorization` y la
   ruta del archivo.
3. Ejecuta el script vía `windows::powershell`.
4. **Borra el archivo temporal**, tanto si la llamada tuvo éxito como si no.

**Por qué así**: mantener el número de dependencias en 13 y evitar arrastrar una pila TLS
completa. **Coste**: la clave de API se interpola en la línea de comandos de un proceso
hijo. Ver [11 · Seguridad](11-security.md#7-manejo-de-secretos).

El escapado consiste en duplicar comillas simples (`'` → `''`), que es la convención de
PowerShell para cadenas literales.

### 14.3 Robustez del parseo de respuesta

`parse_openai_compatible_response` navega `choices[0].message.content` y después aplica
`strip_code_fences`, porque algunos modelos devuelven el JSON pedido envuelto en un bloque
de código Markdown a pesar de que la petición incluye
`"response_format": {"type": "json_object"}`. Es el único caso del proyecto con test propio
para una peculiaridad de un tercero.

### 14.4 Independencia

Si la IA falla en cualquier punto, el resto del sistema no se entera: la captura ya
ocurrió, el incidente ya está persistido, las alertas ya se mostraron. El error se audita
y se muestra. **La IA solo puede añadir información, nunca quitarla.**

## 15. `docker.rs` — espacio de Docker

`scan()` ejecuta `docker system df` con formato JSON. Si Docker no está o no responde,
devuelve `DockerScan::unavailable(mensaje)` — un valor legítimo, no un error.

`parse_size_mb` normaliza las unidades que Docker usa de forma inconsistente (`B`, `kB`,
`MB`, `GB`, `TB`), y tiene un test dedicado con varias variantes.

**Regla de seguridad**: solo hay dos purgas, y ambas son conservadoras.
`prune_dangling_images` elimina únicamente imágenes `<none>:<none>` (capas huérfanas sin
etiqueta) y `prune_build_cache` la caché de construcción. **Los volúmenes se muestran pero
nunca se borran**, porque contienen datos que el usuario puede necesitar. La interfaz
exige además confirmación de dos pasos.

`CREATE_NO_WINDOW` evita que aparezca una ventana de consola durante la invocación.

## 16. `report.rs` — reporte forense

`build_report` recorre la instantánea y construye un Markdown con: encabezado con fecha,
equipo y versión; veredicto de salud; incidente y anomalías; alertas; cambios de baseline;
procesos de mayor riesgo; conexiones públicas; y temporales.

Usa `writeln!` sobre un `String` con `let _ =` para descartar el `Result` — escribir en un
`String` no puede fallar, así que el descarte es correcto.

`save_report` escribe en `%LOCALAPPDATA%\RootCauseInspector\reports\` con nombre
`rootcause-YYYYMMDD-HHMMSS.md`, creando el directorio si no existe.

## 17. `i18n.rs` — traducción local al punto de uso

El módulo documenta su propia filosofía. En lugar de un diccionario de claves, la
traducción se escribe donde se usa: `tr("Resumen", "Overview")`.

**Ventajas declaradas**: es imposible que una clave quede huérfana o mal escrita; una
cadena sin traducir se queda en español sin ningún estado roto intermedio; cero
asignaciones, porque devuelve referencias `'static`.

**Coste**: no se puede extraer un catálogo de traducciones ni encargar la traducción por
separado. Para dos idiomas es un intercambio favorable; para diez dejaría de serlo.

El idioma activo vive en un `AtomicU8` global. Está justificado en el código: la GUI de
egui corre en un solo hilo, leerlo cada frame es trivialmente barato, y evita cablear un
parámetro `Lang` por cada una de las decenas de funciones de dibujo.

## 18. `tray.rs` — icono de bandeja

**Restricción de hilo**: el icono debe crearse en el hilo del bucle de eventos de
winit, porque es ese bucle el que bombea los mensajes de Windows. Por eso se construye en
`RootCauseApp::new`, que corre en ese hilo, y no en cualquier otro sitio.

`Tray::new` devuelve `Option<Self>`: si el sistema rechaza la bandeja (por ejemplo, una
sesión sin escritorio), la aplicación sigue funcionando sin ella.

`set_state` compara con el último nivel y etiqueta antes de actuar. Solo llama al sistema
operativo cuando algo cambió realmente — sin esa comprobación, se estaría reconstruyendo el
icono 60 veces por segundo.

El icono es un círculo relleno de 32×32 dibujado píxel a píxel: verde (63,185,80), ámbar
(210,153,34) o rojo (248,81,73).

## 19. `app.rs` — la interfaz gráfica

6 998 líneas. Se explica su **organización**, no cada función.

### 19.1 El modelo inmediato

`egui` es una biblioteca de *immediate mode*: no hay árbol de widgets retenido. Cada frame
se vuelve a construir toda la interfaz desde el estado. `RootCauseApp::update` es el punto
de entrada de cada frame y hace, en orden: procesar atajos → sondear la bandeja → refrescar
si toca → dibujar barra superior, lateral, contenido y barra de estado.

**Consecuencia práctica**: no existe "actualizar el widget X". Se modifica el estado y el
siguiente frame lo refleja. Por eso `RootCauseApp` tiene 33 campos: todo lo que se ve tiene
que estar ahí.

### 19.2 El patrón de acción diferida

Las funciones de dibujo no pueden mutar `RootCauseApp` mientras se les presta parte de su
estado. La solución es pasar *callbacks*:

```rust
fn draw_tab_processes<F: FnMut(u32), G: FnMut(Option<Severity>)>(…)
```

La función de dibujo invoca `on_kill(pid)` y la mutación real ocurre en el llamador, fuera
del préstamo. Lo mismo con `DockerUiAction` y `PrecisionAction`: el dibujo devuelve una
intención y el llamador la ejecuta.

### 19.3 Los cuatro temas

`Palette` tiene cuatro constantes: `DARK`, `LIGHT`, `WIN_DARK`, `WIN_LIGHT`. La función
`pal()` devuelve la activa. El modo `Windows` consulta `system_prefers_dark()` y elige
entre las dos variantes `WIN_*`, siguiendo al sistema.

### 19.4 Iconos dibujados a mano

`draw_ic`, `draw_health_ring`, `draw_sev_icon`, `draw_proc_icon`, `draw_service_icon`
dibujan con el `Painter` de egui en lugar de usar glifos. **Motivo documentado**: la fuente
NotoEmoji que egui empaqueta no contiene varios glifos geométricos, y los que faltan se
renderizan como "□" (tofu). Los iconos de las tabs (`Tab::ALL`) sí usan emoji, pero
deliberadamente restringidos a los que la fuente sí cubre.

### 19.5 Confirmaciones de dos pasos

Tres operaciones destructivas usan el mismo patrón: un campo booleano de confirmación y un
campo de resultado.

| Operación | Campo de confirmación | Campo de resultado |
|---|---|---|
| Limpiar `%TEMP%` | `temp_clean_confirm` | `temp_clean_result` |
| Purga de Docker | `docker_prune_confirm: Option<DockerPruneKind>` | `docker_result` |
| Optimización segura | `optimize_confirm` | `optimize_result` |

El primer clic pone el campo en `true`; el botón cambia de texto y pide confirmación; el
segundo clic ejecuta. `Some(resultado)` conmuta la vista a modo resultado.

### 19.6 El reporte diario

`maybe_generate_daily_report` compara la fecha actual con `daily_report_last` (leída de un
archivo marcador al arrancar). Si cambió el día y `ui.daily_report` está activo, genera el
reporte y actualiza el marcador. **El marcador en disco es lo que evita duplicados si la
aplicación se reinicia varias veces el mismo día.**

## 20. `cli.rs` — la consola

### 20.1 Sin librería de argumentos

El despacho es un `match` sobre `args[0]`, y los flags se leen con dos helpers propios:

```rust
fn has_flag(args: &[String], flag: &str) -> bool
fn option_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str>
```

**Ventaja**: una dependencia menos. **Coste**: sin validación de flags desconocidos —
`rootcause status --jsom` se ejecuta silenciosamente en modo texto—, sin agrupación de
flags cortos y sin `--flag=valor`. Registrado en
[15 · Riesgos](15-risks-and-technical-debt.md).

### 20.2 `StatusJson` — el contrato de integración

`status --json` **no** serializa el `SystemSnapshot` completo, sino una proyección reducida
construida por `StatusJson::from_snapshot`. Es un contrato deliberadamente estable y
pequeño, y es el que consume la extensión de VS Code.

Quien necesite todo el detalle debe usar `rootcause snapshot`, que sí serializa el snapshot
entero.

### 20.3 El patrón de cada comando

Casi todos siguen la misma forma:

1. `init_inspector()` — construye el motor o devuelve 1 con mensaje en `stderr`.
2. Ejecutar la operación.
3. Si `--json`, `print_json(&valor)`; si no, imprimir tablas con `trunc_cli` para acotar
   anchos y `blank_dash` para sustituir cadenas vacías por `-`.
4. Devolver `0` o `1`.

---

[← 05 · Referencia técnica](05-technical-reference.md) · [Índice](README.md) · [Siguiente: 07 · Base de datos →](07-database.md)
