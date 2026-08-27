# 01 · Descripción general del sistema

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Qué es el sistema

**RootCause Windows Inspector** es una aplicación de escritorio y consola para Windows,
escrita en Rust, que observa continuamente el estado de un equipo y explica **por qué**
se comporta como se comporta.

Combina dos naturalezas en un mismo motor:

1. **Diagnóstico de rendimiento** — responde "¿qué está degradando este equipo ahora
   mismo?" señalando el proceso, la carpeta, el servicio o la conexión responsable.
2. **Sensor forense de ciberseguridad** — parte de la premisa de que *toda distorsión
   anómala de recursos puede ser el primer indicio de actividad no autorizada*, y por
   eso vigila también persistencia, servicios de seguridad, tráfico saliente y equipos
   nuevos en la red local.

La descripción oficial del paquete lo resume así (`Cargo.toml`, campo `description`):

> "Monitor visual y forense ligero para detectar procesos, archivos temporales,
> conexiones y trazas ETW que degradan Windows."

### 1.1 Qué NO es

Declarado explícitamente en el `README.md` del repositorio y respetado por el código:

- **No es un antivirus ni un EDR.** No tiene motor de firmas, no pone archivos en
  cuarentena y no elimina malware.
- **No es un IDS de red.** Su visión de red proviene de `netstat` y de la tabla de
  vecinos ARP/NDP, no de captura de paquetes.
- **No reemplaza a Windows Performance Analyzer (WPA).** Su resumen de trazas ETL busca
  acortar el tiempo hasta el primer hallazgo útil, no sustituir el análisis fino.
- **No aplica remediación automática.** `RemediationConfig::automatic_actions_enabled`
  vale `false` por defecto (`src/config.rs`) y no existe código que lo consuma para
  actuar sin intervención.

## 2. Qué problema resuelve

Windows expone métricas dispersas y sin interpretación. El Administrador de tareas dice
*qué* proceso consume, pero no *por qué* eso importa ni *qué* hacer. RootCause conecta
las piezas.

Preguntas concretas que el sistema responde en una sola vista:

| Pregunta del usuario | Cómo la responde | Dónde vive |
|---|---|---|
| ¿Qué proceso está cargando el disco? | Delta de I/O por proceso entre muestreos + sparkline | `InspectorService::collect_snapshot`, tab Procesos |
| ¿Qué carpeta temporal creció y cuánto? | Escaneo acotado de `%TEMP%`, `SoftwareDistribution` y `DeliveryOptimization` | `services/temp_scan.rs`, tab Temporales |
| ¿Esto viene de Windows Update? | Correlación proceso ↔ servicios `wuauserv`/`BITS`/`DoSvc` | `services/rules.rs::build_alerts` |
| ¿Qué ejecutable habla con IPs públicas? | `netstat -ano` + clasificación pública/privada + bloqueo por firewall | `services/network.rs`, tab Conexiones |
| ¿Cambió algo en mi autoarranque? | Diff contra baseline "buena conocida" en SQLite | `services/baseline.rs`, tab Autostart |
| ¿Se desactivó Windows Defender? | Vigilancia de servicios de seguridad y de `StartMode` + ruta del binario | `services/anomaly.rs::security_service_event` |
| ¿Hay alguien nuevo en mi red? | Vecinos ARP/NDP contra baseline de "red conocida" (clave = MAC) | `services/netscan.rs`, tab Red |
| ¿Cómo capturo evidencia sin añadir carga? | Control de WPR/ETW y resumen de la traza vía `tracerpt` | `services/etl.rs`, tab ETW/WPR |
| ¿Cómo dejo constancia de lo que pasó? | Reporte forense en Markdown + historial SQLite + auditoría de acciones | `services/report.rs`, `services/persistence.rs` |

## 3. A quién está dirigido

`INFERENCIA` — el repositorio no declara personas de usuario formales; los perfiles
siguientes se deducen de las ediciones que el producto entrega y de los documentos
de producto existentes (`docs/RECLUTADORES.md`, `docs/MANUAL_USUARIO.md`).

| Perfil | Qué edición usa | Qué obtiene |
|---|---|---|
| Usuario avanzado / dueño del problema | GUI (instalador o portable) | Veredicto visual, semáforo, acciones seguras de un clic |
| Administrador de sistemas | CLI-only (~4 MB) | `rootcause status --json` en scripts, Server Core, tareas programadas |
| Analista de seguridad / respuesta a incidentes | GUI + reporte forense | Incidentes correlacionados, evidencia, baselines, exportación |
| Desarrollador | Extensión VS Code | Severidad del equipo en la barra de estado mientras programa |
| Integrador / automatización | Módulo PowerShell | 9 cmdlets sobre `rootcause.exe` |

## 4. Actores y tipos de usuario

El sistema **no tiene autenticación, cuentas ni roles propios**. Corre con la identidad
del usuario de Windows que lo lanza. Los "actores" reales son:

| Actor | Naturaleza | Capacidad |
|---|---|---|
| Usuario estándar de Windows | Persona | Observar, exportar, generar reportes, limpiar su propio `%TEMP%` |
| Usuario administrador | Persona | Todo lo anterior + finalizar procesos, bloquear IPs por firewall, detener servicios, capturar con WPR |
| El propio agente RootCause | Proceso | Recolecta, clasifica, persiste y se automonitorea (heartbeat) |
| Proveedor de IA externo | Servicio remoto opcional | Solo si el usuario lo habilita: recibe un resumen de incidente y devuelve texto |

La separación de privilegios la impone Windows, no la aplicación. Ver
[11 · Seguridad](11-security.md#3-autenticación-y-autorización).

## 5. Casos de uso principales

### CU-01 · Diagnosticar lentitud en curso
El usuario abre la GUI, deja que se refresque cada 5 s y lee el banner de veredicto del
tab Resumen. Si un proceso aparece en rojo, revisa su línea de comandos y decide si lo
finaliza.

### CU-02 · Detectar cambios de persistencia
Tras la primera ejecución (que siembra la baseline en silencio), cualquier entrada nueva
o modificada en `Run`/`RunOnce`/carpetas `Startup`/tareas programadas se marca como
NUEVA / MODIFICADA / ELIMINADA y genera una anomalía `persistence-change`. El usuario
acepta la baseline solo si reconoce el cambio.

### CU-03 · Vigilar la red local
El tab Red lista los equipos del segmento con IP, MAC, fabricante y rol. Un equipo con
MAC no vista antes se marca `unknown-device`; si la MAC que cambia es la de la puerta de
enlace, la severidad sube a crítica (posible suplantación de router).

### CU-04 · Capturar evidencia profunda
Cuando la observación liviana no basta, el usuario inicia una captura WPR desde el tab
ETW/WPR, reproduce el problema, la detiene y pide el resumen del ETL sin salir de la app.

### CU-05 · Integrar en automatización
Un script consume `rootcause status --json` o `rootcause snapshot --output ruta.json`
en una tarea programada y alimenta un tablero externo.

### CU-06 · Dejar constancia forense
`rootcause report` (o el botón de la GUI, o la generación diaria automática si está
habilitada) escribe un Markdown archivable con veredicto, incidentes, alertas, cambios
de baseline, procesos de riesgo, conexiones públicas y temporales.

### CU-07 · Recuperar espacio de forma segura
Limpieza de `%TEMP%` con confirmación de dos pasos (solo entradas de más de 24 h, saltando
lo que esté en uso) y purga guiada de imágenes *dangling* y caché de build de Docker.

## 6. Funcionalidades principales

Agrupadas por capa, según el `README.md` y verificadas en el código:

**Observación liviana (modo principal)**
- Semáforo global de severidad y banner de veredicto con causa probable.
- Sparklines de CPU, RAM e I/O sobre un buffer circular de 60 muestras.
- Top de procesos con severidad, puntaje (0–255 saturado) y motivos legibles.
- Escaneo de temporales y cachés de Windows con umbrales configurables.
- Conexiones activas por proceso con foco en destinos públicos.
- Equipos cercanos de la red local con baseline de "red conocida".
- Eventos recientes del sistema y estado de servicios relevantes.
- Entradas de autoarranque con detección de cambios contra baseline.
- Historial SQLite con comparación A vs B y exportación JSON.
- Reporte forense en Markdown, manual y automático diario (opt-in).
- Interfaz bilingüe ES/EN, tres modos de tema, 12 secciones, icono de bandeja.

**Modo de precisión ETW/WPR**
- Iniciar / detener / cancelar captura WPR desde la interfaz.
- Registrar contexto humano del problema como marcador de la traza.
- Resumir el último ETL con `tracerpt` sin abrir WPA.

**Detección de comportamiento anómalo (V1)**
- 17 tipos de señal: consumo sostenido, crecimiento de memoria, escritura agresiva,
  tráfico saliente múltiple, escaneo de red local, rutas sospechosas, procesos fuera de
  la línea confiable, relación padre-hijo sospechosa, reaparición rápida, scripts
  repetitivos, alteración de controles de seguridad, persistencia sospechosa, cambio de
  persistencia, cambio de servicio, servicio de seguridad deshabilitado, dispositivo
  desconocido en la red y correlación de señales.
- Correlación en incidentes con severidad, score, hipótesis de causa y recomendación.

**Intervención controlada**
- Finalizar procesos no protegidos, bloquear IP remota, detener 4 servicios permitidos.
- Toda acción queda auditada en SQLite.

## 7. Flujo general de funcionamiento

```mermaid
flowchart LR
    A["Disparo<br/>timer 5s · F5 · comando CLI"] --> B["Recolección<br/>sysinfo + PowerShell + netstat"]
    B --> C["Clasificación<br/>rules::classify_process"]
    C --> D["Detección de anomalías<br/>anomaly + baseline"]
    D --> E["Alertas y veredicto<br/>rules::build_alerts"]
    E --> F["Incidente<br/>rules::derive_incident"]
    F --> G["Persistencia SQLite<br/>snapshots · incidents · audit_log"]
    F --> H["Salida<br/>GUI · CLI · JSON · reporte"]
```

**Explicación textual del diagrama.** Cada ciclo empieza por un disparo: el temporizador
de la GUI (5 s por defecto), la tecla `F5`, o la invocación de un comando de consola.
La recolección reúne datos de tres orígenes distintos —la biblioteca `sysinfo` para
procesos y memoria, scripts de PowerShell para eventos, servicios, autoarranque y red
local, y `netstat` para conexiones—. Esos datos crudos se clasifican proceso a proceso
en severidad y puntaje. Sobre esa clasificación corre el detector de anomalías, que
mantiene memoria entre muestras (rachas, reapariciones, baselines) y produce eventos
tipificados. Los eventos se convierten en alertas priorizadas que fijan el veredicto
global, y si hay una señal dominante se deriva un incidente resumido. Todo se persiste
en SQLite y se entrega al consumidor —la interfaz gráfica, la consola, un JSON exportado
o un reporte Markdown—.

## 8. Entradas y salidas

### 8.1 Entradas

| Entrada | Origen | Módulo que la lee |
|---|---|---|
| Procesos, CPU, memoria, I/O, red agregada | Crate `sysinfo` (APIs de Windows) | `services/inspector.rs` |
| Conexiones TCP/UDP | `netstat -ano -n` | `services/windows.rs` → `services/network.rs` |
| Eventos del sistema | PowerShell `Get-WinEvent` | `services/windows.rs::recent_system_events` |
| Servicios | PowerShell `Get-Service` / CIM | `services/windows.rs::relevant_services` |
| Autoarranque | PowerShell sobre `Run`/`RunOnce`, carpetas `Startup`, `Get-ScheduledTask` | `services/windows.rs::persistence_entries` |
| Vecinos de red | PowerShell `Get-NetRoute` + `Get-NetNeighbor` (+ ping opcional) | `services/windows.rs::network_scan_raw` |
| Carpetas temporales | Sistema de archivos vía `walkdir` | `services/temp_scan.rs` |
| Trazas ETL | `wpr.exe` + `tracerpt.exe` | `services/windows.rs`, `services/etl.rs` |
| Uso de disco de Docker | `docker system df --format json` | `services/docker.rs` |
| Configuración del usuario | `rootcause-config.json` | `src/config.rs` |
| Argumentos de consola | `std::env::args()` | `src/main.rs` → `src/cli.rs` |
| Clave de API de IA | Variable de entorno (por defecto `ROOTCAUSE_AI_API_KEY`) | `services/ai.rs` |

### 8.2 Salidas

| Salida | Formato | Destino |
|---|---|---|
| Interfaz gráfica | Ventana nativa `eframe`/`egui` | Pantalla |
| Estado y tablas | Texto formateado | Consola |
| Instantánea completa | JSON (`SystemSnapshot` serializado) | Archivo elegido o carpeta de descargas |
| Historial | Tabla SQLite + respaldo JSON | `%LOCALAPPDATA%\RootCauseInspector\` |
| Incidentes | Filas SQLite con `payload_json` completo | Misma carpeta |
| Auditoría de acciones | Tabla SQLite `audit_log` | Misma carpeta |
| Reporte forense | Markdown | `%LOCALAPPDATA%\RootCauseInspector\reports\` |
| Trazas y análisis | `.etl`, `.xml`, `summary.txt`, `trace-analysis.json` | `Documentos\RootCause\traces\` |
| Notificaciones | Toast de Windows | Escritorio |
| Icono de bandeja | Punto de color + tooltip | Bandeja del sistema |
| Código de salida | Entero | Proceso llamante |

## 9. Componentes más importantes

| Componente | Archivo | Responsabilidad en una frase |
|---|---|---|
| `InspectorService` | `src/services/inspector.rs` | Motor central: orquesta recolección, diff de baselines, persistencia y acciones |
| `RootCauseApp` | `src/app.rs` | Toda la interfaz gráfica: 12 tabs, estado de UI, temas, atajos |
| CLI | `src/cli.rs` | 17 comandos de consola (más `--help` y `--version`) sobre el mismo motor |
| `AnomalyTracker` | `src/services/anomaly.rs` | Heurísticas con memoria entre muestras y correlación de señales |
| Motor de baseline | `src/services/baseline.rs` | Diff genérico "estado bueno conocido" para cualquier superficie vigilada |
| `PersistenceStore` | `src/services/persistence.rs` | SQLite: historial, incidentes, auditoría y baselines |
| Capa Windows | `src/services/windows.rs` | Único punto donde se invocan utilidades nativas del sistema |
| Modelos | `src/models.rs` | 31 structs/enums serializables que atraviesan todas las capas |

## 10. Tecnologías utilizadas

| Tecnología | Versión | Por qué está |
|---|---|---|
| Rust | edición 2024, toolchain `stable` | Binario único sin runtime, seguridad de memoria, bajo consumo |
| `eframe` / `egui` | 0.27 | Interfaz gráfica inmediata sin dependencias de sistema pesadas |
| `sysinfo` | 0.38 | Métricas de procesos, memoria y red multiplataforma |
| `rusqlite` (bundled) | 0.31 | SQLite incrustado; el `.exe` no necesita DLL externa |
| `serde` / `serde_json` | 1 | Serialización de modelos a JSON y a la configuración |
| `chrono` | 0.4 | Marcas de tiempo UTC y formateo local |
| `anyhow` | 1 | Errores con contexto en toda la capa de servicios |
| `walkdir` | 2.5 | Recorrido acotado de carpetas temporales |
| `regex` | 1 | Extracción de IPv4 en el análisis de trazas |
| `dirs` | 6 | Rutas estándar de datos, documentos y descargas |
| `tray-icon` | 0.14 | Icono de bandeja (solo edición GUI) |
| `winres` | 0.1 (build) | Icono y metadatos del ejecutable en Windows |
| PowerShell | del sistema | Recolección de eventos, servicios, autoarranque y red |
| TypeScript | 5.3 | Extensión de VS Code |
| Inno Setup | del entorno de CI | Instalador de Windows |
| GitHub Actions | — | CI, release y despliegue de la landing |

`Cargo.lock` fija **317 paquetes** en total (directos + transitivos). Ver
[11 · Seguridad → Dependencias](11-security.md#9-dependencias-y-superficie-de-terceros).

## 11. Dependencias principales y su papel

Solo hay **13 dependencias directas de runtime** y **1 de build**. Dos son opcionales y
solo entran con la feature `gui`:

```mermaid
flowchart TD
    RC["rootcause"]
    RC --> SI["sysinfo<br/>procesos · memoria · red"]
    RC --> RQ["rusqlite bundled<br/>historial · baselines"]
    RC --> SD["serde + serde_json<br/>modelos · config · JSON"]
    RC --> CH["chrono<br/>tiempos"]
    RC --> AH["anyhow<br/>errores con contexto"]
    RC --> WD["walkdir<br/>escaneo temporales"]
    RC --> RE["regex<br/>IPv4 en ETL"]
    RC --> DR["dirs<br/>rutas de usuario"]
    RC -.->|feature gui| EF["eframe + egui<br/>interfaz"]
    RC -.->|feature gui| TI["tray-icon<br/>bandeja"]
    RC ==>|proceso hijo| PS["powershell.exe"]
    RC ==>|proceso hijo| NS["netstat · taskkill · wpr · tracerpt · docker"]
```

**Explicación textual.** Las flechas continuas son dependencias compiladas dentro del
binario; las punteadas solo existen en la edición GUI; las gruesas no son dependencias
de compilación sino **procesos externos** que el binario invoca en tiempo de ejecución.
Esa última distinción es la más importante para entender el sistema: una parte
significativa de la recolección no está en el código Rust sino en scripts de PowerShell
incrustados como cadenas literales en `src/services/windows.rs`.

## 12. Límites del sistema

Declarados por el propio repositorio y confirmados en el código:

- **Solo Windows.** El código compila en otras plataformas gracias a bloques
  `#[cfg(not(target_os = "windows"))]` que devuelven vacío, pero no aporta nada útil
  fuera de Windows.
- **Sin binario firmado.** SmartScreen advertirá en la primera ejecución.
- **El escaneo de temporales es acotado**: máximo 20 000 archivos por entrada
  (`MAX_FILES_PER_ENTRY`, `src/services/temp_scan.rs`) y raíces predefinidas. No indexa
  el disco completo.
- **`netstat` no es forense de red.** No hay captura de paquetes ni inspección de
  contenido; el tab Red descubre *quién está cerca*, no *qué transmiten los demás*.
- **El resumen ETL no sustituye WPA** para pivoteo temporal fino ni resolución de símbolos.
- **Sin monitoreo 24/7.** El Windows Service es un esqueleto no funcional
  (`src/bin/rootcause-service.rs`); el agente solo observa mientras la app está abierta.
- **Detener servicios o procesos es mitigación puntual**, no solución.

## 13. Integraciones externas

| Integración | Naturaleza | Obligatoria | Detalle |
|---|---|---|---|
| PowerShell | Proceso hijo local | Sí | Sin ella se pierden eventos, servicios, autoarranque y red local |
| `netstat`, `taskkill` | Proceso hijo local | Sí (para esas funciones) | Incluidos en Windows |
| Windows Performance Toolkit (`wpr`, `wpa`, `tracerpt`) | Proceso hijo local | No | El modo precisión se desactiva con elegancia si falta |
| Docker CLI | Proceso hijo local | No | El tab Temporales muestra "no disponible" si falta |
| Firewall de Windows | `New-NetFirewallRule` | No | Solo al bloquear una IP |
| Proveedor de IA compatible con OpenAI | HTTPS saliente vía `Invoke-RestMethod` | No | Apagado por defecto; requiere endpoint + clave en variable de entorno |
| GitHub Actions / GitHub Releases | CI/CD | No (para usar el producto) | Compila, empaqueta y publica los 6 artefactos |
| GitHub Pages | Hospedaje | No | Sirve `landing/` |

**No hay telemetría.** No existe ninguna llamada de red saliente en el código fuera del
adaptador de IA opcional. Ver [11 · Seguridad](11-security.md).

## 14. Estado general observado en el repositorio

| Aspecto | Observación |
|---|---|
| Madurez del núcleo | Alta. El motor, la persistencia y las heurísticas están completos y cohesionados |
| Madurez de la interfaz | Alta en funcionalidad; `src/app.rs` con 6 998 líneas es el punto de deuda estructural más claro |
| Cobertura de pruebas | 26 tests unitarios en 12 módulos; sin tests de integración ni de UI |
| Documentación previa | Muy extensa: 36 documentos en `docs/` + README de 491 líneas |
| Comentarios en el código | Densidad alta y de calidad: todos los módulos tienen doc de módulo `//!` y la mayoría de los tipos y funciones públicas tienen `///` |
| CI | Tres workflows verdes en el commit analizado: formato, clippy con `-D warnings`, tests, build release, empaquetado y despliegue de landing |
| Deuda declarada | El propio repositorio la lista en `docs/PLAN_MAESTRO.md` §III; ver [15](15-risks-and-technical-debt.md) para el estado verificado |
| Bloqueantes de distribución | `meta::EMAIL` vacío, `meta::GITLAB` sin confirmar, sin firma digital |

---

## 15. El sistema explicado para una persona no técnica

Imagina que tu computador es una casa con mucha gente dentro. Algunos son residentes
normales —el navegador, el editor de texto, el antivirus—. Otros llegaron hace poco y no
sabes bien quiénes son.

Windows te da algo parecido a una lista de nombres: puedes ver quién está, pero no qué
está haciendo ni si debería estar ahí. **RootCause es como un conserje atento que anota
lo que ve y te lo cuenta en palabras claras.**

Este conserje hace cinco cosas:

**Primero, mira.** Cada pocos segundos revisa quién consume más energía en la casa: quién
usa el procesador, quién llena el disco, quién ocupa la memoria, quién está llamando por
teléfono hacia afuera.

**Segundo, compara con lo normal.** No se alarma porque alguien haga ruido una vez. Se
fija en patrones: alguien que lleva varios minutos gritando, alguien que sigue llenando
cajas sin parar, alguien que llama a muchos números distintos en poco rato.

**Tercero, recuerda cómo estaba la casa.** La primera vez que arranca, saca una foto de
las cosas que deberían estar fijas: qué programas se abren solos al encender el
computador, qué servicios están configurados, qué otros equipos hay conectados a tu red.
Esa foto es su "estado bueno conocido". Si mañana aparece algo que no estaba en la foto
—un programa nuevo que se abre solo, un equipo desconocido en tu wifi— te avisa. Y no
deja de avisarte hasta que tú le digas "sí, ese soy yo, guárdalo como normal".

**Cuarto, explica.** No te dice solo "el proceso X usa 80% de CPU". Te dice qué significa
eso, qué lo pudo causar y qué podrías hacer. Y guarda la evidencia por escrito, con fecha
y hora, para que puedas revisarla después o mostrársela a alguien.

**Quinto, deja que tú decidas.** Puede cerrar un programa, bloquear una conexión o parar
un servicio —pero solo si tú se lo pides. Nunca actúa por su cuenta.

### Tres aclaraciones honestas

**No es un antivirus.** Un antivirus reconoce amenazas conocidas y las elimina. RootCause
no reconoce ni elimina nada: solo nota cuando algo se comporta raro y te lo muestra.
Los dos juntos funcionan mejor que cualquiera por separado — RootCause a veces ve cosas
que el antivirus no busca, y el antivirus elimina cosas que RootCause solo puede señalar.

**No adivina.** Cuando dice "esto es sospechoso", está diciendo "esto se salió de lo
habitual, míralo". Puede equivocarse: una actualización legítima de Windows también
escribe mucho en disco. Por eso siempre muestra la evidencia en la que se basa, para que
tú juzgues.

**Todo se queda en tu computador.** No envía nada a internet. El historial, los reportes
y las fotos del "estado bueno" viven en una carpeta de tu propio equipo. La única
excepción es si tú activas manualmente la ayuda de una inteligencia artificial externa,
que viene apagada de fábrica.

---

[← Índice](README.md) · [Siguiente: 02 · Instalación y ejecución →](02-installation-and-execution.md)
