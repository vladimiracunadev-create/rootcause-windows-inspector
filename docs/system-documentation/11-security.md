# 11 · Seguridad

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

> **Alcance de este análisis.** Es una revisión **estática** del código, la configuración y
> el empaquetado. **No se ejecutaron pruebas dinámicas, ni fuzzing, ni ataques contra el
> binario o contra sistemas externos.** No se ejecutó `cargo audit` ni se consultaron bases
> de CVE **durante el análisis** — sí se añadió después a la CI, de modo que el informe se
> genera en cada push. Los hallazgos se describen sin publicar cadenas explotables.

## 1. Resumen ejecutivo de seguridad

| Dimensión | Valoración | Comentario |
|---|---|---|
| Superficie de red entrante | ✅ **Nula** | No abre puertos, no escucha, no hay servidor |
| Telemetría | ✅ **Nula** | Verificable en `Cargo.toml`: no hay cliente HTTP |
| Inyección SQL | ✅ **No aplicable** | Todas las consultas usan parámetros vinculados |
| Manejo de secretos | ✅ Correcto en diseño | La clave nunca se escribe en disco por la aplicación |
| Validación de acciones privilegiadas | ✅ Doble capa | Lista permitida + saneado de caracteres |
| Seguridad de memoria | ✅ Alta | Rust seguro; un único bloque `unsafe`, acotado |
| **Inyección de comandos** | ✅ **Corregido** | El escapado de `show_toast_notification` se corrigió y centralizó. Ver §8.2 |
| Firma digital | ⚠️ Ausente | Documentado y asumido por el proyecto |
| Integridad de la configuración | ⚠️ Parcial | Se detecta el cambio, no se impide; huella no criptográfica |
| Auditoría | ⚠️ Escribe pero no se lee | La tabla `audit_log` no la consulta ningún código |
| Cifrado en reposo | ❌ Ausente | La base de datos y los reportes están en claro |

## 2. Modelo de amenazas

### 2.1 De quién protege el sistema

RootCause es un **sensor**, no un control de seguridad. No protege al equipo: le da al
usuario información para decidir. Su valor defensivo está en **hacer visible** lo que de
otro modo pasaría desapercibido:

| Comportamiento adversario | Señal que lo hace visible |
|---|---|
| Persistencia en el arranque | `persistence-change` |
| Secuestro del binario de un servicio | `service-change` (vigila `StartMode` + ruta) |
| Desactivación de controles de seguridad | `security-service-disabled`, `security-control-alteration` |
| Cifrado masivo tipo ransomware | `aggressive-disk-write` |
| Minería no autorizada | `sustained-high-cpu` |
| Comunicación con infraestructura de mando y control | `multi-destination-outbound` |
| Movimiento lateral | `local-network-scan` |
| Uso de binarios legítimos como vector (LOLBins) | `suspicious-parent-child` |
| Ejecución desde rutas de escritura de usuario | `suspicious-execution-path` |
| Intruso o punto de acceso pirata en la red | `unknown-device` |

### 2.2 De quién NO protege

| Amenaza | Por qué queda fuera |
|---|---|
| Malware con firma conocida | No hay motor de firmas. Eso lo hace el antivirus |
| Rootkits de kernel | No hay driver; todo corre en espacio de usuario |
| Manipulación de las APIs que consulta | Si el sistema operativo miente, RootCause repite la mentira |
| Ataque mientras la aplicación está cerrada | No hay servicio 24/7 |
| Exfiltración por canales que no ve | Solo ve `netstat`; no hay inspección de contenido |
| Un atacante que ya sea administrador | Puede modificar la configuración, borrar la base, terminar el proceso |

### 2.3 Adversarios considerados

| Adversario | Capacidad | Qué puede hacerle a RootCause |
|---|---|---|
| Proceso malicioso con la identidad del usuario | Lee y escribe en `%LOCALAPPDATA%` | Alterar la configuración, borrar la base de datos, cegar la detección. **Deja rastro** vía integridad de configuración |
| Proceso malicioso con nombre elegido | Controla su propio nombre de archivo | Ver §8.2 — inyección en el toast |
| Administrador local hostil | Todo | Nada lo impide; está fuera del modelo |
| Atacante en la red local | Tráfico en el segmento | Puede ser **detectado** (`unknown-device`), no puede atacar al binario: no hay servicio de red |
| Proveedor de IA malicioso | Recibe la evidencia del incidente | Obtiene datos del equipo. Solo si el usuario lo activó |
| Cadena de suministro | Dependencias | 317 paquetes fijados en `Cargo.lock`. Ver §9 |

## 3. Autenticación y autorización

**El sistema no implementa ninguna de las dos.** No hay usuarios, contraseñas, sesiones,
tokens, roles ni permisos propios.

| Mecanismo | Estado |
|---|---|
| Autenticación de usuarios | ❌ No existe |
| Gestión de sesiones | ❌ No existe |
| Roles y permisos | ❌ No existen |
| Control de acceso a la base de datos | ❌ Ninguno más allá de NTFS |
| Elevación de privilegios | ❌ La aplicación no solicita elevación; hereda la del proceso |

**El modelo de autorización es el de Windows**: la aplicación corre con el token del
usuario que la lanzó. Las operaciones privilegiadas fallan con el error del sistema si no
hay elevación. **La aplicación no comprueba la elevación por adelantado** — lo intenta y
reporta el fallo.

### 3.1 Restricciones que la aplicación añade por encima de Windows

Aunque el usuario sea administrador, la aplicación se niega a:

| Restricción | Implementación |
|---|---|
| Terminar su propio proceso | `pid == self.own_pid` |
| Terminar los PID 0 y 4 | Comprobación explícita |
| Terminar 12 procesos críticos de Windows | `protected_names`: `system`, `registry`, `smss.exe`, `csrss.exe`, `wininit.exe`, `services.exe`, `lsass.exe`, `winlogon.exe`, `svchost.exe`, `fontdrvhost.exe`, `dwm.exe`, `memory compression` |
| Terminar `svchost` desde `system32` | Comprobación adicional de ruta + nombre |
| Detener servicios fuera de la lista | `stoppable_services`: `bits`, `dosvc`, `sysmain`, `wuauserv` |
| Cualquier acción si están desactivadas | `remediation.manual_actions_enabled` |
| Borrar fuera de `%TEMP%` | `temp_scan::clean_user_temp` opera solo ahí |
| Borrar volúmenes de Docker | Solo purga imágenes *dangling* y caché de build |

Es una lista corta y deliberada: el producto asume que el usuario sabe lo que hace, pero
pone barandillas donde un error sería irreversible.

## 4. Superficie de ataque

### 4.1 Entrante

| Vector | Estado |
|---|---|
| Puertos de escucha | ❌ Ninguno |
| Named pipes | ❌ Ninguno (el diseño del futuro servicio los contempla; hoy no existen) |
| Sockets | ❌ Ninguno |
| RPC / COM expuesto | ❌ Ninguno |
| Argumentos de línea de comandos | ⚠️ Sí. Se validan los que acaban en scripts |
| Archivo de configuración | ⚠️ Sí. Ver §4.3 |
| Base de datos SQLite | ⚠️ Sí, si un atacante puede escribirla |
| **Datos observados del sistema** | ⚠️ Sí. Ver §8.2 — es el vector más interesante |

### 4.2 Saliente

| Vector | Frecuencia | Condición |
|---|---|---|
| HTTPS al proveedor de IA | Bajo demanda | Solo si `ai.enabled` |
| Pings al segmento local | Bajo demanda | Solo con `--deep` |
| Procesos hijos | Continuo | PowerShell, netstat y otros |

### 4.3 El archivo de configuración como vector

`rootcause-config.json` vive en `%LOCALAPPDATA%` sin protección más allá de los permisos
NTFS de esa carpeta. Cualquier proceso con la identidad del usuario puede escribirlo, y
podría:

- Añadir su ejecutable a `trusted_process_names` → ceguera dirigida.
- Poner `anomaly.enabled = false` → apagar toda la detección.
- Subir los umbrales hasta que nada los cruce.
- Poner `manual_actions_enabled = false` → impedir que el usuario intervenga.

**Mitigación presente**: `resilience.watch_config_integrity` compara la huella del archivo
en cada heartbeat. Si cambió, el agente pasa a `Degraded`, lo muestra en la interfaz y
registra una auditoría `config-integrity-change`.

**Límites de esa mitigación** (dos, ambos relevantes):

1. **Detecta, no impide.** El cambio surte efecto igualmente.
2. **La huella es FNV-1a de 64 bits, no criptográfica.** FNV no ofrece resistencia a
   colisiones deliberadas: un atacante que conozca la implementación podría construir un
   archivo malicioso con la misma huella. Requiere ya tener acceso al equipo, pero es un
   ataque real, no teórico.

**Recomendación**: sustituir FNV por SHA-256 para esta comprobación concreta. Registrado en
[15 · Riesgos](15-risks-and-technical-debt.md).

## 5. Validación y saneamiento de entrada

### 5.1 Lo que sí se valida

| Entrada | Validación | Ubicación | Suficiencia |
|---|---|---|---|
| IP para bloquear | No vacía, ≤45 caracteres, **solo** dígitos hexadecimales, `.` y `:` | `windows::is_valid_firewall_ip` | ✅ Ningún metacarácter de shell la pasa |
| Nombre de servicio | Solo alfanuméricos ASCII, `-`, `_` | `windows::stop_service` | ✅ |
| Nombre de servicio (2.ª capa) | Debe estar en `stoppable_services` | `InspectorService::stop_service` | ✅ Defensa en profundidad |
| PID | Tipado `u32`, formateado como número | `windows::terminate_process` | ✅ Estructuralmente seguro |
| Endpoint y clave de IA | Comillas simples duplicadas (`'` → `''`) | `ai.rs` | ✅ Escapado **correcto** para PowerShell |
| Ruta del archivo de petición IA | Ídem | `ai.rs` | ✅ |
| Parámetro `deep` del escaneo | Sustituido por una de dos constantes literales | `windows::network_scan_raw` | ✅ |

`is_valid_firewall_ip` no comprueba que la IP sea sintácticamente válida —`":::::"` la
pasaría— pero eso es aceptable: su función es ser una **lista blanca de caracteres** contra
la inyección, no un parser de direcciones. Una IP mal formada la rechaza
`New-NetFirewallRule`.

### 5.2 Lo que no se valida

| Entrada | Riesgo |
|---|---|
| Valores numéricos de la configuración | Bajo — produce clasificación absurda, no fallo |
| `ai.endpoint` | Medio — no se comprueba que sea HTTPS ni que sea una URL |
| Flags desconocidos de la CLI | Bajo — se ignoran en silencio |
| Textos que llegan del sistema hacia el toast | ⚠️ **Ver §8.2** |

## 6. Cifrado

| Dato | En reposo | En tránsito |
|---|---|---|
| Base de datos SQLite | ❌ En claro | — |
| Configuración | ❌ En claro | — |
| Estado del agente | ❌ En claro | — |
| Reportes forenses | ❌ En claro | — |
| Snapshots exportados | ❌ En claro | — |
| Trazas ETL | ❌ En claro | — |
| Petición a la IA | ➖ Archivo temporal en claro, borrado tras la llamada | ✅ HTTPS |

**No hay cifrado en reposo en ninguna parte.** Es una decisión implícita coherente con el
diseño: los datos ya están en el equipo del usuario, protegidos por los permisos de su
sesión, y cifrarlos exigiría gestionar una clave —que tendría que vivir en el mismo equipo,
sin aportar seguridad real frente al adversario que importa—.

**Lo que sí conviene saber**: los archivos contienen información del equipo. Copiarlos a
una unidad compartida, adjuntarlos a un ticket o subirlos a un repositorio los expone.
Ver §11.

## 7. Manejo de secretos

### 7.1 Diseño correcto

**El único secreto del sistema es la clave del proveedor de IA**, y el diseño es el
adecuado:

| Aspecto | Implementación |
|---|---|
| Dónde vive | Variable de entorno |
| Qué guarda la configuración | El **nombre** de la variable, nunca el valor |
| Si aparece en `config show` | ❌ No. Solo aparece el nombre de la variable |
| Si se escribe en disco | ❌ La aplicación nunca la escribe |
| Si aparece en logs | ❌ No hay sistema de logs |
| Si aparece en el archivo temporal de la petición | ❌ No. Va en el script, no en el cuerpo |

**Verificación de secretos en el repositorio**: se buscaron patrones de clave, token,
contraseña y credencial en todo el código fuente, scripts, workflows y manifests.
**No se encontró ningún secreto ni credencial embebida.** Las únicas coincidencias son
nombres de variables y de campos de configuración.

### 7.2 El punto débil: la clave en la línea de comandos de un proceso hijo

```rust
let script = format!(
    "$headers = @{{ Authorization = 'Bearer {safe_key}'; … }}; …"
);
let result = windows::powershell(&script);
```

El script completo —incluida la clave— se pasa como argumento `-Command` a
`powershell.exe`. **Mientras ese proceso vive, la clave es visible en su línea de
comandos**, que cualquier proceso del mismo usuario puede leer con
`Get-CimInstance Win32_Process` o con el propio Administrador de tareas.

| Aspecto | Valoración |
|---|---|
| Ventana de exposición | La duración de la petición (hasta `timeout_secs`, 25 s por defecto) |
| Quién puede verla | Cualquier proceso con la identidad del usuario, o superior |
| Escapado | ✅ Correcto (`'` → `''`) — no hay inyección por esta vía |
| Frecuencia | Solo cuando el usuario pide `ai explain-latest` |
| Mitigación posible | Pasar la clave por variable de entorno al proceso hijo, o incluir un cliente HTTP en Rust |

**Es una consecuencia directa de no tener cliente HTTP.** El compromiso —13 dependencias
en lugar de una pila TLS completa— es defendible, pero el coste debe constar. Registrado en
[15 · Riesgos](15-risks-and-technical-debt.md).

Nótese la ironía útil: **el propio RootCause detectaría** un proceso leyendo líneas de
comandos ajenas si además cumpliera otros criterios de sospecha.

## 8. Riesgos de inyección

### 8.1 Inyección SQL — ✅ No aplicable

Se revisaron **todas** las sentencias SQL de `src/services/persistence.rs`. Todas usan
parámetros vinculados (`?1`, `?2`, …) mediante `params![]` o `query_map`.

**No existe una sola consulta construida por concatenación de cadenas.** La inyección SQL
está descartada estructuralmente.

### 8.2 Inyección de comandos — ⚠️ Un punto real

La aplicación construye scripts de PowerShell por interpolación de cadenas en varios
lugares. En casi todos el escapado es correcto. **En uno no lo es.**

#### El hallazgo

`windows::show_toast_notification` escapa las comillas simples así:

```rust
let safe_title = title.replace('\'', "\\'");
let safe_body  = body.replace('\'', "\\'").chars().take(200).collect::<String>();
```

...y después inserta ambos valores dentro de cadenas **entre comillas simples** del script:

```powershell
$xml.GetElementsByTagName('text')[0].InnerText = '<safe_title>'
```

**El escapado es incorrecto para PowerShell.** Dentro de una cadena entre comillas simples,
PowerShell **no interpreta la barra invertida como carácter de escape**: la forma de
representar una comilla simple es duplicarla (`''`). Con `\'`, la cadena termina en esa
comilla y lo que sigue queda fuera de ella, como código.

**La comparación interna lo confirma como error, no como decisión**: el mismo repositorio
escapa correctamente en `src/services/ai.rs`, con `replace('\'', "''")` en las tres
interpolaciones. Es una inconsistencia dentro del mismo código base.

#### Por qué es explotable

El `body` que llega a esta función es `snapshot.overview.primary_reason`, que en el caso
crítico se construye así (`rules::build_alerts`):

```rust
format!("Proceso crítico detectado: {} (PID {})", process.name, process.pid)
```

`process.name` es el **nombre de archivo del ejecutable**, que el adversario controla por
completo. Windows admite comillas simples, `$`, paréntesis, `;` y espacios en los nombres
de archivo.

#### Cadena de explotación

| Paso | Precondición |
|---|---|
| 1 | El adversario ya ejecuta código con la identidad del usuario |
| 2 | Nombra su binario de forma que rompa la cadena del script |
| 3 | Se comporta de modo que la clasificación lo marque `Critical` (fácil: escribir mucho, o correr desde `%TEMP%`) |
| 4 | Ese proceso pasa a ser `primary_reason` |
| 5 | `notify_on_critical` está activo (por defecto) y pasó el enfriamiento de 90 s |
| 6 | El script se ejecuta con la interpolación rota |

#### Evaluación de impacto

| Factor | Valoración |
|---|---|
| Precondición | **Alta** — requiere ejecución de código previa. No es un vector de entrada inicial |
| Elevación de privilegios | ⚠️ **Sí, potencialmente.** Si RootCause corre **elevado** y el proceso malicioso corre como usuario estándar, el script se ejecuta con el token elevado de RootCause. Ese es el escenario grave |
| Sigilo | El script se lanza con `-WindowStyle Hidden` y su salida se descarta (`spawn` sin `output`), así que la ejecución no sería visible |
| Fiabilidad | Media — el `body` se trunca a 200 caracteres y el script está envuelto en `try { } catch { }`, lo que limita la carga útil |
| Frecuencia de disparo | Acotada por el enfriamiento de 90 s |

`REQUIERE VALIDACIÓN` — la explotabilidad concreta no se comprobó de forma dinámica en este
análisis. La corrección, en cambio, es trivial y no tiene contraindicaciones.

#### Corrección recomendada

Alinear el escapado con el que ya usa `ai.rs`:

```rust
let safe_title = title.replace('\'', "''");
let safe_body  = body.replace('\'', "''").chars().take(200).collect::<String>();
```

**Mejora adicional recomendada**: no interpolar en absoluto. Pasar el texto por variable de
entorno al proceso hijo y leerlo en el script con `$env:ROOTCAUSE_TOAST_TITLE`, eliminando
la clase entera de problema.

> ✅ **Corregido tras la entrega documental.** Se extrajo
> `windows::escape_ps_single_quoted`, que aplica la regla correcta de PowerShell
> (`'` → `''`), y `show_toast_notification` la usa. El cuerpo se recorta **antes** de
> escapar para no partir un par `''` por la mitad. `ai.rs` reutiliza la misma función,
> de modo que la regla queda en un único sitio del código. Tres tests la fijan, uno con
> una carga de inyección realista. Ver [15 · R-01](15-risks-and-technical-debt.md).

### 8.3 Los demás puntos de interpolación — ✅ Correctos

| Ubicación | Interpolación | Defensa | Veredicto |
|---|---|---|---|
| `block_remote_ip` | IP | Lista blanca de caracteres | ✅ |
| `stop_service` | Nombre | Lista blanca + lista permitida | ✅ |
| `terminate_process` | PID | Tipo `u32` | ✅ |
| `network_scan_raw` | `__DEEP__` | Una de dos constantes | ✅ |
| `ai.rs` (endpoint, clave, ruta) | Varias | `'` → `''` correcto | ✅ |
| `export_etl_with_tracerpt` | Rutas | Pasadas como **argumentos**, no interpoladas en un script | ✅ |
| `start_wpr_general_profile` | Directorio y marcador | Ídem, argumentos | ✅ |

El contraste es instructivo: donde se usan argumentos de proceso en lugar de scripts
interpolados, el problema no existe.

### 8.4 Inyección de ruta — ✅ Baja

Las rutas se construyen con `Path::join`, no por concatenación de cadenas. `clean_user_temp`
usa `fs::read_dir` sobre `%TEMP%` y opera solo sobre entradas de primer nivel, sin seguir
rutas construidas desde entrada externa.

`INFERENCIA`: un enlace simbólico dentro de `%TEMP%` apuntando fuera podría, en teoría,
hacer que `remove_dir_all` borre fuera del ámbito. `REQUIERE VALIDACIÓN` — no se comprobó
si el código maneja enlaces, y `fs::remove_dir_all` de Rust no sigue enlaces simbólicos de
directorio en Windows en versiones recientes.

## 9. Dependencias y superficie de terceros

| Métrica | Valor |
|---|---|
| Dependencias directas de runtime | 13 (2 opcionales, solo con feature `gui`) |
| Dependencias de build | 1 (`winres`) |
| Paquetes totales fijados en `Cargo.lock` | **317** (375 al resolver todas las plataformas) |
| Lockfile versionado | ✅ Sí — la resolución es reproducible y auditable |

| Dependencia | Versión | Superficie que aporta |
|---|---|---|
| `sysinfo` | 0.38 | Lectura de APIs del sistema |
| `rusqlite` (bundled) | 0.31 | Compila SQLite desde fuente en el binario |
| `serde` / `serde_json` | 1 | Parseo de JSON de origen externo |
| `regex` | 1 | Regex literal constante, sin entrada externa |
| `walkdir` | 2.5 | Recorrido del sistema de archivos |
| `chrono` | 0.4 | Fechas |
| `anyhow` | 1 | Errores |
| `dirs` | 6 | Resolución de rutas |
| `eframe` / `egui` | 0.27 | **Solo GUI.** Arrastra `glow` y una pila gráfica |
| `tray-icon` | 0.14 | **Solo GUI** |
| `winres` | 0.1 | Solo compilación |

### 9.1 Observaciones

- **`rusqlite` con `bundled`** compila SQLite desde código C dentro del binario. Ventaja
  para la cadena de suministro: la versión queda fijada y auditable, sin depender de una
  DLL del sistema. Desventaja: hereda cualquier CVE de esa versión de SQLite hasta que se
  actualice la crate.
- **`eframe`/`egui` 0.27** es la dependencia de mayor superficie, y solo en la edición GUI.
  La edición CLI-only tiene una superficie sustancialmente menor — un argumento a favor de
  usarla en servidores.
- **No hay ninguna crate de red ni de TLS.** Es la razón de que la llamada de IA vaya por
  PowerShell, y también la razón de que la superficie de red sea nula.

### 9.2 Auditoría de vulnerabilidades

✅ **Resuelto y ejecutado.** `ci.yml` ejecuta `cargo audit` en cada push, como **gate**:
una vulnerabilidad nueva rompe la construcción.

### 9.3 Resultado de la primera auditoría real

Ejecutada en CI el 2026-08-27 sobre **375 dependencias** del árbol, contra 1 226 avisos de
la base de RustSec:

| Aviso | Crate | Severidad | Quién la arrastra | ¿Afecta al producto? |
|---|---|---|---|---|
| RUSTSEC-2026-0194 | `quick-xml 0.39.2` | 7.5 (alta) | `wayland-scanner 0.31.9` | ❌ **No.** Wayland solo se compila en Linux |
| RUSTSEC-2026-0195 | `quick-xml 0.39.2` | 7.5 (alta) | `wayland-scanner 0.31.9` | ❌ **No.** Ídem |
| RUSTSEC-2026-0257 | `webbrowser 0.8.15` | — | `egui-winit 0.27.2` | ❌ **No.** El fallo es la gestión de la variable `BROWSER` **en Unix** |

**Las tres vulnerabilidades están en rutas de código que nunca se compilan ni se ejecutan
en Windows**, la única plataforma soportada. `cargo audit` lee `Cargo.lock`, que incluye
las dependencias de todas las plataformas; de ahí que aparezcan crates de Linux, Wayland y
GTK que el binario de Windows no contiene.

Se documentan y se ignoran de forma deliberada en `.cargo/audit.toml`, con la
justificación de cada una. **Ignorar es por ID concreto**, así que un aviso nuevo sobre las
mismas crates sí rompería la construcción.

Además hay **12 avisos de tipo `unmaintained` / `unsound`**, que no rompen la construcción
y quedan visibles en el log. Casi todos son los bindings GTK3 que llegan por la rama Linux
de `eframe`. **La excepción que sí conviene vigilar** es RUSTSEC-2026-0190 —unsoundness en
`anyhow::Error::downcast_mut()`—, porque `anyhow` sí se compila en Windows. Es un aviso de
*unsoundness*, no una vulnerabilidad explotable, y está registrado para revisarlo en la
próxima actualización de dependencias.

> **Conclusión honesta**: el árbol no tiene ninguna vulnerabilidad conocida que afecte al
> producto tal como se distribuye. La mayoría del ruido desaparecería al actualizar
> `eframe`/`egui`, que es lo que arrastra toda la rama Linux.

## 10. Registro y auditoría

### 10.1 Lo que se registra

La tabla `audit_log` recoge acciones del usuario y del agente: `kill`, `block-ip`,
`stop-service`, las tres aceptaciones de baseline, las acciones de WPR y de IA, y los
eventos del ciclo de vida del agente (`agent-start`, `agent-stop`, `agent-recovery`,
`agent-watchdog-backoff`, `config-integrity-change`).

Cada registro guarda: instante, acción, objetivo, éxito y detalle.

### 10.2 Tres limitaciones de la auditoría

| # | Limitación | Impacto |
|---|---|---|
| 1 | **Ningún código lee `audit_log`.** `record_audit` escribe; nada consulta | La auditoría solo es accesible con un cliente SQLite externo. La aplicación no puede mostrar "qué se hizo en este equipo" |
| 2 | **No hay protección contra manipulación.** Es una tabla SQLite normal, en un archivo que el usuario puede escribir | Un atacante con acceso puede borrar sus propias huellas |
| 3 | **No hay sistema de logs.** No hay archivo de log, ni salida al Visor de eventos de Windows | Un fallo de PowerShell no deja rastro en ninguna parte |

La primera es la más llamativa: existe la capacidad de auditoría y está bien alimentada,
pero no hay forma de consultarla desde el producto. Registrado en
[15 · Riesgos](15-risks-and-technical-debt.md).

### 10.3 No existe

| Mecanismo | Estado |
|---|---|
| Archivo de log | ❌ |
| Registro en el Visor de eventos de Windows | ❌ |
| Envío a SIEM | ❌ |
| Rotación de logs | ❌ (no hay logs que rotar) |
| Firma o encadenamiento de la auditoría | ❌ |

## 11. Protección de datos personales

### 11.1 Qué datos personales procesa

| Dato | Dónde queda | Sensibilidad |
|---|---|---|
| Nombre del equipo y del usuario (en rutas) | SQLite, reportes, exportaciones | Media |
| Software instalado y en ejecución | SQLite, reportes | Media |
| **Líneas de comandos completas** | Evidencia de incidente | **Alta** |
| Direcciones IP remotas | Evidencia de incidente | Media |
| **Inventario de la red local** (MAC, IP, hostname, fabricante) | Tabla `baseline` | Media |
| Mensajes de eventos de Windows | Evidencia de incidente | Media |
| Historial de acciones del usuario | `audit_log` | Baja |

### 11.2 El riesgo de las líneas de comandos

Es el punto de mayor exposición y merece detalle. Un proceso lanzado con una contraseña
como argumento —una mala práctica frecuente en scripts y tareas programadas— deja esa
contraseña capturada en la evidencia del incidente, que se persiste en `payload_json` y
puede acabar en un reporte, en un JSON exportado o, si la IA está activa, **enviada al
proveedor externo**.

Esto es **inherente a la captura forense**, no un defecto del producto: no se pueden
capturar líneas de comandos y a la vez garantizar que no contengan secretos. Pero debe
constar, y el usuario debe saberlo antes de compartir un reporte.

**Recomendación operativa**: revisar los reportes antes de adjuntarlos a un ticket o
compartirlos con terceros.

### 11.3 Controles de privacidad presentes

| Control | Estado |
|---|---|
| Todo el procesamiento es local | ✅ |
| Cero telemetría | ✅ Verificable en `Cargo.toml` |
| La salida al exterior es opt-in y explícita | ✅ Solo la IA |
| Los secretos no se escriben en disco | ✅ |
| Los datos se pueden borrar (una carpeta) | ✅ |
| Anonimización o pseudonimización | ❌ Ninguna |
| Retención con caducidad temporal | ➖ Solo por número de filas, no por antigüedad |
| Consentimiento explícito documentado | ➖ `docs/POLITICA_DE_PRIVACIDAD_LOCAL.md` lo cubre a nivel de producto |

## 12. Vectores web (CORS, CSRF, cargas de archivos)

**No aplican.** El sistema no tiene componente web:

| Vector | Estado |
|---|---|
| CORS | ❌ No aplica — no hay servidor HTTP |
| CSRF | ❌ No aplica — no hay sesiones ni formularios |
| XSS | ❌ No aplica — la interfaz es nativa, no HTML |
| Carga de archivos | ❌ No aplica — el sistema no recibe archivos |
| Deserialización insegura | ➖ Se deserializa JSON con `serde`, que es seguro por diseño |

**Excepción parcial**: `landing/` es una página estática servida por GitHub Pages. Es HTML,
CSS y un favicon; no procesa entrada, no tiene backend y no interactúa con el binario. Su
superficie es la de cualquier página estática.

## 13. Seguridad de la memoria

| Aspecto | Estado |
|---|---|
| Lenguaje | Rust — sin desbordamientos de búfer ni uso después de liberar en código seguro |
| Bloques `unsafe` | **Uno solo**: `main::work_area_points`, para declarar y llamar `SystemParametersInfoW` y `GetDpiForSystem` |
| Desbordamiento aritmético | Mitigado con `saturating_add` / `saturating_sub` en todos los acumuladores |
| Índices | No hay indexación cruda de arrays con valores externos |
| Panics | `panic = "abort"` en release. Solo dos `.expect()` en el código, ambos sobre entrada constante |

**Sobre el bloque `unsafe`**: es mínimo, está acotado a dos llamadas de la API de Windows,
el `Rect` se inicializa antes de pasarse, y el resultado se comprueba (`if ok == 0 { return
None; }`). No recibe entrada externa. Es un uso ejemplar de `unsafe`.

## 14. Distribución y firma

| Aspecto | Estado |
|---|---|
| Firma digital de los binarios | ❌ **Ausente** |
| Advertencia de SmartScreen | ⚠️ Esperada en la primera ejecución |
| Hashes SHA-256 publicados | ✅ `SHA256SUMS.txt` en cada release |
| Verificación reproducible | ➖ `Cargo.lock` fijado; sin build reproducible verificado |
| Binarios en el repositorio fuente | ✅ **No se distribuyen** — decisión explícita, favorece la auditoría |

La ausencia de firma **está documentada y asumida** por el proyecto en `SECURITY.md`, en el
README y en el cuerpo del release. La ruta a resolverlo es el objetivo declarado de la
versión 1.0.

### 14.1 Riesgo de la cadena de distribución

Sin firma, un artefacto interceptado o sustituido no es distinguible del legítimo por
ningún mecanismo del sistema operativo. **El único control es el hash**, publicado en el
mismo GitHub Release — lo que significa que quien pudiera manipular el release podría
manipular también el hash.

**Mitigación real disponible**: descargar solo desde el repositorio oficial y verificar el
hash. **Mitigación pendiente**: firma con certificado de firma de código.

## 15. Controles presentes vs. ausentes

### 15.1 Presentes

| Control | Implementación |
|---|---|
| Superficie de red entrante nula | Por diseño |
| Cero telemetría | Verificable en las dependencias |
| Parámetros vinculados en SQL | 100 % de las consultas |
| Lista permitida de servicios | `stoppable_services` |
| Lista de procesos protegidos | `protected_names` |
| Validación de la IP a bloquear | Lista blanca de caracteres |
| Interruptor de acciones manuales | `manual_actions_enabled` |
| Confirmación de dos pasos | Limpieza de `%TEMP%`, purga de Docker, optimización |
| Guardas de la limpieza de temporales | Tres, acumulativas |
| Detección de cierre abrupto | Heartbeat + `clean_shutdown` |
| Detección de cambio de configuración | Huella FNV |
| Auditoría de acciones | Tabla `audit_log` |
| Secretos solo en variables de entorno | `ai.api_key_env_var` |
| Hashes de los artefactos | `SHA256SUMS.txt` |
| Política de seguridad publicada | `SECURITY.md` con contacto y proceso |
| `-D warnings` en clippy | CI falla ante cualquier advertencia |

### 15.2 Ausentes o pendientes

| Control | Prioridad | Comentario |
|---|:--:|---|
| ~~Escapado correcto en el toast~~ | ✅ | Resuelto — §8.2 |
| Firma digital | 🟠 Media-alta | Objetivo declarado de la versión 1.0 |
| `cargo audit` en CI | ✅ | Añadido como **gate**; 3 avisos ignorados con justificación |
| Huella criptográfica de la configuración | 🟡 Media | FNV → SHA-256 |
| Lectura de la auditoría desde el producto | 🟡 Media | La tabla se escribe pero no se consulta |
| Timeout en las invocaciones a PowerShell | 🟡 Media | Un cmdlet colgado bloquea la captura |
| Sistema de logs | 🟡 Media | Los fallos silenciosos no dejan rastro |
| Protección contra manipulación de la auditoría | 🟢 Baja | Encadenamiento o firma de registros |
| Cifrado en reposo | 🟢 Baja | Aporta poco frente al adversario que importa |
| Clave de IA fuera de la línea de comandos | 🟢 Baja | Ventana de exposición corta y bajo demanda |

## 16. Recomendaciones priorizadas

| # | Recomendación | Esfuerzo | Impacto |
|---|---|:--:|:--:|
| 1 | Corregir el escapado de `show_toast_notification` (`\'` → `''`), o pasar el texto por variable de entorno | Muy bajo | 🔴 Alto |
| ~~2~~ | ✅ **Hecho** — `cargo audit` en `ci.yml` (informativo hasta el primer informe limpio) | Bajo | 🟠 Alto |
| ~~3~~ | ✅ **Hecho** — `SECURITY.md` declara `v0.19.x` | Muy bajo | 🟡 Medio |
| 4 | Sustituir FNV-1a por SHA-256 en la huella de integridad de configuración | Bajo | 🟡 Medio |
| 5 | Añadir un timeout a las invocaciones a PowerShell | Medio | 🟡 Medio |
| 6 | Exponer `audit_log` en la interfaz y en la CLI (`rootcause audit`) | Medio | 🟡 Medio |
| 7 | Firma digital de los artefactos | Alto (coste económico) | 🟠 Alto |
| 8 | Advertir en la interfaz de que los reportes pueden contener líneas de comandos sensibles | Bajo | 🟡 Medio |
| 9 | Pasar la clave de IA por variable de entorno al proceso hijo | Bajo | 🟢 Bajo |
| 10 | Documentar el borrado de las reglas de firewall creadas | Muy bajo | 🟢 Bajo |

---

[← 10 · Configuración](10-configuration.md) · [Índice](README.md) · [Siguiente: 12 · Pruebas y calidad →](12-testing-and-quality.md)
