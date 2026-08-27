# 08 · Flujo de datos

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Vista general

```mermaid
flowchart LR
    subgraph ORIGEN["Origen"]
        A1["sysinfo<br/>APIs de Windows"]
        A2["PowerShell<br/>7 scripts"]
        A3["netstat"]
        A4["Sistema de archivos"]
        A5["tracerpt"]
        A6["docker CLI"]
        A7["JSON de configuración"]
    end

    subgraph TRANS["Transformación"]
        B1["Parseo a modelos"]
        B2["Cálculo de deltas"]
        B3["Clasificación"]
        B4["Diff vs baseline"]
        B5["Detección y correlación"]
    end

    subgraph ALMA["Almacenamiento"]
        C1[("SQLite<br/>5 tablas")]
        C2["JSON de estado"]
        C3["Markdown"]
    end

    subgraph CONS["Consumo"]
        D1["GUI · 12 tabs"]
        D2["CLI · stdout"]
        D3["JSON exportado"]
        D4["Extensión VS Code"]
        D5["Módulo PowerShell"]
        D6["Proveedor IA<br/>opt-in"]
    end

    A1 --> B2 --> B3
    A2 --> B1
    A3 --> B1
    A4 --> B1
    A5 --> B1
    A6 --> B1
    A7 --> B3
    B1 --> B3
    B3 --> B4 --> B5
    B5 --> C1
    B5 --> D1
    B5 --> D2
    B5 --> D3
    B5 --> C3
    C1 --> D1
    C1 --> D2
    C2 --> B5
    D2 --> D4
    D2 --> D5
    C1 -.->|solo si el usuario lo pide| D6
```

**Explicación textual.** Siete orígenes distintos alimentan un pipeline de cinco etapas de
transformación. Nótese la única línea punteada: es la **única** salida del equipo, y solo
existe si el usuario activa explícitamente la integración de IA. Todo lo demás permanece en
la máquina. La extensión de VS Code y el módulo PowerShell no acceden a nada directamente:
consumen la salida JSON de la CLI, es decir, están un nivel por detrás.

## 2. De dónde provienen los datos

| Dato | Origen técnico | Frecuencia | Módulo receptor |
|---|---|---|---|
| Lista de procesos, CPU, RAM, I/O acumulado | `sysinfo::System::refresh_all()` | Cada captura | `inspector.rs` |
| Tráfico de red agregado | `sysinfo::Networks::refresh(true)` | Cada captura | `inspector.rs` |
| Líneas de comandos | PowerShell / CIM, en lote y solo para ≤12 procesos | Cada captura | `windows::batch_process_cmdlines` |
| Conexiones TCP/UDP | `netstat -ano -n` | Cada captura | `network::parse_netstat_output` |
| Vecinos de red | PowerShell: `Get-NetRoute`, `Get-NetIPAddress`, `Get-NetNeighbor` | Cada captura (pasivo) | `netscan::scan_from_json` |
| Barrido activo del `/24` | Pings asíncronos dentro del script PowerShell | **Solo bajo demanda** | Ídem, con `deep = true` |
| Eventos del sistema | PowerShell `Get-WinEvent`, últimos 18 | Cada captura | `windows::recent_system_events` |
| Servicios relevantes | PowerShell `Get-Service` | Cada captura | `windows::relevant_services` |
| Todos los servicios (para el diff) | PowerShell / CIM | Cada captura, si `watch_service_changes` | `windows::services_baseline_items` |
| Autoarranque | Registro `Run`/`RunOnce` + carpetas `Startup` + `Get-ScheduledTask` | Cada captura | `windows::persistence_entries` |
| Tamaño de carpetas temporales | `walkdir` sobre 4 raíces | Cada captura | `temp_scan::scan_temp_overview` |
| Uso de disco de Docker | `docker system df --format json` | Solo al abrir el tab o por CLI | `docker::scan` |
| Resumen de traza ETL | XML de `tracerpt` | Solo al pedir el análisis | `etl::summarize_exported_etl` |
| Configuración del usuario | `rootcause-config.json` | Al arrancar y al guardar | `config::ConfigManager` |
| Estado previo del agente | `rootcause-agent-state.json` | Al arrancar | `resilience::ResilienceMonitor` |
| Baselines | SQLite | Cada captura | `persistence::load_*_baseline` |
| Consejo de IA | HTTPS al proveedor configurado | Solo bajo demanda | `ai::AiAdvisor` |

## 3. Cómo se validan

El sistema aplica validación **según el riesgo de cada dato**. No todo se valida igual, y
la asimetría es deliberada:

### 3.1 Validación estricta — entrada que se usa para construir comandos

| Dato | Validación | Dónde | Si falla |
|---|---|---|---|
| IP para bloquear | No vacía, ≤45 caracteres, **solo** dígitos hexadecimales, `.` y `:` | `windows::is_valid_firewall_ip` | `bail!` con mensaje explícito |
| Nombre de servicio a detener | Solo alfanuméricos ASCII, `-` y `_` | `windows::stop_service` | `bail!` |
| Nombre de servicio a detener (2.ª capa) | Debe estar en `stoppable_services` | `InspectorService::stop_service` | `bail!` |
| PID a terminar | Es `u32`; el proceso no puede ser protegido ni el propio | `can_terminate_process` | Devuelve error |

Es el único punto donde el sistema **rechaza** entrada. La razón es concreta: son los
únicos datos que acaban interpolados en un script de shell.

### 3.2 Validación tolerante — datos observados del sistema

Aquí el principio se invierte: **un dato malformado no debe impedir el diagnóstico**.

| Dato | Tratamiento ante entrada inválida |
|---|---|
| JSON de red | `NetworkScan` vacío + limitación anotada en el propio modelo |
| JSON de servicios, eventos, autoarranque | `unwrap_or_default()` → lista vacía |
| Salida de `netstat` | Las líneas que no parsean se ignoran silenciosamente |
| Ruta de ejecutable ilegible | Cadena vacía |
| Fecha de modificación ilegible en `%TEMP%` | Se **salta** la entrada (nunca borrar a ciegas) |
| `payload_json` de un incidente que no parsea | Se descarta esa fila sin aviso |
| Configuración con JSON inválido | Valores por defecto + alerta visible |
| XML de traza con formato inesperado | Resumen incompleto, sin error |

### 3.3 Sin validación

| Dato | Comentario |
|---|---|
| Valores de umbral en la configuración | Un usuario puede poner `cpu_warning_percent: -5` o `history_limit: 0`; nada lo impide. El efecto es una clasificación absurda, no un fallo |
| `ai.endpoint` | Solo se comprueba que no esté vacío; no se valida que sea HTTPS ni que sea una URL |
| Nombres y rutas que llegan del sistema | Se muestran tal cual, truncados para la interfaz |

Registrado en [15 · Riesgos](15-risks-and-technical-debt.md).

## 4. Cómo se transforman

### 4.1 La transformación central: acumulado → delta

Es la transformación más importante del sistema y la que da valor a todo lo demás.

`sysinfo` devuelve **totales acumulados** desde que el proceso arrancó. Un total no dice
nada útil: un proceso con 40 GB escritos puede llevar tres días abierto. Lo que importa es
cuánto escribió **desde la muestra anterior**.

```rust
let baseline = self.process_baselines.entry(pid).or_default();
let write_delta = disk_usage.total_written_bytes
    .saturating_sub(baseline.write_total_bytes);
baseline.write_total_bytes = disk_usage.total_written_bytes;
```

**Consecuencias de este diseño:**

1. **La primera muestra de un proceso siempre da delta 0.** No hay baseline previa contra
   la que restar. Un proceso recién detectado nunca aparece con escritura alta en su primer
   ciclo.
2. **`saturating_sub` protege contra la reutilización de PID.** Si Windows reasigna un PID
   a un proceso nuevo, el total acumulado puede ser *menor* que el guardado. Una resta
   normal desbordaría; la saturada devuelve 0.
3. **El delta depende del intervalo.** Con refresco de 5 s, "40 MB de escritura" significa
   40 MB en 5 s. Si el usuario cambia el intervalo a 30 s, el mismo proceso mostrará
   valores seis veces mayores **y cruzará los umbrales antes**. Los umbrales están
   expresados por intervalo, no por segundo. Es un efecto no evidente de cambiar
   `refresh_interval_secs`.

### 4.2 Transformaciones de unidad

| Función | Conversión | Divisor |
|---|---|---|
| `inspector::bytes_to_mb` | bytes → MB | 1 048 576 (binario) |
| `inspector::bytes_to_gb` | bytes → GB | 1 073 741 824 (binario) |
| `temp_scan::bytes_to_mb` | bytes → MB | 1 048 576 |
| `docker::parse_size_mb` | `"1.5GB"` → 1536.0 | Según sufijo: `B`, `kB`, `MB`, `GB`, `TB` |

`docker::parse_size_mb` es la única que interpreta unidades de un tercero, y tiene un test
dedicado con varias variantes porque Docker no es consistente en su formato.

### 4.3 Transformaciones de identidad

Convertir un dato observado en una **clave estable en el tiempo** es lo que hace posible la
detección de cambios:

| Función | Entrada | Salida | Por qué esa forma |
|---|---|---|---|
| `persistence_entry_key` | `PersistenceEntry` | `entry_kind␟location␟name` | Excluye el comando para que su cambio sea *modificación*, no *baja + alta* |
| `netscan::device_key` | `NetworkDevice` | MAC normalizada, o `ip:<IP>` | La MAC no cambia con DHCP; la IP sí |
| `netscan::normalize_mac` | `"AA-BB-CC-DD-EE-FF"` | Forma canónica | Windows devuelve la MAC con formatos distintos según el cmdlet |
| `anomaly::normalize_exe_key` | `ProcessInsight` | Ruta normalizada | Identifica al proceso a través de reinicios con PID distinto |
| `anomaly::normalize_script_signature` | `ProcessInsight` | Firma de la línea de comandos | Dos ejecuciones del mismo script dan la misma cadena |

### 4.4 Transformaciones de clasificación

| De | A | Función |
|---|---|---|
| 5 métricas de proceso | `(Severity, u8, Vec<String>, String)` | `rules::classify_process` |
| Conexión | `(Severity, String, bool)` | `network::classify_connection` |
| Tamaño en bytes | `Severity` | `temp_scan::classify_temp_size` |
| Score `u16` | `RiskLevel` | `anomaly::risk_from_score` |
| `RiskLevel` | `Severity` | `RiskLevel::to_severity` |
| Prefijo OUI de MAC | Nombre de fabricante | `netscan::vendor_from_mac` |
| `kind` técnico | Frase legible | `anomaly::human_kind` |

### 4.5 Empaquetado y desempaquetado

`WatchedItem.detail` guarda tres campos en una sola columna de texto, separados por
`\u{1f}`:

```
"192.168.1.42␟TP-Link Technologies␟impresora-hp"
```

`netscan::device_watch_items` empaqueta; `netscan::device_from_watch_item` desempaqueta.
El separador se eligió porque el ASCII 0x1F (*Unit Separator*) no aparece en direcciones
IP, nombres de fabricante ni hostnames.

**Por qué se empaqueta**: permite reconstruir un dispositivo que ya no responde —para
mostrarlo como "desapareció" con su IP, fabricante y nombre— **sin volver a escanear la
red**. Los datos vienen de la baseline guardada.

## 5. Dónde se almacenan

### 5.1 Mapa de destinos

```mermaid
flowchart TD
    SNAP["SystemSnapshot<br/>en memoria"]
    SNAP --> DB1["snapshots<br/>métricas resumidas"]
    SNAP --> DB2["incidents<br/>si hay incidente"]
    SNAP --> EXP["JSON exportado<br/>completo"]
    SNAP --> REP["Reporte Markdown"]
    SNAP --> GUI["Interfaz gráfica<br/>volátil"]
    ACC["Aceptar baseline"] --> DB3["persistence_baseline"]
    ACC --> DB4["baseline"]
    ACT["Acción del usuario"] --> DB5["audit_log"]
    AGT["Heartbeat / cierre"] --> ST["rootcause-agent-state.json"]
    AGT --> DB5
```

### 5.2 Qué se guarda y qué se pierde

Distinción importante para un auditor:

| Contenido del snapshot | ¿Persiste en SQLite? |
|---|---|
| Métricas globales | ✅ En `snapshots` |
| Alertas | ✅ Serializadas en `snapshots.alerts_json` |
| Proceso dominante | ✅ Solo su nombre y PID |
| **Lista completa de procesos** | ❌ **Se pierde** |
| **Lista completa de conexiones** | ❌ **Se pierde** |
| **Escaneo de red** | ❌ Solo persisten las MAC como baseline |
| **Eventos del sistema** | ❌ **Se pierden** |
| **Entradas de autoarranque** | ❌ Solo persisten como baseline |
| Incidente | ✅ Completo, en `payload_json` |
| Anomalías | ✅ **Solo** si forman parte de un incidente |
| Salud del agente | ✅ En su archivo JSON propio |

**La consecuencia práctica**: el historial de SQLite permite reconstruir *la tendencia* del
equipo, no *la fotografía completa* de un momento pasado. Para conservar el detalle
completo hay que exportar el snapshot (`rootcause snapshot --output …`) o generar un
reporte forense en el momento.

Es coherente con el propósito —guardar 1 000 fotografías completas ocuparía cientos de
megabytes— pero conviene saberlo antes de necesitar el dato.

## 6. Qué componentes los consumen

| Consumidor | Qué consume | Cómo |
|---|---|---|
| Tab Resumen | `overview`, `alerts`, `incident`, `anomalies`, `agent_health`, `hardware_info` | Directo del snapshot en memoria |
| Tab Procesos | `processes` filtrados por severidad y texto | Ídem |
| Tab Conexiones | `connections`, con filtro opcional de solo públicas | Ídem |
| Tab Red | `network`, o `network_override` si hubo escaneo profundo | Ídem |
| Tab Temporales | `temp` + `docker_scan` bajo demanda | Ídem |
| Tab ETW/WPR | `precision`, `trace_analysis` | Ídem |
| Tab Servicios | `services`, `events` | Ídem |
| Tab Autostart | `persistence_entries` con su `change_status` | Ídem |
| Tab Historial | `history_rows` | **De SQLite**, no del snapshot |
| Sparklines | `metric_history` (`VecDeque` de 60 muestras) | Acumulado en memoria |
| Icono de bandeja | Severidad y razón del veredicto | `Tray::set_state` |
| Toast | Solo si aparece un proceso `Critical` y pasó el enfriamiento | `windows::show_toast_notification` |
| `rootcause status` | Snapshot completo o `StatusJson` | Nueva captura |
| `rootcause history` | `SnapshotRow` | De SQLite |
| `rootcause incidents` | `IncidentSummary` | De SQLite |
| Extensión VS Code | `StatusJson` | Ejecuta `rootcause status --json` |
| Módulo PowerShell | Varias salidas JSON | Ejecuta `rootcause.exe` |
| Reporte forense | Snapshot completo + `HardwareInfo` | `report::build_report` |

## 7. Qué información sale del equipo

**Esta es la sección que más importa para privacidad. La respuesta corta: casi nada.**

| Vía | ¿Sale del equipo? | Condición |
|---|---|---|
| Telemetría | ❌ **No existe** | Verificable: no hay cliente HTTP entre las dependencias de `Cargo.toml` |
| Comprobación de actualizaciones | ❌ No existe | El binario no consulta versiones remotas |
| Informe de errores | ❌ No existe | |
| Análisis de uso | ❌ No existe | |
| **Adaptador de IA** | ⚠️ **Sí** | Solo si `ai.enabled = true` **y** hay `endpoint` **y** existe la variable de entorno con la clave |
| Barrido activo de red | ⚠️ Genera tráfico local | Solo con `--deep`; pings dentro del propio segmento, nunca a Internet |
| Bloqueo de IP | ➖ Modifica el firewall local | No transmite nada |

### 7.1 Exactamente qué se envía al proveedor de IA

Construido por `ai::build_user_prompt`, sobre un incidente **ya resumido**:

```text
Analiza este incidente de RootCause y devuelve solo JSON.
Título: <incident.title>
Severidad: <incident.severity>
Tipo: <incident.kind>
Resumen: <incident.summary>
Causas probables detectadas: <probable_causes unidas por " | ">
Evidencia: <label=value (kind) por cada item, unidos por " | ">
Acciones recomendadas locales: <recommended_actions unidas por " | ">
```

**Lo que esto implica en la práctica**: la evidencia de un incidente puede incluir nombres
de procesos, rutas de ejecutables (que a menudo contienen el nombre de usuario de Windows),
direcciones IP remotas y, en el peor caso, fragmentos de líneas de comandos. **Todo eso
sale del equipo** cuando se usa esta función.

**Lo que NO se envía**: el snapshot completo, la lista de procesos, el historial, las
baselines, el inventario de la red local ni ningún identificador del equipo añadido por la
aplicación.

**Recomendación honesta**: activar la IA solo con un proveedor de confianza, y entender que
un incidente forense contiene información del equipo por definición.

### 7.2 El archivo temporal de la petición

El cuerpo de la petición se escribe a un archivo en `%TEMP%` antes de invocar PowerShell, y
**se borra siempre** después:

```rust
let result = windows::powershell(&script);
let _ = fs::remove_file(&request_path);
result
```

El borrado ocurre tanto si la llamada tuvo éxito como si falló. **Caso límite**: si el
proceso muere entre la escritura y el borrado, el archivo queda en `%TEMP%`. Contiene el
prompt (evidencia del incidente), **no la clave de API** —esa va en el script, no en el
archivo—.

## 8. Qué datos se presentan al usuario

| Presentación | Transformación aplicada antes de mostrar |
|---|---|
| Tablas de la interfaz | Truncado a ancho fijo (`trunc`), con el valor completo en el tooltip |
| Tablas de la CLI | Truncado (`trunc_cli`); cadenas vacías → `-` (`blank_dash`) |
| Tamaños | Formateados con 1 decimal (`fmt_size_mb`) |
| Marcas de tiempo | UTC convertido a hora local (`with_timezone(&Local)`) para mostrar; **UTC en el almacenamiento** |
| Severidad | Traducida a color y a etiqueta según el idioma activo |
| Textos de interfaz | `i18n::tr(es, en)` según `ui.language` |
| Puntuación de salud | `compute_health_score` → 0–100 y anillo de color |

**Regla consistente**: se almacena en UTC, se muestra en hora local. Un JSON exportado o
un reporte llevan siempre marcas UTC en los campos de datos, y hora local solo en el texto
de encabezado.

## 9. Dónde pueden producirse errores, pérdidas o inconsistencias

Inventario honesto de los puntos débiles del flujo:

| # | Punto | Qué puede ocurrir | Impacto | Mitigación presente |
|---|---|---|---|---|
| 1 | Primera muestra de un proceso | Delta de I/O = 0 | Bajo — se corrige en el ciclo siguiente | Inherente al diseño |
| 2 | Reutilización de PID | Las rachas de anomalía se atribuyen al proceso equivocado durante un ciclo | Bajo | `saturating_sub` evita el desbordamiento; la purga por presencia limita la ventana |
| 3 | PowerShell falla o tarda | Se pierde una fuente completa en ese ciclo | Medio | `unwrap_or_default()`: la captura continúa sin esos datos, **pero sin avisar al usuario** |
| 4 | `load_baseline` devuelve error | **No se reporta ningún cambio** en ese ciclo | **Alto** — detección silenciosamente ciega | Ninguna. `diff_surface` devuelve `false` sin distinguir "no hay baseline" de "no se pudo leer" |
| 5 | `persist_snapshot` falla | Se pierde ese punto del historial | Bajo | ✅ Se convierte en alerta visible |
| 6 | `persist_incident` falla | Se pierde el incidente | Medio | ⚠️ El error se descarta sin avisar |
| 7 | Snapshot e incidente sin transacción común | Puede quedar uno sin el otro | Bajo | Ninguna |
| 8 | `payload_json` no parsea | Ese incidente desaparece del historial | Medio | Se descarta en silencio |
| 9 | Cambio de `refresh_interval_secs` | Los deltas cambian de escala y los umbrales se cruzan antes o después | Medio | Ninguna; no está advertido en la interfaz |
| 10 | Base de datos borrada | Las baselines se resiembran con el estado actual, sea cual sea | **Alto** en un equipo ya comprometido | Ninguna |
| 11 | XML de traza con formato inesperado | Resumen incompleto | Bajo | El campo `limitations` puede reflejarlo |
| 12 | `wpr -status` en un idioma no contemplado | Estado de grabación mal detectado | Bajo | Se cubren inglés y español |
| 13 | Escaneo de temporales incompleto | Total infravalorado | Bajo | ✅ Se anota en `TempOverview::limitations` |

Los puntos **4, 6 y 10** son los de mayor impacto y están recogidos en
[15 · Riesgos y deuda técnica](15-risks-and-technical-debt.md) con su recomendación.

## 10. Datos personales o sensibles procesados

| Categoría | Ejemplos concretos | Dónde queda | Sale del equipo |
|---|---|---|---|
| Identificación del equipo | Nombre del host, marca de CPU, sistema operativo | Memoria, reporte, JSON exportado | No |
| Software instalado | Nombres de procesos, rutas de ejecutables | SQLite, reporte, exportación | Solo vía IA |
| **Ruta de usuario** | `C:\Users\<nombre>\…` embebida en las rutas | SQLite, reporte, exportación | Solo vía IA |
| **Líneas de comandos** | Argumentos completos, que pueden incluir credenciales | Evidencia del incidente | Solo vía IA |
| Actividad de red | IPs remotas, puertos, proceso asociado | Evidencia del incidente | Solo vía IA |
| **Inventario de la red local** | MAC, IP, fabricante y hostname de cada equipo vecino | Tabla `baseline` | No |
| Eventos del sistema | Mensajes de Windows | Evidencia del incidente | Solo vía IA |
| Comportamiento del usuario | Qué acciones ejecutó y cuándo | `audit_log` | No |
| **Credenciales** | — | ❌ Ninguna almacenada | ❌ |

La clave de API de IA **nunca se escribe en disco por la aplicación**: vive solo en una
variable de entorno y se pasa al proceso hijo de PowerShell. El archivo de configuración
guarda el **nombre** de la variable, no su valor.

## 11. Ejemplo de flujo completo: un proceso sospechoso

Trazado paso a paso, desde el origen hasta el reporte. Los datos son ficticios.

**Situación**: un ejecutable llamado `svc_helper.exe` corre desde `%TEMP%`, escribe mucho
en disco y habla con varios destinos públicos.

| # | Etapa | Qué ocurre | Módulo |
|---|---|---|---|
| 1 | Observación | `sysinfo` reporta PID 8842, 12 % CPU, 340 MB RAM, 4 812 MB escritos acumulados | `inspector.rs` |
| 2 | Delta | Baseline anterior 4 654 MB → delta **158 MB** en el intervalo | `inspector.rs` |
| 3 | Clasificación | Escritura ≥ crítico (+40) y ruta en `\temp\` (+24) → score **64** → `Critical` | `rules::classify_process` |
| 4 | Línea de comandos | Cumple dos criterios (crítico y >20 MB) → entra en el lote de 12 | `windows::batch_process_cmdlines` |
| 5 | Conexiones | `netstat` muestra 6 conexiones a IPs públicas distintas | `network::parse_netstat_output` |
| 6 | Resumen de red | `public_unique_destinations = 6` para el PID 8842 | `anomaly::summarize_network` |
| 7 | Señal A | Racha de escritura llega a 2 ≥ `aggressive_write_samples` → `aggressive-disk-write`, score 66 | `anomaly.rs` |
| 8 | Señal B | 6 ≥ `public_destination_count` (4) → `multi-destination-outbound`, score 80 | `anomaly.rs` |
| 9 | Señal C | Ruta en `\temp\` → `suspicious-execution-path` | `anomaly.rs` |
| 10 | Correlación | Tres señales con `pid:8842` → `correlated-anomaly`, score acotado a **100** → `RiskLevel::Critical` | `anomaly::correlate_anomalies` |
| 11 | Alertas | La correlacionada encabeza; veredicto global = `Critical` | `rules::build_alerts` |
| 12 | Incidente | Se deriva con causas probables y evidencia de las tres señales | `rules::derive_incident` |
| 13 | Persistencia | Fila en `incidents` con `payload_json` completo; fila en `snapshots` | `persistence.rs` |
| 14 | Interfaz | Banner rojo, proceso en rojo en el tab Procesos, tarjeta de anomalía en Resumen | `app.rs` |
| 15 | Notificación | Toast de Windows (si pasó el enfriamiento de 90 s) | `windows::show_toast_notification` |
| 16 | Bandeja | Icono a rojo, tooltip con el veredicto | `tray.rs` |
| 17 | Reporte | Al pedirlo, el incidente aparece con su evidencia completa | `report::build_report` |

**Lo que este ejemplo ilustra**: ninguna señal individual era concluyente. La escritura
alta podría ser un backup; los seis destinos, un actualizador; la ruta temporal, un
instalador legítimo. **Es la coincidencia de las tres sobre el mismo proceso lo que
produce un score de 100.** Ese es exactamente el argumento de diseño del producto.

**Lo que este ejemplo NO afirma**: que `svc_helper.exe` sea malware. RootCause dice
"esto se salió de lo habitual, en tres dimensiones a la vez, mira aquí". El juicio es del
usuario, y para eso se le entrega la evidencia.

---

[← 07 · Base de datos](07-database.md) · [Índice](README.md) · [Siguiente: 09 · APIs e integraciones →](09-apis-and-integrations.md)
