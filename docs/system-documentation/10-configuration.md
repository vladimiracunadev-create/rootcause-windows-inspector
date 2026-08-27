# 10 · Configuración

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Archivos de configuración

| Archivo | Ubicación | Formato | Quién lo edita |
|---|---|---|---|
| `rootcause-config.json` | `%LOCALAPPDATA%\RootCauseInspector\` | JSON | El usuario (a mano o desde el tab Configuración) |
| `rootcause-agent-state.json` | Misma carpeta | JSON | **Solo la aplicación.** No editar |
| `rust-toolchain.toml` | Raíz del repositorio | TOML | Desarrollador |
| `rustfmt.toml` | Raíz | TOML | Desarrollador |
| `Cargo.toml` | Raíz | TOML | Desarrollador |
| `.github/workflows/*.yml` | Raíz | YAML | Desarrollador |
| `vscode-extension/package.json` | — | JSON | Desarrollador |

Este documento cubre `rootcause-config.json`, la única configuración de tiempo de
ejecución. La de compilación se cubre en
[13 · Despliegue y operación](13-deployment-and-operations.md).

## 2. Resolución de la ruta

```rust
dirs::data_local_dir()
    .or_else(dirs::data_dir)
    .unwrap_or_else(|| PathBuf::from("."))
    .join(app_name_o_default)
    .join("rootcause-config.json")
```

| Orden | Origen | Resultado típico en Windows |
|---|---|---|
| 1.º | `dirs::data_local_dir()` | `C:\Users\<usuario>\AppData\Local\RootCauseInspector\` |
| 2.º | `dirs::data_dir()` | `C:\Users\<usuario>\AppData\Roaming\RootCauseInspector\` |
| 3.º | Literal `"."` | Directorio de trabajo actual |

Si `app_name` llegara vacío, se sustituye por `"RootCauseInspector"`, evitando escribir en
la raíz de datos del usuario.

Para ver la ruta efectiva:

```powershell
rootcause config show
```

## 3. Comportamiento cuando el archivo no existe o está roto

**La configuración es completamente opcional.** El sistema arranca igual en los cuatro
escenarios:

| Escenario | Resultado | ¿El usuario se entera? |
|---|---|---|
| El archivo no existe | Valores por defecto | No — es el caso normal en la primera ejecución |
| El archivo existe y es válido | Valores del usuario | — |
| El archivo tiene JSON inválido | Valores por defecto | ✅ Alerta *"Configuración con fallback"* en la interfaz |
| El archivo no se puede leer (permisos, disco) | Valores por defecto | ✅ Misma alerta |
| El archivo es válido pero **incompleto** | Los campos ausentes toman su valor por defecto | No — es transparente y deliberado |

El último caso es el que hace que actualizar de versión no requiera migrar el archivo:
todos los campos llevan `#[serde(default)]`, así que un archivo escrito por la versión 0.18
sigue funcionando en la 0.19 y simplemente adquiere `watch_network_devices: true`.

Para materializar el archivo con todos los valores por defecto:

```powershell
rootcause config init
```

**`config init` no sobrescribe** un archivo existente (`write_default_if_missing`).

## 4. Estructura completa

Ocho secciones bajo `RootCauseConfig`:

```mermaid
flowchart TD
    R["RootCauseConfig"]
    R --> C["collection<br/>intervalo y retención"]
    R --> T["thresholds"]
    T --> TP["process<br/>6 umbrales"]
    T --> TT["temp<br/>2 umbrales"]
    R --> A["anomaly<br/>19 campos"]
    R --> AL["alerting<br/>3 campos"]
    R --> RM["remediation<br/>2 campos"]
    R --> RS["resilience<br/>6 campos"]
    R --> AI["ai<br/>5 campos"]
    R --> UI["ui<br/>3 campos"]
```

## 5. `collection` — ritmo y memoria

| Campo | Tipo | Por defecto | Descripción | Consecuencia de cambiarlo |
|---|---|---:|---|---|
| `refresh_interval_secs` | `u64` | `5` | Segundos entre capturas automáticas de la interfaz | ⚠️ **Cambia la escala de todos los deltas.** Ver §5.1 |
| `history_limit` | `usize` | `1000` | Filas conservadas en `snapshots` | Más historial = base mayor y recorte más costoso |
| `incident_limit` | `usize` | `300` | Filas conservadas en `incidents` | Ídem |

### 5.1 El efecto no evidente de `refresh_interval_secs`

Las métricas de I/O y de red son **deltas por intervalo**, no tasas por segundo. Los
umbrales (`io_write_warning_mb`, `aggressive_write_mb`) también están expresados por
intervalo.

Por tanto, **subir el intervalo hace el sistema más sensible**, no menos:

| Intervalo | Un proceso que escribe 8 MB/s produce un delta de | ¿Cruza `io_write_warning_mb` (40)? |
|---|---|---|
| 5 s (por defecto) | 40 MB | Justo en el límite |
| 30 s | 240 MB | Sí, y también el crítico (200) |
| 2 s | 16 MB | No |

Además, las **rachas** de anomalía (`cpu_sustained_samples`, etc.) cuentan muestras, no
tiempo: con intervalo de 5 s, 3 muestras son 15 segundos; con 30 s, son minuto y medio.

**Recomendación**: si se cambia el intervalo, revisar los umbrales de proceso y de anomalía
en la misma sesión. Esta interacción no está advertida en la interfaz — registrada en
[15 · Riesgos](15-risks-and-technical-debt.md).

## 6. `thresholds.process` — clasificación de procesos

Consumidos por `rules::classify_process`.

| Campo | Tipo | Por defecto | Peso que aporta | Motivo generado |
|---|---|---:|---:|---|
| `cpu_warning_percent` | `f32` | `30.0` | +18 | "CPU sostenido (X %)" |
| `cpu_critical_percent` | `f32` | `65.0` | +35 | "CPU alto (X %)" |
| `memory_warning_mb` | `f32` | `1000.0` | +14 | "Memoria moderada-alta (X MB)" |
| `memory_critical_mb` | `f32` | `2500.0` | +28 | "Memoria elevada (X MB)" |
| `io_write_warning_mb` | `f32` | `40.0` | +20 | "Escritura perceptible (X MB)" |
| `io_write_critical_mb` | `f32` | `200.0` | +40 | "Escritura intensa (X MB en el intervalo)" |

**Los pesos no son configurables** — están fijos en el código. Solo se pueden ajustar los
umbrales que los disparan.

Cortes de severidad resultantes: `0–24` Healthy · `25–54` Warning · `55+` Critical.

### 6.1 Cómo ajustarlos con criterio

| Objetivo | Ajuste |
|---|---|
| Menos ruido en un equipo potente | Subir `cpu_warning_percent` a 50 y `memory_warning_mb` a 2000 |
| Más sensibilidad en un equipo modesto | Bajar `cpu_critical_percent` a 50 y `io_write_warning_mb` a 20 |
| Foco en ransomware | Bajar `io_write_critical_mb` a 80 y `anomaly.aggressive_write_mb` a 60 |
| Equipo con base de datos o compilación habitual | Subir `io_write_*` sustancialmente; escribir mucho es su trabajo normal |

> ⚠️ **Nada valida la coherencia de los umbrales.** Poner `cpu_critical_percent` por debajo
> de `cpu_warning_percent` no produce error: simplemente el `if`/`else if` de
> `classify_process` hace que la rama crítica gane siempre y la de advertencia nunca se
> alcance. El test `valores_por_defecto_son_razonables` verifica la coherencia **de los
> valores por defecto**, no de los del usuario.

## 7. `thresholds.temp` — carpetas temporales

| Campo | Tipo | Por defecto | Descripción |
|---|---|---:|---|
| `warning_mb` | `f32` | `250.0` | A partir de aquí, `Warning` |
| `critical_mb` | `f32` | `1024.0` | A partir de aquí, `Critical` |

Se aplican **por entrada**, no al total. Una carpeta de 1,5 GB dispara crítico aunque el
total sea mayor.

## 8. `anomaly` — el detector

La sección más extensa: 19 campos.

### 8.1 Interruptores

| Campo | Tipo | Por defecto | Efecto si se pone `false` |
|---|---|:--:|---|
| `enabled` | `bool` | `true` | **Desactiva todo el motor de anomalías.** `analyze()` devuelve vacío inmediatamente |
| `watch_persistence` | `bool` | `true` | Deja de emitir `persistence-change`. El diff sigue haciéndose y la baseline se mantiene |
| `watch_service_changes` | `bool` | `true` | **No se consulta ni se compara** la superficie de servicios (ahorra una llamada a PowerShell por captura) |
| `watch_network_devices` | `bool` | `true` | Deja de emitir `unknown-device`. El escaneo y el diff siguen ocurriendo |

**Diferencia importante entre los tres últimos**: `watch_service_changes` se comprueba
*antes* de recolectar, así que evita el coste. Los otros dos se comprueban *después* del
diff, así que la baseline se mantiene al día aunque no se emitan eventos — lo que significa
que reactivarlos no produce una avalancha de cambios acumulados.

### 8.2 Umbrales de racha

Cada señal exige **N muestras consecutivas** superando el umbral. Una muestra por debajo
reinicia el contador a cero.

| Campo | Tipo | Por defecto | Señal que dispara |
|---|---|---:|---|
| `cpu_sustained_percent` | `f32` | `55.0` | `sustained-high-cpu` |
| `cpu_sustained_samples` | `u8` | `3` | Ídem — 15 s con el intervalo por defecto |
| `memory_growth_mb` | `f32` | `250.0` | `memory-growth` — crecimiento mínimo entre muestras |
| `memory_growth_samples` | `u8` | `2` | Ídem |
| `aggressive_write_mb` | `f32` | `120.0` | `aggressive-disk-write` |
| `aggressive_write_samples` | `u8` | `2` | Ídem |

### 8.3 Umbrales de red

| Campo | Tipo | Por defecto | Señal | Interpretación |
|---|---|---:|---|---|
| `public_destination_count` | `usize` | `4` | `multi-destination-outbound` | Destinos **públicos** únicos. Patrón compatible con mando y control |
| `local_scan_destination_count` | `usize` | `8` | `local-network-scan` | Destinos **privados** únicos. Patrón compatible con movimiento lateral |

### 8.4 Umbrales de repetición

| Campo | Tipo | Por defecto | Descripción |
|---|---|---:|---|
| `respawn_window_secs` | `u64` | `180` | Ventana para considerar que un proceso "volvió". **También** es la ventana de purga de los mapas de respawn y de scripts |
| `respawn_count` | `u8` | `2` | Reapariciones necesarias para emitir `rapid-respawn` |
| `repetitive_script_count` | `u8` | `3` | Repeticiones de la misma firma de script para emitir `repetitive-script-execution` |

### 8.5 Listas

| Campo | Tipo | Valores por defecto |
|---|---|---|
| `suspicious_path_keywords` | `Vec<String>` | `\temp\`, `\downloads\`, `\appdata\`, `\public\`, `\programdata\` |
| `trusted_process_names` | `Vec<String>` | `system`, `svchost.exe`, `explorer.exe`, `dwm.exe`, `msmpeng.exe` |
| `trusted_path_prefixes` | `Vec<String>` | `c:\windows`, `c:\program files`, `c:\program files (x86)` |
| `suspicious_parent_names` | `Vec<String>` | `powershell.exe`, `cmd.exe`, `wscript.exe`, `cscript.exe`, `mshta.exe`, `rundll32.exe`, `winword.exe`, `excel.exe`, `outlook.exe`, `chrome.exe`, `msedge.exe` |
| `security_service_names` | `Vec<String>` | `WinDefend`, `WdNisSvc`, `MpsSvc`, `wscsvc` |

**Sobre `suspicious_parent_names`**: no son procesos maliciosos, son los que un atacante
suele usar como *vector*. Un ejecutable lanzado por Word o por `mshta.exe` es el patrón
clásico de macro maliciosa o de LOLBin. Que Chrome esté en la lista genera falsos positivos
—descargar y ejecutar un instalador es normal— pero el diseño prefiere señalar de más y
dejar que el usuario juzgue.

**Sobre `security_service_names`**: `WinDefend` (Defender), `WdNisSvc` (inspección de red),
`MpsSvc` (firewall) y `wscsvc` (centro de seguridad). Si alguno se detiene o se
deshabilita, se emite `security-service-disabled`.

> ⚠️ **Las listas se reemplazan, no se extienden.** Si un usuario define
> `trusted_process_names` en su archivo, su lista sustituye por completo a la de defecto.
> Para añadir un proceso hay que repetir los cinco originales más el nuevo.

### 8.6 Ejemplo de sección `anomaly` ajustada

```json
{
  "anomaly": {
    "enabled": true,
    "cpu_sustained_percent": 70.0,
    "cpu_sustained_samples": 4,
    "aggressive_write_mb": 80.0,
    "trusted_process_names": [
      "system", "svchost.exe", "explorer.exe", "dwm.exe", "msmpeng.exe",
      "mi-aplicacion-corporativa.exe"
    ],
    "watch_network_devices": true
  }
}
```

Los campos no mencionados toman su valor por defecto.

## 9. `alerting` — notificaciones

| Campo | Tipo | Por defecto | Descripción |
|---|---|---:|---|
| `max_alerts` | `usize` | `8` | Alertas conservadas por captura. Se aplica con `truncate` **al final**, tras ordenar |
| `notify_on_critical` | `bool` | `true` | Toast de Windows cuando aparece un proceso crítico |
| `notification_cooldown_secs` | `u64` | `90` | Segundos mínimos entre toasts, para no saturar |

**`max_alerts` afecta a lo que se persiste**, no solo a lo que se muestra: `alerts_json` en
la tabla `snapshots` guarda la lista ya truncada.

## 10. `remediation` — acciones

| Campo | Tipo | Por defecto | Efecto real |
|---|---|:--:|---|
| `manual_actions_enabled` | `bool` | `true` | **Sí se lee.** Si es `false`, `terminate_process`, `block_remote_ip` y `stop_service` devuelven error sin actuar |
| `automatic_actions_enabled` | `bool` | `false` | ⚠️ **No lo lee nadie.** Se declara y se serializa, pero ningún código lo consume |

Sobre el segundo campo: que exista y no haga nada es **correcto hoy** —es un interruptor
reservado para una capacidad que el producto declara explícitamente no tener—, pero quien
lo ponga en `true` esperando remediación automática no obtendrá ningún cambio de
comportamiento. Registrado en [15 · Riesgos](15-risks-and-technical-debt.md).

**Uso legítimo de `manual_actions_enabled: false`**: desplegar RootCause en modo
estrictamente observacional, por ejemplo en un equipo bajo investigación donde nadie deba
alterar el estado.

## 11. `resilience` — salud del agente

| Campo | Tipo | Por defecto | Descripción |
|---|---|---:|---|
| `enabled` | `bool` | `true` | Si es `false`, `heartbeat()` no hace nada |
| `heartbeat_interval_secs` | `u64` | `15` | Frecuencia **mínima** de persistencia del latido. El heartbeat se llama cada captura, pero solo escribe a disco si pasó este tiempo |
| `stale_after_secs` | `u64` | `90` | Antigüedad a partir de la cual un latido se considera obsoleto |
| `restart_window_secs` | `u64` | `600` | Ventana para contar cierres abruptos |
| `max_restarts_in_window` | `u8` | `3` | Cierres en la ventana que activan el backoff |
| `watch_config_integrity` | `bool` | `true` | Vigila cambios en el archivo de configuración durante la ejecución |

> ⚠️ **El backoff es informativo.** Cuando `watchdog_backoff_active` se pone en `true`, el
> campo se muestra en la interfaz y en `status --json`, y se registra una auditoría — pero
> **nada impide arrancar ni ralentiza nada**. El README lo describe correctamente como
> "backoff recomendado".

**Efecto de `watch_config_integrity`**: si el archivo cambia mientras la aplicación corre,
el agente pasa a estado `Degraded` y se registra una auditoría `config-integrity-change`.
Esto se dispara también cuando el propio usuario guarda desde el tab Configuración, lo cual
es correcto —el sistema no puede distinguir quién escribió el archivo— pero puede resultar
sorprendente.

## 12. `ai` — integración opcional

| Campo | Tipo | Por defecto | Descripción |
|---|---|---|---|
| `enabled` | `bool` | `false` | **Apagado.** Debe activarse a mano |
| `endpoint` | `String` | `""` | URL del endpoint compatible con OpenAI |
| `model` | `String` | `"gpt-4.1-mini"` | Identificador del modelo |
| `api_key_env_var` | `String` | `"ROOTCAUSE_AI_API_KEY"` | **Nombre** de la variable de entorno con la clave |
| `timeout_secs` | `u64` | `25` | Timeout de la petición |

### 12.1 La regla de oro de los secretos

**El archivo de configuración guarda el NOMBRE de la variable de entorno, nunca su VALOR.**

✅ Correcto:

```json
{
  "ai": {
    "enabled": true,
    "endpoint": "https://ejemplo-proveedor.invalid/v1/chat/completions",
    "model": "gpt-4.1-mini",
    "api_key_env_var": "ROOTCAUSE_AI_API_KEY",
    "timeout_secs": 25
  }
}
```

```powershell
$env:ROOTCAUSE_AI_API_KEY = "sk-EJEMPLO-NO-ES-UNA-CLAVE-REAL"
```

❌ **Nunca hacer esto** — el archivo no tiene ningún campo para la clave, y ponerla en
`api_key_env_var` haría que el sistema buscase una variable de entorno con ese nombre
absurdo y fallara, además de dejar el secreto en disco.

### 12.2 Consideración de privacidad

Activar esta sección hace que **la evidencia de los incidentes salga del equipo**. Ver
[08 · §7.1](08-data-flow.md#71-exactamente-qué-se-envía-al-proveedor-de-ia) para el detalle
exacto de qué se transmite.

`INFERENCIA`: apuntar `endpoint` a un servidor local compatible con la API de OpenAI
permitiría usar la función sin que ningún dato salga del equipo. `REQUIERE VALIDACIÓN`.

## 13. `ui` — interfaz

| Campo | Tipo | Por defecto | Valores | Descripción |
|---|---|---|---|---|
| `language` | `Lang` | `"es"` | `"es"`, `"en"` | Idioma de la interfaz |
| `theme` | `ThemeMode` | `"dark"` | `"dark"`, `"light"`, `"windows"` | Apariencia. `"windows"` sigue al tema del sistema |
| `daily_report` | `bool` | `false` | — | Genera un reporte forense automáticamente al cambiar el día |

Estos tres campos son los únicos editables desde la interfaz **sin reiniciar**: el tab
Configuración los aplica y persiste en el acto.

## 14. Archivo de configuración completo por defecto

Salida de `rootcause config init` con todos los valores por defecto:

```json
{
  "collection": {
    "refresh_interval_secs": 5,
    "history_limit": 1000,
    "incident_limit": 300
  },
  "thresholds": {
    "process": {
      "cpu_warning_percent": 30.0,
      "cpu_critical_percent": 65.0,
      "memory_warning_mb": 1000.0,
      "memory_critical_mb": 2500.0,
      "io_write_warning_mb": 40.0,
      "io_write_critical_mb": 200.0
    },
    "temp": {
      "warning_mb": 250.0,
      "critical_mb": 1024.0
    }
  },
  "anomaly": {
    "enabled": true,
    "cpu_sustained_percent": 55.0,
    "cpu_sustained_samples": 3,
    "memory_growth_mb": 250.0,
    "memory_growth_samples": 2,
    "aggressive_write_mb": 120.0,
    "aggressive_write_samples": 2,
    "public_destination_count": 4,
    "local_scan_destination_count": 8,
    "respawn_window_secs": 180,
    "respawn_count": 2,
    "repetitive_script_count": 3,
    "suspicious_path_keywords": ["\\temp\\", "\\downloads\\", "\\appdata\\", "\\public\\", "\\programdata\\"],
    "trusted_process_names": ["system", "svchost.exe", "explorer.exe", "dwm.exe", "msmpeng.exe"],
    "trusted_path_prefixes": ["c:\\windows", "c:\\program files", "c:\\program files (x86)"],
    "suspicious_parent_names": ["powershell.exe", "cmd.exe", "wscript.exe", "cscript.exe", "mshta.exe", "rundll32.exe", "winword.exe", "excel.exe", "outlook.exe", "chrome.exe", "msedge.exe"],
    "security_service_names": ["WinDefend", "WdNisSvc", "MpsSvc", "wscsvc"],
    "watch_persistence": true,
    "watch_service_changes": true,
    "watch_network_devices": true
  },
  "alerting": {
    "max_alerts": 8,
    "notify_on_critical": true,
    "notification_cooldown_secs": 90
  },
  "remediation": {
    "manual_actions_enabled": true,
    "automatic_actions_enabled": false
  },
  "resilience": {
    "enabled": true,
    "heartbeat_interval_secs": 15,
    "stale_after_secs": 90,
    "restart_window_secs": 600,
    "max_restarts_in_window": 3,
    "watch_config_integrity": true
  },
  "ai": {
    "enabled": false,
    "endpoint": "",
    "model": "gpt-4.1-mini",
    "api_key_env_var": "ROOTCAUSE_AI_API_KEY",
    "timeout_secs": 25
  },
  "ui": {
    "language": "es",
    "theme": "dark",
    "daily_report": false
  }
}
```

*Reconstruido a partir de las funciones `default_*` de `src/config.rs`. El orden real de
las claves lo determina `serde_json::to_string_pretty`.*

## 15. Diferencias entre entornos

**El sistema no tiene concepto de entorno.** No hay perfiles de desarrollo, pruebas o
producción, ni variables que cambien el comportamiento según el entorno. La misma
configuración aplica siempre.

La única diferencia real es la **edición de compilación**:

| Aspecto | Edición GUI (por defecto) | Edición CLI-only |
|---|---|---|
| Sección `ui` | Se usa | **Se ignora** — no hay interfaz que configurar |
| Icono de bandeja | Presente | No compilado |
| Todo lo demás | Idéntico | Idéntico |

La sección `ui` se sigue leyendo y escribiendo en la edición CLI-only (`config.rs` no está
condicionado por feature); simplemente no tiene efecto.

## 16. Banderas de funcionalidad

Dos niveles distintos:

### 16.1 En tiempo de compilación (`Cargo.toml`)

| Feature | Por defecto | Qué incluye |
|---|:--:|---|
| `gui` | ✅ | `eframe`, `egui`, `tray-icon` — interfaz gráfica y bandeja |
| `service` | ❌ | **Documentada pero no declarada.** El comentario de `Cargo.toml` y `src/bin/rootcause-service.rs` explican cómo activarla; hoy no existe en el manifiesto |

### 16.2 En tiempo de ejecución (`rootcause-config.json`)

| Bandera | Por defecto | Apaga |
|---|:--:|---|
| `anomaly.enabled` | ✅ | Todo el motor de detección |
| `anomaly.watch_persistence` | ✅ | Eventos de cambio de autoarranque |
| `anomaly.watch_service_changes` | ✅ | Recolección y diff de servicios |
| `anomaly.watch_network_devices` | ✅ | Eventos de dispositivo desconocido |
| `alerting.notify_on_critical` | ✅ | Toasts |
| `remediation.manual_actions_enabled` | ✅ | Las tres acciones privilegiadas |
| `resilience.enabled` | ✅ | Heartbeat |
| `resilience.watch_config_integrity` | ✅ | Vigilancia del archivo de configuración |
| `ai.enabled` | ❌ | (Enciende) la integración de IA |
| `ui.daily_report` | ❌ | (Enciende) el reporte diario automático |

## 17. Configuraciones sensibles

| Ajuste | Riesgo si se cambia mal |
|---|---|
| `ai.enabled = true` | **La evidencia de los incidentes sale del equipo.** El riesgo depende del proveedor |
| `ai.endpoint` | Un endpoint no confiable recibiría datos del equipo. No se valida que sea HTTPS |
| `remediation.manual_actions_enabled = false` | El producto queda en modo solo lectura. Puede ser deseable, pero sorprende si no se recuerda |
| `anomaly.enabled = false` | **Se apaga la detección forense.** El producto queda como monitor de rendimiento |
| `history_limit` muy alto | Base de datos grande y recorte costoso en cada captura |
| `refresh_interval_secs` muy bajo | Consumo continuo: cada captura lanza varios procesos de PowerShell |
| `refresh_interval_secs` muy alto | Deltas mayores → falsos positivos; rachas mucho más lentas |
| `trusted_process_names` con un ejecutable malicioso | **Ceguera dirigida.** Un atacante con acceso al archivo podría añadirse a la lista |

### 17.1 El archivo de configuración como superficie de ataque

Última fila de la tabla anterior, ampliada porque merece atención:

`rootcause-config.json` está en `%LOCALAPPDATA%` del usuario, sin protección especial más
allá de los permisos NTFS de esa carpeta. Cualquier proceso que corra **con la identidad
del usuario** puede escribirlo. Un atacante que ya tuviera ese nivel de acceso podría:

- Añadir su ejecutable a `trusted_process_names` para que `outside-trusted-baseline` no lo
  señale.
- Poner `anomaly.enabled = false` para apagar toda la detección.
- Subir los umbrales hasta que nada los cruce.
- Poner `manual_actions_enabled = false` para que el usuario no pueda intervenir.

**Mitigación presente**: `resilience.watch_config_integrity` detecta que el archivo
cambió, degrada el estado del agente, lo muestra en la interfaz y lo registra en
`audit_log`. **No lo impide, pero lo hace visible.**

**Límite de esa mitigación**: la huella es FNV-1a, no criptográfica. Un atacante que
conozca la implementación podría, en teoría, construir una configuración maliciosa con la
misma huella. Es un ataque rebuscado —requiere ya tener acceso al equipo— pero es real.
Ver [11 · Seguridad](11-security.md).

## 18. Cómo editar la configuración

### 18.1 Desde la interfaz

Tab **Configuración** (`Ctrl+0`). Permite editar en línea: apariencia, idioma, reporte
diario y los umbrales de proceso y temporales. El botón Guardar persiste con
`ConfigManager::save_to_path` y aplica **sin reiniciar**.

### 18.2 A mano

1. Cerrar RootCause (evita que la vigilancia de integridad marque el cambio como
   sospechoso durante la ejecución).
2. Editar `%LOCALAPPDATA%\RootCauseInspector\rootcause-config.json`.
3. Verificar que el JSON es válido.
4. Abrir RootCause. Si el JSON estaba roto, aparecerá la alerta de fallback.

### 18.3 Reiniciar a los valores de fábrica

```powershell
Remove-Item "$env:LOCALAPPDATA\RootCauseInspector\rootcause-config.json"
```

```powershell
rootcause config init
```

Esto **no** afecta al historial, a los incidentes ni a las baselines: son archivos
distintos.

---

[← 09 · APIs e integraciones](09-apis-and-integrations.md) · [Índice](README.md) · [Siguiente: 11 · Seguridad →](11-security.md)
