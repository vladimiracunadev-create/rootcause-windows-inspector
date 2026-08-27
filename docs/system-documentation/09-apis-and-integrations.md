# 09 · APIs e integraciones

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Naturaleza de las interfaces del sistema

**RootCause no expone ningún servidor.** No hay API HTTP, ni gRPC, ni WebSocket, ni named
pipe, ni socket de ningún tipo. No abre puertos de escucha.

Su superficie de integración es de **cuatro tipos**, todos basados en ejecutar el binario:

| Tipo | Mecanismo | Consumidores |
|---|---|---|
| **CLI de salida** | `rootcause <comando>` → stdout/stderr + código de salida | Scripts, tareas programadas |
| **Contrato JSON** | `--json` o `snapshot --output` | Extensión VS Code, módulo PowerShell, tableros externos |
| **Archivos de salida** | JSON exportado, reporte Markdown, análisis de traza | Cualquier herramienta |
| **Cliente saliente** | HTTPS al proveedor de IA (opt-in) | Un único destino configurable |

```mermaid
flowchart LR
    subgraph EXT["Consumidores"]
        VS["Extensión VS Code"]
        PS["Módulo PowerShell"]
        SCR["Scripts / tareas programadas"]
        TAB["Tableros externos"]
    end
    EXE["rootcause.exe"]
    subgraph SAL["Salidas"]
        SO["stdout / stderr<br/>+ código de salida"]
        JS["JSON"]
        MD["Markdown"]
    end
    subgraph OS["Windows"]
        PWSH["PowerShell"]
        NAT["netstat · taskkill · wpr · tracerpt · docker"]
        FW["Firewall"]
    end
    IA["Proveedor de IA<br/>HTTPS · opt-in"]

    VS -->|status --json| EXE
    PS -->|varios comandos| EXE
    SCR --> EXE
    EXE --> SO --> TAB
    EXE --> JS --> TAB
    EXE --> MD
    EXE --> PWSH
    EXE --> NAT
    EXE --> FW
    EXE -.->|solo si enabled| IA
```

## 2. Interfaz de línea de comandos

### 2.1 Contrato general

| Aspecto | Comportamiento |
|---|---|
| Invocación | `rootcause <comando> [args] [flags]` |
| Salida normal | `stdout` |
| Errores | `stderr` |
| Código de salida | `0` éxito · `1` cualquier error |
| Formato de datos | Texto legible por defecto; JSON con `--json` |
| Codificación | UTF-8 |
| Parseo de argumentos | Manual, sin librería. **Los flags desconocidos se ignoran en silencio** |

> ⚠️ **Advertencia para automatización.** `rootcause status --jsom` (con errata) se ejecuta
> sin error y devuelve **texto**, no JSON, con código de salida `0`. Un script que confíe
> solo en el código de salida puede fallar de forma silenciosa. Recomendación: validar que
> la salida parsea como JSON antes de usarla.

### 2.2 Catálogo de comandos

Ver [05 · §13](05-technical-reference.md#13-comandos-de-la-cli) para la tabla completa.
Aquí, el detalle de los que devuelven datos estructurados:

#### `rootcause status --json`

Ejecuta una captura nueva y devuelve `StatusJson`, una **proyección reducida y estable**
del snapshot. Es el contrato de integración principal.

```json
{
  "severity": "Warning",
  "agent_status": "Saludable",
  "agent_summary": "Heartbeat local y control básico de resiliencia activos.",
  "last_heartbeat_at": "2026-08-26T14:32:07.412+00:00",
  "config_integrity_changed": false,
  "unexpected_shutdown_detected": false,
  "watchdog_backoff_active": false,
  "cpu_percent": 23.4,
  "ram_percent": 61.2,
  "ram_used_gb": 9.8,
  "ram_total_gb": 16.0,
  "io_mbps": 12.7,
  "io_write_mb": 8.1,
  "network_rx_mb": 0.9,
  "network_tx_mb": 0.3,
  "alert_count": 2,
  "anomaly_count": 1,
  "highest_risk_level": "Medio",
  "root_cause_hypothesis": "picos de red asociados a proceso fuera de linea base",
  "primary_reason": "Servicio de actualización activo",
  "dominant_process": "TiWorker.exe (7412)",
  "config_path": "C:\\Users\\ejemplo\\AppData\\Local\\RootCauseInspector\\rootcause-config.json",
  "incident_available": true
}
```

*(Valores de ejemplo, no de una ejecución real.)*

**Notas sobre los campos:**

| Campo | Valores posibles | Notas |
|---|---|---|
| `severity` | `"Healthy"` · `"Warning"` · `"Critical"` | Representación `Debug` del enum, **en inglés** |
| `agent_status` | `"Saludable"` · `"Degradado"` · `"Recuperado"` | `label()`, **en español** — inconsistencia de idioma respecto a `severity` |
| `highest_risk_level` | `"Bajo"` · `"Medio"` · `"Alto"` · `"Critico"` · `null` | En español, sin tilde en `"Critico"` |
| `io_mbps` | `f32` | **El nombre engaña**: es `io_read_mb_delta + io_write_mb_delta`, MB por intervalo, **no** MB por segundo |
| `dominant_process` | `"nombre (pid)"` o `"Sin datos"` | |
| `config_path` | Ruta absoluta | Contiene el nombre de usuario de Windows |

La mezcla de idiomas y el nombre `io_mbps` están registrados como deuda en
[15 · Riesgos](15-risks-and-technical-debt.md). **Cambiarlos rompería a los consumidores
existentes**, así que la recomendación es documentarlos, no corregirlos sin versionar.

#### `rootcause snapshot --output <ruta>`

Serializa el `SystemSnapshot` **completo** —todos los procesos, todas las conexiones, todos
los eventos, el escaneo de red, las anomalías, el incidente y el estado de precisión— como
JSON. Es lo que hay que usar cuando `status --json` se queda corto.

Estructura de primer nivel: ver
[05 · §4.1](05-technical-reference.md#41-systemsnapshot--tipo-central).

#### `rootcause history [N] --json`

Array de `SnapshotRow` con las últimas N capturas del historial SQLite.

#### `rootcause incidents [N] --json`

Array de `IncidentSummary` completos, reconstruidos desde `payload_json`.

#### `rootcause autostart --json`

Array de `PersistenceEntry`, cada uno con su campo `change_status`
(`"unchanged"` · `"added"` · `"modified"` · `"removed"`, en minúsculas).

#### `rootcause services --json`

Array de `WatchedItem` de la superficie `service`, con `change_status`.

#### `rootcause network [--deep] --json`

Objeto `NetworkScan` con el array `devices`. Con `--deep` incluye nombres resueltos y los
equipos descubiertos por el barrido activo.

#### `rootcause docker --json`

Objeto `DockerScan` con categorías, imágenes, volúmenes y espacio recuperable. Si Docker no
está disponible, devuelve el objeto con la marca de no disponible y un mensaje, **no un
error**.

#### `rootcause config show --json`

Objeto `ConfigView` con `path` y la configuración efectiva completa. **No contiene ningún
secreto**: solo el *nombre* de la variable de entorno de la clave de IA.

### 2.3 Estabilidad del contrato

`NO DOCUMENTADO EN EL REPOSITORIO` — no existe una política declarada de versionado del
contrato JSON. `INFERENCIA` a partir de la estructura del código:

| Salida | Estabilidad esperada | Razón |
|---|---|---|
| `StatusJson` | **Alta** | Struct dedicado, campos explícitos, cambiarlo rompería la extensión de VS Code |
| `SnapshotRow`, `IncidentSummary`, `PersistenceEntry`, `WatchedItem`, `NetworkScan` | **Media** | Son los modelos internos serializados; añadir un campo es transparente, renombrar no |
| `SystemSnapshot` completo | **Media-baja** | Es el modelo interno entero; evoluciona con el producto |

**Recomendación para un integrador**: consumir `status --json` y tolerar campos nuevos.

## 3. Módulo PowerShell

**Ubicación**: `packaging/powershell/RootCause.psm1`
**Distribución**: como artefacto `RootCause.psm1` del release.
**Requisito**: `rootcause.exe` instalado o en el `PATH`.

```powershell
Import-Module .\RootCause.psm1
```

### 3.1 Cmdlets exportados

| Cmdlet | Comando subyacente | Devuelve |
|---|---|---|
| `Get-RootCauseStatus` | `rootcause status --json` | Objeto de estado |
| `Get-RootCauseProcesses` | `rootcause snapshot` | Procesos del snapshot |
| `Get-RootCauseHistory` | `rootcause history --json` | Filas del historial |
| `Invoke-RootCauseExport` | `rootcause export` | Ruta del archivo |
| `Stop-RootCauseProcess` | `rootcause kill <PID>` | Resultado |
| `Block-RootCauseIp` | `rootcause block-ip <IP>` | Resultado |
| `Stop-RootCauseService` | `rootcause stop-service <nombre>` | Resultado |
| `Start-RootCauseCapture` | `rootcause wpr start` | Resultado |
| `Stop-RootCauseCapture` | `rootcause wpr stop` | Resultado |

**Helper interno** (no exportado): `Resolve-RootCauseExe` localiza el ejecutable.

### 3.2 Naturaleza

Es un **envoltorio delgado**: cada cmdlet ejecuta el binario y convierte la salida JSON en
objetos de PowerShell. No implementa lógica propia ni accede a la base de datos.

## 4. Extensión de VS Code

**Ubicación**: `vscode-extension/`
**Distribución**: `RootCause-VSCode-Extension.vsix`
**Publisher**: `vladimiracunadev-create`

> ⚠️ **Desincronización de versión.** `vscode-extension/package.json` declara
> `"version": "0.9.0"` mientras el producto va por `0.19.0`. Es una versión independiente
> del artefacto, pero la diferencia es lo bastante grande como para confundir. Registrado
> en [15 · Riesgos](15-risks-and-technical-debt.md).

### 4.1 Cómo funciona

```typescript
const { stdout } = await execFileAsync(exe, ['status', '--json'], { timeout: 8000 });
return JSON.parse(stdout.trim()) as RootCauseStatus;
```

Activación: `onStartupFinished`. Después, un temporizador ejecuta `rootcause status --json`
cada `refreshIntervalSeconds`.

**La extensión solo consume cuatro campos** de los 24 que devuelve `StatusJson`:

```typescript
interface RootCauseStatus {
    severity: string;
    cpu_percent: number;
    ram_percent: number;
    io_mbps?: number;
}
```

Esto es relevante para la compatibilidad: **añadir campos a `StatusJson` no rompe la
extensión**; renombrar cualquiera de esos cuatro, sí.

### 4.2 Comportamiento en la barra de estado

| Severidad recibida | Icono | Fondo |
|---|---|---|
| `critical` | `$(error)` | `statusBarItem.errorBackground` |
| `warning` / `high` | `$(warning)` | Normal |
| `medium` | `$(info)` | Normal |
| Otro | `$(check)` | Normal |
| Sin datos (fallo o timeout) | `$(error)` + "sin datos" | `statusBarItem.warningBackground` |

Nótese que el mapeo acepta tanto los valores de `Severity` (`critical`, `warning`) como los
de `RiskLevel` (`high`, `medium`), aunque `StatusJson.severity` solo emite los primeros. Es
defensa de sobra, no un error.

Alerta emergente: solo en la **transición** a crítico (`lastSeverity !== 'critical'`), no en
cada refresco.

Si el binario falla o supera los 8 s de timeout, `fetchStatus` devuelve `null` y la barra
muestra "sin datos". **La extensión nunca lanza excepciones al usuario.**

### 4.3 Comandos y configuración

| Comando | Título |
|---|---|
| `rootcause.refresh` | RootCause: Actualizar estado del sistema |
| `rootcause.export` | RootCause: Exportar snapshot a JSON |
| `rootcause.openPanel` | RootCause: Abrir panel de diagnóstico |

| Opción | Tipo | Por defecto | Rango |
|---|---|---|---|
| `rootcause.executablePath` | string | `"rootcause"` | — |
| `rootcause.refreshIntervalSeconds` | number | `15` | 5–120 |
| `rootcause.showStatusBar` | boolean | `true` | — |
| `rootcause.alertOnCritical` | boolean | `true` | — |

## 5. Integración con IA (saliente, opcional)

### 5.1 Estado por defecto

**Desactivada.** `AiConfig::enabled = false`. Requiere tres condiciones simultáneas para
funcionar: `ai.enabled = true`, `ai.endpoint` no vacío, y la variable de entorno nombrada
en `ai.api_key_env_var` definida.

### 5.2 Protocolo

| Aspecto | Valor |
|---|---|
| Transporte | HTTPS mediante `Invoke-RestMethod` de PowerShell |
| Método | `POST` |
| Autenticación | Cabecera `Authorization: Bearer <clave>` |
| Content-Type | `application/json` |
| Timeout | `ai.timeout_secs`, 25 s por defecto |
| Formato esperado | Compatible con la API de chat de OpenAI |
| Reintentos | **Ninguno** |
| Límite de peticiones | Ninguno impuesto por el cliente |

### 5.3 Cuerpo de la petición

```json
{
  "model": "gpt-4.1-mini",
  "temperature": 0.1,
  "response_format": { "type": "json_object" },
  "messages": [
    {
      "role": "system",
      "content": "Eres un analista SRE. Responde solo JSON con las claves summary, probable_causes, suggested_actions, confidence y warnings."
    },
    {
      "role": "user",
      "content": "Analiza este incidente de RootCause y devuelve solo JSON.\nTítulo: …"
    }
  ]
}
```

`temperature: 0.1` busca respuestas deterministas. `response_format` pide JSON, aunque el
código **no confía en que se respete** — ver §5.5.

### 5.4 Respuesta esperada

Se navega `choices[0].message.content`, y ese contenido debe parsear como:

```json
{
  "summary": "…",
  "probable_causes": ["…"],
  "suggested_actions": ["…"],
  "confidence": "alta",
  "warnings": ["…"]
}
```

**Las cinco claves son obligatorias**: `AiOutputShape` no declara `#[serde(default)]` en
ninguna, así que una respuesta a la que le falte alguna produce error de parseo.

### 5.5 Tolerancia a modelos que no siguen instrucciones

```rust
fn strip_code_fences(text: &str) -> &str {
    if let Some(rest) = trimmed.strip_prefix("```json") { … }
    if let Some(rest) = trimmed.strip_prefix("```") { … }
    trimmed
}
```

Algunos modelos devuelven el JSON pedido envuelto en un bloque de código Markdown a pesar
de `response_format`. Esta función lo desenvuelve. Es la única concesión del proyecto a una
peculiaridad de un tercero, y tiene test propio.

### 5.6 Manejo de errores

| Fallo | Mensaje | Impacto en el resto del sistema |
|---|---|---|
| IA desactivada | "La integración IA está desactivada en la configuración" | Ninguno |
| Falta endpoint | "Falta ai.endpoint en la configuración" | Ninguno |
| Falta la variable de entorno | "No existe la variable de entorno X con la API key" | Ninguno |
| Respuesta no es JSON | "La respuesta del proveedor IA no es JSON válido" | Ninguno |
| Estructura inesperada | "No se encontró choices[0].message.content…" | Ninguno |
| Contenido no cumple el formato | "El contenido generado por IA no respeta el JSON esperado…" | Ninguno |

**Garantía de diseño**: si la IA falla, la captura ya ocurrió, el incidente ya está
persistido y las alertas ya se mostraron. El error se audita. **La IA solo puede añadir
información, nunca quitarla.**

### 5.7 Compatibilidad de proveedores

`REQUIERE VALIDACIÓN` — el repositorio no declara proveedores probados. `INFERENCIA` a
partir del formato: cualquier endpoint que implemente la API de chat de OpenAI debería
funcionar, incluidos servidores locales compatibles (Ollama con capa OpenAI, LM Studio,
vLLM), lo que permitiría usar la función **sin que ningún dato salga del equipo**.

## 6. Integraciones con utilidades del sistema

Estas no son APIs de red: son procesos hijos. Se documentan aquí porque son
funcionalmente el punto de integración más importante del sistema.

### 6.1 PowerShell

**El más crítico.** Sin él se pierden eventos, servicios, autoarranque, red local, toast y
la función de IA.

Invocación: `powershell -NoProfile -ExecutionPolicy Bypass -Command <script>`

| Flag | Por qué |
|---|---|
| `-NoProfile` | Arranque más rápido y sin efectos del perfil del usuario |
| `-ExecutionPolicy Bypass` | El script va inline en `-Command`, no como archivo; evita bloqueo por política |
| `-Command` | Ejecuta el script y devuelve la salida |

Cada script va precedido de la fijación de codificación UTF-8. Ver
[06 · §8.1](06-deep-code-explanation.md#81-powershell--dos-decisiones-no-obvias).

**Cmdlets usados**: `Get-NetRoute`, `Get-NetIPAddress`, `Get-NetNeighbor`, `Get-WinEvent`,
`Get-Service`, `Get-CimInstance`, `Get-ItemProperty`, `Get-ChildItem`, `Get-ScheduledTask`,
`New-NetFirewallRule`, `Stop-Service`, `Invoke-RestMethod`, `Test-Connection`,
`ConvertTo-Json`.

### 6.2 Contratos de los procesos hijos

| Comando | Argumentos | Salida esperada | Si falla |
|---|---|---|---|
| `netstat` | `-ano -n` | Tabla de texto | Lista de conexiones vacía |
| `taskkill` | `/PID <n> /T /F` | Confirmación | Error propagado al usuario |
| `where` | `<comando>` | Ruta si existe | `false` |
| `wpr` | `-start`, `-stop`, `-cancel`, `-status`, `-marker` | Texto | Error con mensaje explicativo |
| `tracerpt` | `<etl> -o <xml> -of XML -lr -summary <txt>` | Archivos generados | Error |
| `docker` | `system df --format json`, `image prune`, `builder prune` | JSON o texto | `DockerScan::unavailable` |

### 6.3 Efectos persistentes en el sistema

Tres integraciones dejan huella más allá de la ejecución:

| Acción | Efecto | ¿Se revierte? |
|---|---|---|
| `block-ip` | Regla de firewall `RootCause block <IP>` | ❌ **No.** Sobrevive a la desinstalación; hay que borrarla a mano |
| `stop-service` | Servicio detenido | ➖ Vuelve al reiniciar si su `StartMode` es automático |
| `kill` | Proceso terminado con su árbol | ➖ Definitivo para esa instancia |

## 7. Formatos de intercambio de archivos

| Archivo | Formato | Contenido | Consumidor |
|---|---|---|---|
| `rootcause-snapshot-<fecha>.json` | JSON | `SystemSnapshot` completo | Cualquier herramienta |
| `rootcause-history-backup.json` | JSON | Array de `SnapshotRow` | Inspección manual |
| `rootcause-<fecha>.md` | Markdown | Reporte forense legible | Personas, control documental |
| `trace-analysis.json` | JSON | `TraceAnalysisSummary` | La propia aplicación y herramientas externas |
| `<traza>.etl` | ETL binario | Traza de eventos de Windows | **Windows Performance Analyzer** |
| `<traza>.xml` + `summary.txt` | XML / texto | Salida cruda de `tracerpt` | Herramientas de análisis |
| `SHA256SUMS.txt` | Texto | Hashes de los artefactos del release | `Get-FileHash` |

El `.etl` merece mención aparte: es el formato **estándar de Microsoft**, así que la
evidencia capturada por RootCause se puede abrir en WPA o en cualquier herramienta del
ecosistema. No es un formato propietario.

## 8. Webhooks, reintentos y límites

| Mecanismo | Estado |
|---|---|
| Webhooks entrantes | ❌ No existen — no hay servidor |
| Webhooks salientes | ❌ No existen |
| Reintentos | ❌ Ninguna operación reintenta. Un fallo se reporta y se sigue |
| Límite de peticiones | ❌ No se impone ninguno |
| Enfriamiento | ✅ Solo uno: `notification_cooldown_secs` (90 s) entre toasts críticos |
| Backoff | ⚠️ Solo el del agente, y es **una recomendación visible, no una restricción aplicada** |
| Circuit breaker | ❌ No existe |
| Timeout | ✅ Solo en la llamada de IA (`ai.timeout_secs`) y en la extensión de VS Code (8 s) |

**Nota para un integrador**: la ausencia de timeout en las invocaciones a PowerShell
significa que `Command::output()` puede bloquear indefinidamente si un cmdlet se cuelga.
Registrado en [15 · Riesgos](15-risks-and-technical-debt.md).

## 9. Dependencias con proveedores externos

| Proveedor | Criticidad | Qué pasa si no está |
|---|---|---|
| Microsoft Windows | **Total** | El producto no tiene sentido fuera de Windows |
| PowerShell | **Alta** | Se pierden 5 de las 9 fuentes de datos |
| Windows Performance Toolkit | Baja | El modo de precisión se muestra como no disponible |
| Docker | Muy baja | La sección Docker se muestra como no disponible |
| Proveedor de IA | Nula | La función se muestra desactivada |
| GitHub (Actions, Releases, Pages) | Nula para el usuario | Solo afecta a la publicación |
| Gestores de paquetes | Nula | Solo afecta a un canal de instalación |

**Ningún proveedor externo es necesario para el funcionamiento diario** salvo el propio
Windows y su PowerShell.

## 10. Ejemplos de integración

### 10.1 Monitorización en una tarea programada

```powershell
$estado = rootcause status --json | ConvertFrom-Json
if ($estado.severity -eq 'Critical') {
    Write-Output "$(Get-Date -Format o) CRITICO: $($estado.primary_reason)"
}
```

### 10.2 Captura periódica de evidencia

```powershell
rootcause snapshot --output "D:\evidencia\snap-$(Get-Date -Format yyyyMMdd-HHmmss).json"
```

### 10.3 Vigilancia de cambios de autoarranque

```powershell
$cambios = rootcause autostart --json | ConvertFrom-Json | Where-Object { $_.change_status -ne 'unchanged' }
if ($cambios) { $cambios | Format-Table entry_kind, name, change_status }
```

### 10.4 Reporte forense diario

```powershell
rootcause report --output "D:\reportes\rootcause-$(Get-Date -Format yyyyMMdd).md"
```

### 10.5 Comprobación de red desde un script

```powershell
$red = rootcause network --json | ConvertFrom-Json
if ($red.new_devices -gt 0) { Write-Warning "Equipos nuevos en el segmento: $($red.new_devices)" }
```

> Todos los ejemplos usan rutas ficticias y no incluyen ningún secreto.

---

[← 08 · Flujo de datos](08-data-flow.md) · [Índice](README.md) · [Siguiente: 10 · Configuración →](10-configuration.md)
