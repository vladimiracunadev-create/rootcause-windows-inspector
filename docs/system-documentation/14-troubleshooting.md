# 14 · Solución de problemas

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## Cómo usar esta guía

Cada entrada sigue el mismo formato: **síntoma → causa probable → diagnóstico → solución →
archivos relacionados → riesgo de la solución**.

> ⚠️ **Antes de empezar: no hay logs.** El sistema no escribe ningún archivo de registro.
> El diagnóstico se basa en lo que muestra la interfaz, en la salida de la CLI y en
> reproducir a mano los comandos que la aplicación ejecuta por dentro. Esta carencia está
> registrada en [15 · Riesgos](15-risks-and-technical-debt.md).

**Herramienta de diagnóstico de primera línea:**

```powershell
rootcause status
```

Si funciona, el motor arranca, la base de datos abre y la recolección básica opera.

---

## A. Compilación

### A-01 · `error: linker 'link.exe' not found`

| | |
|---|---|
| **Causa** | Faltan los Visual Studio Build Tools, o una shell bash/MSYS2 resolvió el `link.exe` equivocado |
| **Diagnóstico** | `where link` — si devuelve una ruta bajo MSYS2 o Git, es el problema |
| **Solución** | Instalar Build Tools con la carga *Desktop development with C++*. Compilar desde PowerShell, no desde bash |
| **Archivos** | `run_check.ps1`, `run_fmt.ps1` — existen exactamente por esto: fijan el `PATH` antes de invocar `cargo` |
| **Riesgo** | Ninguno |

Es el problema de entorno documentado en `docs/PLAN_MAESTRO.md` §VI. Los dos scripts de
conveniencia contienen **rutas absolutas de la máquina del autor**; otro desarrollador debe
editar su primera línea.

### A-02 · `error: failed to run custom build command for 'winres'`

| | |
|---|---|
| **Causa** | `build.rs` no encuentra `assets/rootcause.ico` |
| **Diagnóstico** | `ls assets/rootcause.ico` |
| **Solución** | Clonar el repositorio completo; el icono está versionado |
| **Archivos** | `build.rs`, `assets/rootcause.ico` |
| **Riesgo** | Ninguno |

### A-03 · Errores de sintaxis inesperados, o `edition2024 is required`

| | |
|---|---|
| **Causa** | Toolchain de Rust demasiado antiguo. El proyecto usa la edición 2024 |
| **Diagnóstico** | `cargo --version` y `rustup show active-toolchain` |
| **Solución** | `rustup update stable` |
| **Archivos** | `rust-toolchain.toml`, `Cargo.toml` |
| **Riesgo** | Ninguno |

### A-04 · La primera compilación tarda muchísimo

| | |
|---|---|
| **Causa** | Esperado. `rusqlite` con feature `bundled` compila SQLite desde C, y el perfil de release usa `lto = true` con `codegen-units = 1` |
| **Diagnóstico** | `cargo build --timings` |
| **Solución** | Esperar. Las siguientes reutilizan `target/`. Para iterar, usar `cargo build` (depuración) en vez de `--release` |
| **Archivos** | `Cargo.toml` |
| **Riesgo** | Ninguno |

### A-05 · CI falla por formato

| | |
|---|---|
| **Causa** | `cargo fmt --all -- --check` encontró diferencias |
| **Diagnóstico** | Ejecutar el mismo comando en local |
| **Solución** | `powershell.exe -ExecutionPolicy Bypass -File run_fmt.ps1` y volver a hacer commit |
| **Archivos** | `rustfmt.toml` |
| **Riesgo** | Ninguno |

### A-06 · CI falla por clippy

| | |
|---|---|
| **Causa** | El pipeline usa `-D warnings`: **cualquier** advertencia rompe la construcción |
| **Diagnóstico** | `cargo clippy --all-targets --all-features -- -D warnings` |
| **Solución** | Corregir la advertencia. Evitar `#[allow]` salvo con justificación en un comentario |
| **Archivos** | `.github/workflows/ci.yml` |
| **Riesgo** | Suprimir la advertencia oculta un problema real |

### A-07 · Compila la edición GUI pero falla la CLI-only

| | |
|---|---|
| **Causa** | Código nuevo que usa `egui` sin el guard `#[cfg(feature = "gui")]` |
| **Diagnóstico** | `cargo build --release --no-default-features` |
| **Solución** | Añadir el guard, o mover el código a `app.rs` |
| **Archivos** | `src/main.rs`, `src/services/tray.rs` |
| **Riesgo** | Ninguno |

> ⚠️ **`ci.yml` no compila la edición CLI-only.** Este fallo no se detecta hasta el pipeline
> de release. Añadir un paso `cargo build --release --no-default-features` a `ci.yml`
> cerraría el hueco con una línea.

---

## B. Arranque y ejecución

### B-01 · SmartScreen bloquea el instalador

| | |
|---|---|
| **Causa** | Los binarios **no están firmados digitalmente**. Documentado y asumido |
| **Diagnóstico** | Es el comportamiento esperado en la primera ejecución |
| **Solución** | Verificar el hash contra `SHA256SUMS.txt` y después "Más información" → "Ejecutar de todas formas" |
| **Archivos** | `SECURITY.md` |
| **Riesgo** | ⚠️ **Verificar siempre el hash antes.** Es el único control de integridad disponible |

```powershell
Get-FileHash .\RootCause-Setup.exe -Algorithm SHA256
```

### B-02 · `Error al inicializar el motor de inspección`

| | |
|---|---|
| **Causa** | Falló `InspectorService::new`: no se pudo crear la carpeta de datos, abrir SQLite o inicializar el monitor de resiliencia |
| **Diagnóstico** | `rootcause status` — el mensaje completo va a `stderr`. Comprobar que existe y es escribible `%LOCALAPPDATA%\RootCauseInspector\` |
| **Solución** | Verificar permisos. Si la base está corrupta, borrarla (ver el aviso de B-03) |
| **Archivos** | `src/services/inspector.rs`, `src/services/persistence.rs` |
| **Riesgo** | Borrar la base pierde las baselines |

### B-03 · La base de datos está corrupta

| | |
|---|---|
| **Causa** | Corte abrupto durante una escritura, o disco con errores |
| **Diagnóstico** | Abrirla con un cliente SQLite y ejecutar `PRAGMA integrity_check` |
| **Solución** | Restaurar desde copia. Si no hay copia, borrar el archivo: se recrea vacío |
| **Archivos** | `%LOCALAPPDATA%\RootCauseInspector\rootcause-history.db` |
| **Riesgo** | 🔴 **Alto.** Ver aviso |

> 🔴 **Borrar la base no es una limpieza, es una decisión forense.** Se pierden las tres
> baselines (autoarranque, servicios, red conocida). La siguiente ejecución las siembra de
> nuevo **en silencio**, con el estado actual del equipo. Si ese estado ya estaba
> comprometido, el compromiso pasa a ser el "estado bueno conocido" y **deja de reportarse
> para siempre**. Antes de borrar: exportar un snapshot y generar un reporte forense.

### B-04 · Alerta "Configuración con fallback"

| | |
|---|---|
| **Causa** | `rootcause-config.json` tiene JSON inválido o no se pudo leer |
| **Diagnóstico** | `rootcause config show` muestra la ruta. Validar el JSON con cualquier editor |
| **Solución** | Corregir el JSON, o borrarlo y ejecutar `rootcause config init` |
| **Archivos** | `%LOCALAPPDATA%\RootCauseInspector\rootcause-config.json` |
| **Riesgo** | Borrarlo pierde los ajustes personalizados |

**No es un fallo grave**: el sistema ya está funcionando con los valores por defecto.

### B-05 · Alerta "Persistencia con advertencia"

| | |
|---|---|
| **Causa** | Falló la escritura del historial: disco lleno, permisos, o base bloqueada por otro proceso |
| **Diagnóstico** | Comprobar espacio libre y si hay otra instancia de RootCause abierta |
| **Solución** | Liberar espacio; cerrar la otra instancia |
| **Archivos** | `src/services/persistence.rs` |
| **Riesgo** | Ninguno. Solo se pierde ese punto del historial; la aplicación sigue |

### B-06 · La ventana se abre demasiado pequeña o cortada

| | |
|---|---|
| **Causa** | `SystemParametersInfoW` falló y se usó el tamaño de respaldo (1200×700), o hay una configuración de DPI inusual |
| **Diagnóstico** | Comparar con la resolución y el escalado del sistema |
| **Solución** | Redimensionar a mano. El mínimo es 760×560 puntos |
| **Archivos** | `src/main.rs` — `work_area_points` |
| **Riesgo** | Ninguno |

### B-07 · Iconos que aparecen como "□" (tofu)

| | |
|---|---|
| **Causa** | La fuente NotoEmoji empaquetada por egui no contiene ese glifo |
| **Diagnóstico** | Visual |
| **Solución** | Usar solo emoji cubiertos por la fuente, o dibujar el icono con el `Painter` |
| **Archivos** | `src/app.rs` — `Tab::ALL`, `draw_ic` y familia |
| **Riesgo** | Ninguno |

Es un problema conocido y ya mitigado: los iconos de estado se dibujan a mano precisamente
por esto. Si aparece uno nuevo, es que se añadió un emoji no cubierto.

---

## C. Recolección de datos

### C-01 · Los tabs Servicios o Eventos aparecen vacíos

| | |
|---|---|
| **Causa** | PowerShell falló, no está disponible, o faltan permisos |
| **Diagnóstico** | Reproducir a mano lo que hace la aplicación (ver abajo) |
| **Solución** | Ejecutar RootCause como administrador |
| **Archivos** | `src/services/windows.rs` — `relevant_services`, `recent_system_events` |
| **Riesgo** | Ninguno |

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Service | Select-Object -First 3 | ConvertTo-Json"
```

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-WinEvent -MaxEvents 3 -LogName System | ConvertTo-Json"
```

> **Este síntoma fue una regresión real** en versiones anteriores, causada por tratar como
> error cualquier código de salida distinto de cero de PowerShell. Ya está corregido:
> `windows::powershell` solo falla si además no hubo salida útil. Si vuelve a aparecer, la
> causa es otra.

### C-02 · Acentos que se muestran como "□" en nombres de servicios o mensajes

| | |
|---|---|
| **Causa** | Codificación OEM en la salida de PowerShell en lugar de UTF-8 |
| **Diagnóstico** | Visual |
| **Solución** | **Ya está corregido**: `windows::powershell` antepone `[Console]::OutputEncoding = UTF8Encoding` a cada script |
| **Archivos** | `src/services/windows.rs` |
| **Riesgo** | Si reaparece, es que algún script nuevo invoca PowerShell sin pasar por esa función |

### C-03 · El tab Conexiones está vacío

| | |
|---|---|
| **Causa** | `netstat` falló o no está en el `PATH` |
| **Diagnóstico** | `netstat -ano -n` a mano |
| **Solución** | Verificar que `C:\Windows\System32` está en el `PATH` |
| **Archivos** | `src/services/network.rs`, `src/services/windows.rs` |
| **Riesgo** | Ninguno |

### C-04 · El tab Red no muestra ningún equipo

| | |
|---|---|
| **Causa** | No hay adaptador con puerta de enlace por defecto, `Get-NetNeighbor` no está disponible, o la tabla de vecinos está vacía |
| **Diagnóstico** | Ver el campo `limitations` en `rootcause network --json`, que explica el motivo |
| **Solución** | Probar el escaneo profundo, que despierta a los vecinos con pings |
| **Archivos** | `src/services/netscan.rs`, `src/services/windows.rs` |
| **Riesgo** | El escaneo profundo genera tráfico en el segmento local |

```powershell
rootcause network --deep
```

### C-05 · Los procesos no muestran línea de comandos

| | |
|---|---|
| **Causa** | **Comportamiento esperado.** Solo se piden para los procesos que lo justifican, y como máximo 12 |
| **Diagnóstico** | Los criterios: severidad crítica, escritura > 20 MB, CPU ≥ 70 % del umbral sostenido, ruta en `\temp\` o `\downloads\`, o nombre de motor de script |
| **Solución** | Ninguna. Si se necesita para un proceso concreto, bajar los umbrales o consultarlo a mano |
| **Archivos** | `src/services/inspector.rs` — bloque de `cmdline_pids` |
| **Riesgo** | Ninguno |

### C-06 · El tab Temporales muestra menos de lo esperado

| | |
|---|---|
| **Causa** | El escaneo está acotado a propósito: 4 raíces conocidas, máximo 20 000 archivos por entrada, y solo se conservan las 12 entradas mayores |
| **Diagnóstico** | El campo `limitations` de `TempOverview` recoge lo que no se pudo escanear |
| **Solución** | Es una decisión de diseño: el monitor no debe convertirse en la carga que diagnostica |
| **Archivos** | `src/services/temp_scan.rs` |
| **Riesgo** | Ninguno |

### C-07 · La sección Docker dice "no disponible"

| | |
|---|---|
| **Causa** | Docker no está instalado, el demonio no corre, o `docker` no está en el `PATH` |
| **Diagnóstico** | `docker system df` |
| **Solución** | Iniciar Docker Desktop, o ignorar la sección |
| **Archivos** | `src/services/docker.rs` |
| **Riesgo** | Ninguno |

---

## D. Detección y baselines

### D-01 · La primera ejecución no reporta ningún cambio

| | |
|---|---|
| **Causa** | **Comportamiento correcto y deliberado.** La primera foto siembra las baselines en silencio |
| **Diagnóstico** | `rootcause autostart --json` mostrará `change_status: "unchanged"` en todas las entradas |
| **Solución** | Ninguna. A partir del segundo escaneo se detectarán cambios |
| **Archivos** | `src/services/baseline.rs`, `src/services/inspector.rs` |
| **Riesgo** | Ninguno |

**Por qué está bien así**: un producto que alerta de todo el primer día es un producto que
se ignora al segundo.

### D-02 · Un cambio sigue reportándose después de revisarlo

| | |
|---|---|
| **Causa** | **Comportamiento correcto.** Los cambios son *pegajosos* hasta que se aceptan explícitamente |
| **Diagnóstico** | — |
| **Solución** | Aceptar la baseline de la superficie correspondiente |
| **Archivos** | `src/services/inspector.rs` — las tres funciones `accept_*_baseline` |
| **Riesgo** | ⚠️ **Aceptar una baseline con un cambio malicioso lo normaliza para siempre** |

```powershell
rootcause autostart --accept
```

```powershell
rootcause services --accept
```

```powershell
rootcause network --accept
```

O el botón correspondiente en los tabs Autostart y Red.

### D-03 · Dejaron de reportarse cambios de golpe

| | |
|---|---|
| **Causa probable 1** | El interruptor correspondiente está en `false` |
| **Causa probable 2** | 🔴 **Falló la lectura de la baseline en SQLite.** `diff_surface` devuelve `false` ante un error de base de datos, y en ese caso **no se reporta ningún cambio** |
| **Diagnóstico** | `rootcause config show` para los interruptores. Para la base, comprobar que el archivo existe, es legible y pasa `PRAGMA integrity_check` |
| **Solución** | Activar el interruptor; o reparar/restaurar la base |
| **Archivos** | `src/services/baseline.rs`, `src/services/persistence.rs` |
| **Riesgo** | 🔴 **Este es el fallo silencioso más peligroso del sistema**: la detección queda ciega sin que nada lo indique |

Interruptores a comprobar: `anomaly.enabled`, `anomaly.watch_persistence`,
`anomaly.watch_service_changes`, `anomaly.watch_network_devices`.

### D-04 · Demasiadas alertas (ruido)

| | |
|---|---|
| **Causa** | Umbrales demasiado bajos para este equipo, o software legítimo que se comporta como el patrón vigilado |
| **Diagnóstico** | Revisar qué señal se repite en `rootcause incidents` |
| **Solución** | Subir el umbral concreto, o añadir el proceso a `trusted_process_names` |
| **Archivos** | `rootcause-config.json` |
| **Riesgo** | ⚠️ Añadir a la lista de confianza **ciega la detección para ese proceso** |

> ⚠️ **Las listas se reemplazan, no se extienden.** Para añadir un proceso hay que repetir
> los cinco valores originales más el nuevo. Ver
> [10 · §8.5](10-configuration.md#85-listas).

### D-05 · Alertas de dispositivo desconocido en cada arranque

| | |
|---|---|
| **Causa** | La baseline se sembró con pocos equipos encendidos, y ahora aparecen los demás |
| **Diagnóstico** | `rootcause network` para ver cuáles se marcan como nuevos |
| **Solución** | Con toda la red encendida, `rootcause network --deep` y después `--accept` |
| **Archivos** | `src/services/netscan.rs` |
| **Riesgo** | Aceptar mientras hay un intruso lo normaliza |

### D-06 · Alerta crítica de puerta de enlace suplantada

| | |
|---|---|
| **Causa** | La MAC asociada a la IP de la puerta de enlace cambió |
| **Diagnóstico** | Comparar la MAC mostrada con la del router real (etiqueta física o panel de administración) |
| **Solución** | Si coincide, se cambió el router legítimamente: aceptar la baseline. **Si no coincide, desconectarse de esa red** e investigar posibles puntos de acceso piratas |
| **Archivos** | `src/services/netscan.rs` — `classify_device` |
| **Riesgo** | 🔴 Aceptar la baseline sin verificar normalizaría una suplantación real |

**Es la alerta de mayor severidad de seguridad del producto.** Merece verificación manual
antes de cualquier acción.

### D-07 · Un cambio de intervalo alteró las alertas

| | |
|---|---|
| **Causa** | Las métricas de I/O y de red son **deltas por intervalo**, y los umbrales también. Subir el intervalo hace el sistema **más** sensible, no menos |
| **Diagnóstico** | Comparar `refresh_interval_secs` con los umbrales de escritura |
| **Solución** | Ajustar `io_write_*` y `aggressive_write_mb` proporcionalmente |
| **Archivos** | `rootcause-config.json` |
| **Riesgo** | Ninguno |

Ver [10 · §5.1](10-configuration.md#51-el-efecto-no-evidente-de-refresh_interval_secs).

---

## E. Acciones

### E-01 · `kill` falla

| | |
|---|---|
| **Causa 1** | Faltan privilegios de administrador |
| **Causa 2** | El proceso está en `protected_names` (12 procesos críticos), es el PID 0 o 4, o es el propio RootCause |
| **Causa 3** | `remediation.manual_actions_enabled` está en `false` |
| **Diagnóstico** | El mensaje de error distingue los casos |
| **Solución** | Ejecutar como administrador; o comprobar la configuración |
| **Archivos** | `src/services/inspector.rs` — `can_terminate_process` |
| **Riesgo** | ⚠️ `taskkill /T` mata **el árbol completo** de procesos hijos |

### E-02 · `block-ip` falla

| | |
|---|---|
| **Causa 1** | Faltan privilegios |
| **Causa 2** | La IP no pasó `is_valid_firewall_ip` (vacía, >45 caracteres, o con caracteres fuera de hex/`.`/`:`) |
| **Diagnóstico** | El mensaje indica cuál de las dos |
| **Solución** | Ejecutar como administrador; verificar el formato de la IP |
| **Archivos** | `src/services/windows.rs` |
| **Riesgo** | ⚠️ **La regla es permanente y no se borra al desinstalar.** Ver E-03 |

### E-03 · Cómo eliminar una regla de firewall creada por RootCause

Las reglas creadas se llaman `RootCause block <IP>`. Para listarlas:

```powershell
Get-NetFirewallRule -DisplayName "RootCause block *" | Select-Object DisplayName, Enabled
```

Para eliminar una:

```powershell
Remove-NetFirewallRule -DisplayName "RootCause block 203.0.113.10"
```

Para eliminar todas:

```powershell
Get-NetFirewallRule -DisplayName "RootCause block *" | Remove-NetFirewallRule
```

**Riesgo**: si alguna regla se creó por un motivo válido y aún vigente, eliminarla
restablece esa conexión.

### E-04 · `stop-service` rechaza el servicio

| | |
|---|---|
| **Causa** | Solo se permiten cuatro: `bits`, `dosvc`, `sysmain`, `wuauserv` |
| **Diagnóstico** | El mensaje lo indica |
| **Solución** | Es una restricción deliberada. Para otros servicios, usar `Stop-Service` directamente **entendiendo el impacto** |
| **Archivos** | `src/services/inspector.rs` — `stoppable_services` |
| **Riesgo** | ⚠️ Detener servicios fuera de la lista puede romper funciones del sistema |

### E-05 · La limpieza de `%TEMP%` liberó menos de lo esperado

| | |
|---|---|
| **Causa** | **Comportamiento correcto.** Tres guardas: solo `%TEMP%` del usuario, solo entradas de más de 24 h, y se salta lo que esté en uso |
| **Diagnóstico** | El resultado desglosa `skipped_in_use`, `skipped_recent` y `error_count` |
| **Solución** | Ninguna. Es el diseño |
| **Archivos** | `src/services/temp_scan.rs` — `clean_user_temp` |
| **Riesgo** | Ninguno. Es la operación conservadora por diseño |

Para ver qué haría sin borrar nada:

```powershell
rootcause clean-temp
```

Sin `--yes` es siempre una simulación.

### E-06 · La purga de Docker no libera los volúmenes

| | |
|---|---|
| **Causa** | **Deliberado.** Solo se purgan imágenes *dangling* y caché de build. Los volúmenes contienen datos y **nunca se borran automáticamente** |
| **Diagnóstico** | — |
| **Solución** | Si se necesita, usar `docker volume prune` a mano, **sabiendo que se pierden datos** |
| **Archivos** | `src/services/docker.rs` |
| **Riesgo** | 🔴 Alto si se hace a mano sin revisar qué contienen |

---

## F. Modo de precisión ETW/WPR

### F-01 · `wpr.exe no está disponible`

| | |
|---|---|
| **Causa** | Falta Windows Performance Toolkit |
| **Diagnóstico** | `where wpr` |
| **Solución** | Instalar el Windows Performance Toolkit del Windows ADK |
| **Archivos** | `src/services/windows.rs` |
| **Riesgo** | Ninguno. El resto de la aplicación funciona sin él |

### F-02 · `Ya existe una captura WPR activa`

| | |
|---|---|
| **Causa** | Una sesión previa quedó abierta, quizá de otra herramienta |
| **Diagnóstico** | `wpr -status` |
| **Solución** | `rootcause wpr cancel`, o `wpr -cancel` a mano |
| **Archivos** | `src/services/windows.rs` |
| **Riesgo** | Cancelar descarta la captura en curso sin guardarla |

### F-03 · La aplicación cree que hay grabación activa cuando no la hay

| | |
|---|---|
| **Causa** | `wpr_is_recording` interpreta el **texto** de `wpr -status`, y solo contempla variantes en inglés y español |
| **Diagnóstico** | `wpr -status` y comparar la salida con los patrones esperados |
| **Solución** | `wpr -cancel` a mano. Cambiar el idioma del sistema no es una solución razonable |
| **Archivos** | `src/services/windows.rs` — `wpr_is_recording` |
| **Riesgo** | Ninguno |

`REQUIERE VALIDACIÓN` en sistemas con otros idiomas.

### F-04 · El análisis del ETL sale incompleto

| | |
|---|---|
| **Causa** | El XML se parsea **línea a línea sin un parser XML**. Un formato inesperado produce un resumen parcial sin error |
| **Diagnóstico** | Revisar el campo `limitations` de `TraceAnalysisSummary`. Comparar el `total_events` con el `summary.txt` que genera `tracerpt` |
| **Solución** | Abrir el `.etl` en Windows Performance Analyzer, que es el análisis completo |
| **Archivos** | `src/services/etl.rs` |
| **Riesgo** | Ninguno |

El propio producto declara que el resumen **no sustituye a WPA**.

### F-05 · Las trazas ocupan mucho espacio

| | |
|---|---|
| **Causa** | Las capturas WPR crecen rápido; no se rotan ni se limpian |
| **Diagnóstico** | Revisar `Documentos\RootCause\traces\` |
| **Solución** | Borrar los `.etl` antiguos a mano |
| **Archivos** | — |
| **Riesgo** | Se pierde esa evidencia |

---

## G. Integración de IA

### G-01 · `La integración IA está desactivada en la configuración`

| | |
|---|---|
| **Causa** | `ai.enabled` es `false` — **el valor por defecto** |
| **Solución** | Poner `ai.enabled = true`, definir `ai.endpoint` y exportar la variable de entorno |
| **Riesgo** | ⚠️ **Activarla hace que la evidencia de los incidentes salga del equipo.** Ver [08 · §7.1](08-data-flow.md#71-exactamente-qué-se-envía-al-proveedor-de-ia) |

### G-02 · `No existe la variable de entorno X con la API key`

| | |
|---|---|
| **Causa** | La variable nombrada en `ai.api_key_env_var` no está definida en el proceso |
| **Diagnóstico** | `echo $env:ROOTCAUSE_AI_API_KEY` **en la misma sesión** desde la que se lanza RootCause |
| **Solución** | Definirla antes de lanzar la aplicación |
| **Riesgo** | ⚠️ **Nunca poner la clave en el archivo de configuración.** No hay campo para ella |

Un `$env:` definido en una consola **no** llega a un proceso lanzado desde el menú Inicio.
Para uso habitual, definirla como variable de entorno del usuario en Windows.

### G-03 · `La respuesta del proveedor IA no es JSON válido`

| | |
|---|---|
| **Causa** | El endpoint no es compatible con la API de chat de OpenAI, o devolvió un error HTTP |
| **Diagnóstico** | Probar el endpoint con `Invoke-RestMethod` a mano |
| **Solución** | Verificar la URL completa (debe incluir la ruta, p. ej. `/v1/chat/completions`) |
| **Archivos** | `src/services/ai.rs` |
| **Riesgo** | Ninguno. La IA no puede afectar al resto del sistema |

### G-04 · `El contenido generado por IA no respeta el JSON esperado`

| | |
|---|---|
| **Causa** | El modelo no devolvió las cinco claves obligatorias: `summary`, `probable_causes`, `suggested_actions`, `confidence`, `warnings` |
| **Diagnóstico** | Probar con otro modelo |
| **Solución** | Usar un modelo con soporte real de `response_format: json_object` |
| **Archivos** | `src/services/ai.rs` — `AiOutputShape` |
| **Riesgo** | Ninguno |

---

## H. Documentación y PDF

### H-01 · `Faltan dependencias: markdown, xhtml2pdf`

```bash
pip install markdown xhtml2pdf
```

Comprobar después:

```bash
python scripts/build-docs-pdf.py --check
```

### H-02 · Los diagramas no aparecen dibujados en el PDF

| | |
|---|---|
| **Causa** | **Comportamiento esperado y documentado.** `xhtml2pdf` no ejecuta JavaScript, así que no puede renderizar Mermaid |
| **Solución** | Los diagramas se incluyen como código fuente con un aviso. Para verlos dibujados: leer el `.md` en GitHub, o pegar el código en cualquier visor Mermaid |
| **Archivos** | `scripts/build-docs-pdf.py` |
| **Riesgo** | Ninguno |

El script informa al final cuántos diagramas incluyó como código, para que la degradación
no pase inadvertida.

### H-03 · Una tabla se ve apretada en el PDF

| | |
|---|---|
| **Causa** | Tabla con muchas columnas sobre una página A4 |
| **Solución** | Reducir `font-size` en la regla `table` de `STYLESHEET`, o dividir la tabla en el Markdown |
| **Archivos** | `scripts/build-docs-pdf.py` — constante `STYLESHEET` |
| **Riesgo** | Ninguno |

---

## I. Diagnóstico general

### I-01 · Secuencia de diagnóstico

```mermaid
flowchart TD
    A["Algo no funciona"] --> B{"¿rootcause status responde?"}
    B -->|No| C["Problema de arranque<br/>→ sección B"]
    B -->|Sí| D{"¿Los datos están completos?"}
    D -->|No| E["Problema de recolección<br/>→ sección C"]
    D -->|Sí| F{"¿La detección funciona?"}
    F -->|No| G["Problema de baselines<br/>→ sección D"]
    F -->|Sí| H{"¿Fallan las acciones?"}
    H -->|Sí| I["Permisos o restricciones<br/>→ sección E"]
    H -->|No| J["Revisar la configuración<br/>→ doc 10"]
```

### I-02 · Comandos de diagnóstico

```powershell
rootcause --version
```

```powershell
rootcause status
```

```powershell
rootcause config show
```

```powershell
rootcause status --json
```

```powershell
.\scripts\verify-environment.ps1
```

### I-03 · Recopilar información para reportar un problema

```powershell
rootcause report --output "$env:USERPROFILE\Desktop\rootcause-diagnostico.md"
```

```powershell
rootcause snapshot --output "$env:USERPROFILE\Desktop\rootcause-snapshot.json"
```

> ⚠️ **Revisar el contenido antes de compartirlo.** Ambos archivos pueden contener rutas
> con el nombre de usuario, nombres de software instalado, direcciones IP y **líneas de
> comandos completas** —que en el peor caso pueden incluir credenciales pasadas como
> argumento—. Ver [11 · §11.2](11-security.md#112-el-riesgo-de-las-líneas-de-comandos).

### I-04 · Reportar una vulnerabilidad

Según `SECURITY.md`: **no abrir un issue público**. Escribir al correo indicado en esa
política con el asunto `SECURITY: RootCause`, incluyendo pasos de reproducción, versión
afectada y el hash SHA-256 del artefacto si aplica.

---

[← 13 · Despliegue y operación](13-deployment-and-operations.md) · [Índice](README.md) · [Siguiente: 15 · Riesgos y deuda técnica →](15-risks-and-technical-debt.md)
