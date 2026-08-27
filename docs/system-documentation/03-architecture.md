# 03 · Arquitectura

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Estilo arquitectónico

RootCause es una **aplicación monolítica de escritorio en capas**, con un núcleo de
servicios compartido por dos frontends (GUI y CLI) que se seleccionan en tiempo de
compilación mediante *feature flags*.

Rasgos que definen el estilo:

| Rasgo | Evidencia |
|---|---|
| **Monolito de proceso único** | Un solo binario `rootcause.exe`; no hay servidor, ni IPC, ni base de datos remota |
| **Núcleo compartido, frontends intercambiables** | `app.rs` y `cli.rs` consumen el mismo `InspectorService` sin duplicar lógica |
| **Compilación condicional por edición** | `#[cfg(feature = "gui")]` en `main.rs`, `app.rs` y `tray.rs`; sin la feature, el binario baja de ~18 MB a ~4 MB |
| **Modelo de dominio anémico y serializable** | `src/models.rs` contiene datos + `label()`; toda la lógica vive en `services/` |
| **Pipeline de captura sin estado compartido mutable global** | Cada `collect_snapshot()` produce un `SystemSnapshot` completo e inmutable |
| **Integración por proceso hijo** | Toda interacción con Windows pasa por `Command::new(...)` en `services/windows.rs` |
| **Adaptadores desacoplados y opcionales** | IA, Docker, WPR y bandeja: si faltan, el sistema sigue funcionando |

## 2. Diagrama de arquitectura

```mermaid
flowchart TB
    subgraph PRES["Capa de presentación"]
        GUI["app.rs · RootCauseApp<br/>12 tabs · eframe/egui<br/>feature gui"]
        CLI["cli.rs · run()<br/>17 comandos"]
        TRAY["tray.rs · Tray<br/>feature gui"]
    end

    subgraph ORQ["Capa de orquestación"]
        INS["inspector.rs<br/>InspectorService"]
    end

    subgraph DOM["Capa de dominio y reglas"]
        RUL["rules.rs<br/>clasificación · alertas · incidentes"]
        ANO["anomaly.rs<br/>AnomalyTracker · 11 señales"]
        BAS["baseline.rs<br/>motor genérico de diff"]
        RES["resilience.rs<br/>salud del agente"]
    end

    subgraph REC["Capa de recolección"]
        WIN["windows.rs<br/>PowerShell · netstat · WPR"]
        NET["network.rs<br/>parseo netstat"]
        NSC["netscan.rs<br/>vecinos de red"]
        TMP["temp_scan.rs<br/>carpetas temporales"]
        ETL["etl.rs<br/>resumen de trazas"]
        DOC["docker.rs<br/>uso de disco"]
    end

    subgraph PER["Capa de persistencia y salida"]
        PST["persistence.rs<br/>SQLite"]
        REP["report.rs<br/>Markdown forense"]
        AI["ai.rs<br/>adaptador opcional"]
    end

    subgraph EXT["Externos"]
        OS["Windows<br/>powershell · netstat · taskkill<br/>wpr · tracerpt · docker"]
        DB[("rootcause-history.db")]
        API["Proveedor IA<br/>HTTPS"]
    end

    MOD["models.rs · 31 tipos"]
    CFG["config.rs · RootCauseConfig"]
    I18["i18n.rs · tr()"]

    GUI --> INS
    CLI --> INS
    GUI --> TRAY
    INS --> RUL
    INS --> ANO
    INS --> BAS
    INS --> RES
    INS --> WIN
    INS --> NET
    INS --> NSC
    INS --> TMP
    INS --> ETL
    INS --> PST
    INS --> AI
    CLI --> DOC
    GUI --> DOC
    CLI --> REP
    GUI --> REP
    BAS --> PST
    WIN --> OS
    DOC --> OS
    PST --> DB
    AI -->|vía windows.rs| OS
    OS -.->|Invoke-RestMethod| API

    MOD -.-> PRES
    MOD -.-> ORQ
    MOD -.-> DOM
    MOD -.-> REC
    MOD -.-> PER
    CFG -.-> ORQ
    CFG -.-> DOM
    I18 -.-> PRES
```

**Explicación textual.** La presentación (arriba) no conoce Windows: solo habla con
`InspectorService`. El orquestador reúne datos de la capa de recolección, los pasa por la
capa de dominio para clasificarlos y detectar anomalías, y entrega el resultado a la capa
de persistencia. `models.rs`, `config.rs` e `i18n.rs` son transversales: los atraviesan
todas las capas (líneas punteadas) sin pertenecer a ninguna. La única capa que toca el
sistema operativo es la de recolección, y dentro de ella `windows.rs` concentra
prácticamente todas las invocaciones. Nótese un detalle no obvio: el adaptador de IA
**no abre un socket propio** — delega la petición HTTPS en `Invoke-RestMethod` de
PowerShell, es decir, sale al exterior a través del mismo canal que el resto de la
recolección.

## 3. Capas y responsabilidades

| Capa | Archivos | Responsabilidad | Qué NO hace |
|---|---|---|---|
| **Presentación** | `app.rs`, `cli.rs`, `tray.rs` | Dibujar, formatear, recibir intención del usuario, atajos, temas, idioma | No invoca Windows ni SQLite directamente |
| **Orquestación** | `inspector.rs` | Secuenciar la captura, cruzar baselines, persistir, exponer acciones seguras, validar permisos de acción | No dibuja ni parsea salidas nativas |
| **Dominio y reglas** | `rules.rs`, `anomaly.rs`, `baseline.rs`, `resilience.rs` | Clasificar, puntuar, detectar, correlacionar, decidir severidad | No hace I/O (salvo `baseline` y `resilience`, que leen/escriben su propio estado) |
| **Recolección** | `windows.rs`, `network.rs`, `netscan.rs`, `temp_scan.rs`, `etl.rs`, `docker.rs` | Obtener datos crudos y convertirlos en modelos | No decide severidad global ni persiste |
| **Persistencia y salida** | `persistence.rs`, `report.rs`, `ai.rs` | Guardar, recuperar, exportar, enriquecer | No recolecta ni clasifica |
| **Transversal** | `models.rs`, `config.rs`, `i18n.rs`, `meta.rs` | Tipos compartidos, configuración, traducción, constantes de producto | No tienen lógica de negocio |

### 3.1 Excepciones al modelo de capas

Documentadas para que nadie las descubra por sorpresa:

1. **`network.rs::is_public_ip` se usa desde `etl.rs`.** Es una dependencia lateral entre
   dos módulos de recolección. Es deliberada: consolida en un solo lugar la heurística de
   IP pública/privada, y `docs/PLAN_MAESTRO.md` la registraba como duplicación a resolver.
   **Ya está resuelta** en el commit analizado: `etl.rs` importa y reutiliza la función.
2. **`ai.rs` depende de `windows.rs`.** El adaptador de IA está en la capa de salida pero
   necesita ejecutar PowerShell. Es la consecuencia de no incluir un cliente HTTP en las
   dependencias.
3. **`app.rs` y `cli.rs` llaman a `docker.rs` y `report.rs` directamente**, sin pasar por
   `InspectorService`. Son funciones libres sin estado, y esas capacidades no forman parte
   del ciclo de captura.
4. **`baseline.rs` recibe `&PersistenceStore`.** La capa de dominio toca la de
   persistencia. Es el precio de que el motor de baseline sea reutilizable sin que el
   orquestador tenga que reimplementar el diff por cada superficie.

## 4. Mapa mental del sistema

```mermaid
mindmap
  root((RootCause))
    Observar
      Procesos
        CPU · RAM · I/O delta
        Command line bajo demanda
        Severidad y score
      Recursos
        Temporales y cachés
        Docker
      Red
        Conexiones netstat
        Vecinos ARP/NDP
      Sistema
        Eventos
        Servicios
        Autoarranque
    Comparar
      Baseline autoarranque
      Baseline servicios
      Baseline red conocida
      Rachas entre muestras
    Interpretar
      Reglas y umbrales
      17 tipos de señal
      Correlación en incidentes
      Veredicto global
    Registrar
      SQLite historial
      SQLite incidentes
      SQLite auditoría
      Reporte Markdown
      Export JSON
    Actuar
      Finalizar proceso
      Bloquear IP
      Detener servicio
      Limpiar TEMP
      Purgar Docker
      Capturar WPR
    Cuidarse
      Heartbeat
      Cierre abrupto
      Integridad de config
      Backoff
```

**Explicación textual.** El sistema se organiza en seis verbos. *Observar* reúne el
presente. *Comparar* introduce la dimensión temporal: sin memoria de cómo estaba el equipo
antes, "un programa nuevo en el arranque" no significa nada. *Interpretar* convierte
números en severidad y causa probable. *Registrar* materializa la evidencia para que
sobreviva al cierre de la aplicación. *Actuar* es siempre manual y siempre auditado.
*Cuidarse* es la rama que vigila al propio agente, bajo la premisa de que una herramienta
forense puede convertirse en objetivo de manipulación.

## 5. Diagrama de componentes

```mermaid
flowchart LR
    subgraph BIN["Binario rootcause.exe"]
        direction TB
        M["main.rs<br/>despacho GUI/CLI"]
        A["app.rs"]
        C["cli.rs"]
        I["inspector.rs"]
        S["services/*"]
    end

    subgraph BIN2["Binario rootcause-service.exe"]
        SVC["bin/rootcause-service.rs<br/>ESQUELETO · exit 1"]
    end

    subgraph ADAPT["Adaptadores externos"]
        PSM["RootCause.psm1<br/>9 cmdlets"]
        VSX["Extensión VS Code<br/>TypeScript"]
    end

    subgraph PKG["Empaquetado"]
        ISS["Inno Setup .iss"]
        SCOOP["Scoop / Winget / Chocolatey"]
    end

    M --> A
    M --> C
    A --> I
    C --> I
    I --> S
    PSM -->|invoca| BIN
    VSX -->|invoca status --json| BIN
    ISS --> BIN
    SCOOP --> BIN
```

**Explicación textual.** El repositorio produce **dos** binarios, no uno: Cargo descubre
automáticamente `src/bin/rootcause-service.rs` y lo compila. Ese segundo binario es hoy
un esqueleto documentado que imprime un mensaje y termina con código 1 — no implementa el
servicio de Windows. El módulo PowerShell y la extensión de VS Code **no son motores
alternativos**: son envoltorios que ejecutan `rootcause.exe` y parsean su salida JSON.

## 6. Dependencias entre módulos

```mermaid
flowchart TD
    app --> inspector
    app --> docker
    app --> report
    app --> config
    app --> i18n
    app --> models
    app --> tray
    cli --> inspector
    cli --> docker
    cli --> report
    cli --> meta
    inspector --> rules
    inspector --> anomaly
    inspector --> baseline
    inspector --> resilience
    inspector --> persistence
    inspector --> windows
    inspector --> network
    inspector --> netscan
    inspector --> temp_scan
    inspector --> etl
    inspector --> ai
    inspector --> config
    baseline --> persistence
    anomaly --> network
    etl --> network
    ai --> windows
    netscan --> models
    rules --> config
```

**Grafo acíclico.** No hay ciclos de dependencia entre módulos. `models.rs` es hoja
(no depende de nada del proyecto salvo `serde`/`chrono`) y `inspector.rs` es el nodo de
mayor fan-out (12 dependencias internas), lo que refleja su rol de orquestador.

## 7. Patrones de diseño identificados

| Patrón | Dónde | Cómo se manifiesta |
|---|---|---|
| **Facade** | `InspectorService` | Una fachada única sobre 10 subsistemas; GUI y CLI no conocen la complejidad interna |
| **Strategy / política parametrizada** | `SurfaceSpec` en `baseline.rs` | Cada superficie vigilada aporta sus textos y su id; el algoritmo de diff es uno solo |
| **Adapter** | `ai.rs`, `docker.rs`, `tray.rs` | Envuelven un sistema externo tras una interfaz propia y degradan si falta |
| **Repository** | `PersistenceStore` | Encapsula todo el SQL; ningún otro módulo escribe consultas |
| **Immediate mode UI** | `app.rs` con `egui` | No hay árbol de widgets retenido; la UI se redibuja cada frame desde el estado |
| **Builder de parámetros** | `ProcessEventSpec`, `AlertBuildInputs`, `DetectionInput` | Structs de parámetros con vida `'a` para evitar funciones con 8+ argumentos |
| **Null Object / degradación** | `DockerScan::unavailable`, `Tray::new() -> Option` | El caso "no disponible" es un valor legítimo, no un error que propague |
| **Memoization** | `public_ipv4_regex` con `OnceLock` | La regex se compila una sola vez en todo el proceso |
| **Parseo puro separado de la ejecución** | `netscan::scan_from_json` vs `windows::network_scan_raw` | El parseo es testeable sin Windows; la ejecución no |

### 7.1 Principios de ingeniería observados

- **Fail-soft por defecto**: la recolección usa `unwrap_or_default()` de forma sistemática.
  Si `netstat` falla, se devuelve una lista vacía de conexiones y la captura continúa. La
  aplicación prefiere un dato incompleto a no dar ninguno.
- **Honestidad como requisito**: el modelo incluye campos `limitations: Vec<String>` en
  `TempOverview`, `NetworkScan` y `TraceAnalysisSummary`. Lo que **no** se pudo medir se
  declara en la propia salida, no se oculta.
- **La primera foto nunca alarma**: toda baseline se siembra en silencio. Un producto que
  alerta de todo el primer día es un producto que se ignora al segundo.
- **Los cambios son pegajosos**: un cambio detectado se sigue reportando hasta que el
  usuario lo acepta explícitamente. No caduca solo.
- **Validación en profundidad**: `block_remote_ip` valida la IP y además
  `InspectorService::block_remote_ip` la extrae del endpoint antes; `stop_service` valida
  el nombre y además el orquestador comprueba la lista permitida.
- **Cero telemetría verificable**: se puede comprobar en `Cargo.toml` — no hay ningún
  cliente HTTP entre las dependencias.

## 8. Flujo entre interfaz, lógica, datos e integraciones

```mermaid
sequenceDiagram
    autonumber
    actor U as Usuario
    participant APP as RootCauseApp
    participant INS as InspectorService
    participant RES as ResilienceMonitor
    participant SYS as sysinfo
    participant WIN as windows.rs
    participant RUL as rules.rs
    participant ANO as AnomalyTracker
    participant BAS as baseline.rs
    participant DB as SQLite

    U->>APP: F5 o timer de 5 s
    APP->>INS: collect_snapshot()
    INS->>RES: heartbeat()
    RES-->>INS: auditorías pendientes
    INS->>DB: record_audit()
    INS->>SYS: refresh_all()
    SYS-->>INS: procesos · memoria · red
    loop por cada proceso
        INS->>RUL: classify_process(...)
        RUL-->>INS: severidad · score · motivos
    end
    INS->>WIN: batch_process_cmdlines(pids críticos)
    INS->>WIN: netstat() · network_scan_raw() · persistence_entries()
    INS->>WIN: recent_system_events() · relevant_services()
    WIN-->>INS: JSON y texto crudos
    INS->>BAS: diff_surface(red · servicios)
    BAS->>DB: load_baseline() / replace_baseline()
    BAS-->>INS: ítems anotados + eventos de cambio
    INS->>ANO: analyze(DetectionInput)
    ANO-->>INS: Vec<AnomalyEvent>
    INS->>RUL: build_alerts(...)
    RUL-->>INS: Vec<Alert> + veredicto global
    INS->>RUL: derive_incident(snapshot)
    RUL-->>INS: Option<IncidentSummary>
    INS->>DB: persist_incident() · persist_snapshot()
    INS-->>APP: SystemSnapshot
    APP->>U: redibuja 12 tabs · toast si Critical · color de bandeja
```

**Explicación textual.** El ciclo empieza y termina en el usuario. Lo relevante del orden:
el *heartbeat* se registra **antes** que nada, de modo que la evidencia de que el agente
estaba vivo existe aunque la captura falle después. Las líneas de comandos se piden
**en lote y solo para los procesos que lo justifican** (críticos, alta escritura, rutas
sospechosas, motores de script), como máximo 12, porque consultarlas una a una sería caro.
El diff de baselines ocurre **antes** del análisis de anomalías, para que los cambios
detectados entren en la misma cola de eventos y compitan por prioridad con las señales
heurísticas. Solo después se construyen las alertas y se fija el veredicto.

## 9. Procesos síncronos y asíncronos

**El sistema es enteramente síncrono y de un solo hilo lógico.** No usa `async`, no hay
runtime asíncrono entre las dependencias, y no se crean hilos con `std::thread::spawn`
en el código propio.

| Aspecto | Realidad |
|---|---|
| Captura | Síncrona y bloqueante dentro del hilo de UI |
| Procesos hijos | `Command::output()` bloquea hasta que el hijo termina |
| Concurrencia real | Solo la que aporta `eframe`/`winit` internamente para el bucle de eventos |
| Estado compartido entre hilos | Únicamente `i18n::CURRENT`, un `AtomicU8` |
| Paralelismo dentro de la recolección | Ninguno en Rust; el barrido profundo de red sí paraleliza **dentro del script PowerShell** con pings asíncronos |

**Consecuencia práctica.** Una captura completa bloquea el redibujado de la interfaz
mientras dura. El coste dominante son las invocaciones a PowerShell: cada una arranca un
proceso nuevo. El código lo mitiga agrupando trabajo (un solo script para toda la red, un
solo script para todas las líneas de comandos) pero no lo elimina. Es la limitación
arquitectónica más relevante del diseño actual y está registrada en
[15 · Riesgos y deuda técnica](15-risks-and-technical-debt.md).

## 10. Manejo de estado

| Estado | Dónde vive | Duración | Notas |
|---|---|---|---|
| Instantánea actual | `RootCauseApp::snapshot` | Hasta la siguiente captura | Inmutable una vez construida |
| Baselines de I/O por PID | `InspectorService::process_baselines` | Vida del proceso | Se purga cada ciclo con `retain` sobre los PIDs vivos |
| Rachas de anomalía | `AnomalyTracker::process_history` | Vida del proceso | Purgado cada ciclo con `retain` sobre los PIDs presentes en la muestra |
| Reapariciones y firmas de script | `AnomalyTracker::respawn_history` / `script_history` | Ventana `respawn_window_secs` | Purgados por antigüedad, no por PID: se descarta lo que lleva más de la ventana sin verse |
| Baselines de superficie | Tablas `persistence_baseline` y `baseline` | Permanente hasta que el usuario acepte otra | Sobreviven al reinicio |
| Salud del agente | `rootcause-agent-state.json` | Permanente | Permite detectar cierres abruptos entre ejecuciones |
| Historial de métricas para sparklines | `RootCauseApp::metric_history` | 60 muestras (≈5 min) | `VecDeque` con capacidad fija |
| Idioma activo | `i18n::CURRENT` (`AtomicU8`) | Vida del proceso | Global deliberado, para no cablear `Lang` por cada función de dibujo |

**Ningún mapa de estado en memoria crece sin control.** Los tres mapas de
`AnomalyTracker` se recortan al final de cada `analyze()` (`anomaly.rs`, cierre del
método) y `process_baselines` hace lo propio en `collect_snapshot`. Es un punto que la
deuda técnica histórica del repositorio (`docs/PLAN_MAESTRO.md` §III, "Limpiar baselines
I/O de PIDs muertos") daba por pendiente y que **ya está resuelto** en el commit
analizado.

## 11. Manejo de errores

Tres estrategias distintas según la capa:

| Estrategia | Dónde | Comportamiento |
|---|---|---|
| **`Result` con contexto** (`anyhow`) | Recolección y acciones | El error sube con `.context("...")` describiendo qué se intentaba |
| **Absorción con valor por defecto** | `collect_snapshot` | `windows::netstat()` falla → `Vec::new()`; la captura continúa |
| **Error como dato visible** | `SystemSnapshot::alerts` | Un fallo de persistencia se convierte en una `Alert` de severidad Warning que el usuario ve |

Ejemplo del tercer patrón, en `collect_snapshot`: si `persist_snapshot` falla, no se
propaga el error ni se aborta; se añade una alerta *"Persistencia con advertencia"* con la
pista *"La app sigue funcionando; solo se pierde este punto del historial"*. El mismo
tratamiento recibe una configuración inválida: se usan los valores por defecto y se
inyecta una alerta *"Configuración con fallback"*.

**Panics.** El perfil de release usa `panic = "abort"`, así que un panic mata el proceso
sin desenrollado. Las únicas rutas que pueden entrar en pánico en el código propio son:

- `build.rs` con `.expect(...)` — solo afecta a la compilación, no al runtime.
- `public_ipv4_regex` con `.expect("regex IPv4 debe compilar")` — sobre una regex literal
  constante que no depende de entrada externa; no puede fallar en la práctica.

## 12. Autenticación y autorización

**No existen dentro de la aplicación.** No hay login, ni cuentas, ni roles, ni sesiones.
La autorización la delega íntegramente en Windows:

- Las operaciones privilegiadas fallan con el error del sistema si el proceso no está
  elevado. La aplicación no comprueba la elevación por adelantado.
- La aplicación añade **restricciones propias por encima** de las de Windows: aunque el
  usuario sea administrador, `InspectorService` se niega a terminar procesos de su lista
  `protected_names` (12 procesos críticos de Windows), a terminarse a sí misma, o a
  detener servicios fuera de la lista `stoppable_services` (`bits`, `dosvc`, `sysmain`,
  `wuauserv`).

Detalle completo en [11 · Seguridad](11-security.md).

## 13. Persistencia y caché

| Mecanismo | Tecnología | Qué guarda |
|---|---|---|
| Historial e incidentes | SQLite (`rusqlite` bundled) | 5 tablas, retención por recorte |
| Configuración | JSON | Preferencias y umbrales del usuario |
| Estado del agente | JSON | Heartbeat, cierres, huella de configuración |
| Respaldo del historial | JSON | Copia de las últimas N filas |
| Reportes forenses | Markdown | Documentos archivables con marca de tiempo |
| Trazas | `.etl` + `.xml` + `trace-analysis.json` | Evidencia de precisión |
| Marcador de reporte diario | Archivo de texto plano | Última fecha en que se generó el reporte automático |

**Caché en memoria**: solo dos, ambas explícitas — la regex IPv4 (`OnceLock`) y el último
análisis de traza cargado desde disco (`precision_last_analysis_path`). No hay caché de
resultados de PowerShell: cada captura vuelve a preguntar.

Esquema y diccionario de datos en [07 · Base de datos](07-database.md).

## 14. Procesos en segundo plano

| Proceso | Estado | Detalle |
|---|---|---|
| Refresco automático de la GUI | ✅ Activo | Timer del bucle de eventos, intervalo configurable (5 s por defecto) |
| Heartbeat del agente | ✅ Activo | Se persiste como mucho cada `heartbeat_interval_secs` (15 s por defecto) |
| Reporte forense diario | ✅ Activo, opt-in | Se dispara al detectar cambio de fecha, si `ui.daily_report` está activo |
| Icono de bandeja | ✅ Activo | Se sondea cada frame con `Tray::poll()` |
| **Windows Service 24/7** | ❌ Esqueleto | `src/bin/rootcause-service.rs` documenta el diseño (named pipe `\\.\pipe\rootcause`, bucle capture→store→notify) pero no lo implementa |

Sin la aplicación abierta **no hay observación**. Es el límite arquitectónico más
importante de cara a la versión 2.0.

## 15. Diagrama de despliegue

```mermaid
flowchart TB
    subgraph DEV["Máquina del desarrollador"]
        SRC["Código fuente<br/>git"]
        CARGO["cargo build"]
    end

    subgraph GH["GitHub"]
        REPO["Repositorio<br/>rama master"]
        CI["ci.yml<br/>windows-latest<br/>fmt · clippy · test · build"]
        REL["release-windows.yml<br/>disparo por tag v*"]
        PAGES["deploy-landing.yml<br/>ubuntu-latest"]
        ASSETS["GitHub Release<br/>6 artefactos + SHA256SUMS"]
        SITE["GitHub Pages<br/>landing"]
    end

    subgraph USER["Equipo Windows del usuario"]
        EXE["rootcause.exe"]
        DATA["%LOCALAPPDATA%\\RootCauseInspector<br/>db · config · estado · reportes"]
        DOCS["Documentos\\RootCause\\traces"]
        WINOS["Windows<br/>PowerShell · netstat · WPR"]
    end

    SRC --> CARGO
    SRC -->|push| REPO
    REPO --> CI
    REPO -->|tag vX.Y.Z| REL
    REPO -->|cambios en landing/| PAGES
    REL --> ASSETS
    PAGES --> SITE
    ASSETS -->|descarga| EXE
    CARGO -->|build local| EXE
    EXE --> DATA
    EXE --> DOCS
    EXE --> WINOS
```

**Explicación textual.** Hay tres caminos de despliegue independientes. El desarrollador
puede compilar localmente y ejecutar. Un push a `master` dispara la validación completa en
CI. Un tag `vX.Y.Z` dispara el pipeline de release, que compila las dos ediciones, genera
el instalador, el módulo PowerShell y la extensión de VS Code, calcula los hashes y
publica el GitHub Release. La landing se despliega por separado y solo cuando cambian
archivos bajo `landing/`. En el equipo del usuario no hay servidor ni servicio: un
ejecutable que escribe en dos carpetas de usuario y conversa con utilidades del sistema.

## 16. Diagrama entidad-relación

```mermaid
erDiagram
    SNAPSHOTS {
        INTEGER id PK
        TEXT collected_at
        REAL cpu_usage
        REAL memory_used_gb
        REAL memory_total_gb
        REAL temp_total_mb
        REAL network_rx_mb_delta
        REAL network_tx_mb_delta
        REAL io_read_mb_delta
        REAL io_write_mb_delta
        TEXT dominant_process
        TEXT alerts_json
        TEXT created_at
    }
    INCIDENTS {
        INTEGER id PK
        TEXT incident_id
        TEXT fingerprint
        TEXT collected_at
        TEXT severity
        TEXT kind
        TEXT title
        TEXT summary
        TEXT payload_json
        TEXT created_at
    }
    AUDIT_LOG {
        INTEGER id PK
        TEXT occurred_at
        TEXT action
        TEXT target
        INTEGER success
        TEXT detail
        TEXT created_at
    }
    PERSISTENCE_BASELINE {
        TEXT entry_key PK
        TEXT entry_kind
        TEXT location
        TEXT name
        TEXT command
        TEXT target_path
        TEXT first_seen
    }
    BASELINE {
        TEXT surface PK
        TEXT entry_key PK
        TEXT value
        TEXT label
        TEXT detail
        TEXT first_seen
    }
```

**Explicación textual — y una advertencia importante.** El diagrama muestra cinco tablas
**sin ninguna relación declarada entre ellas**: no hay claves foráneas en el esquema.
No es un olvido del diagrama, es el diseño real. Cada tabla es un registro cronológico
independiente, y la correlación se hace por marca de tiempo en el momento de leer, no por
integridad referencial en el momento de escribir. Ver
[07 · Base de datos](07-database.md#7-relaciones-e-integridad) para las consecuencias.

## 17. Diagrama de flujo de una decisión de severidad

```mermaid
flowchart TD
    START["Proceso observado"] --> SCORE["classify_process()<br/>acumula score"]
    SCORE --> C1{"CPU ≥ crítico?"}
    C1 -->|sí| P1["+35"]
    C1 -->|no| C1b{"CPU ≥ warning?"}
    C1b -->|sí| P1b["+18"]
    P1 --> C2
    P1b --> C2
    C1b -->|no| C2{"RAM ≥ crítico?"}
    C2 -->|sí| P2["+28"]
    C2 -->|no| C3
    P2 --> C3{"Escritura ≥ crítico?"}
    C3 -->|sí| P3["+40"]
    C3 -->|no| C4
    P3 --> C4{"Ruta en TEMP?"}
    C4 -->|sí| P4["+24"]
    C4 -->|no| C5
    P4 --> C5{"Nombre de instalador?"}
    C5 -->|sí| P5["+12"]
    C5 -->|no| FIN
    P5 --> FIN["score final"]
    FIN --> SEV{"Rango"}
    SEV -->|0–24| H["Healthy"]
    SEV -->|25–54| W["Warning"]
    SEV -->|55+| CR["Critical"]
```

**Explicación textual.** La severidad de un proceso **no** depende de una sola métrica:
es la suma de penalizaciones independientes. Un proceso puede ser crítico sin superar
ningún umbral individual crítico —por ejemplo, CPU sostenido (+18), memoria alta (+14),
escritura perceptible (+20) y ruta temporal (+24) suman 76 y cruzan el umbral—. Ese es
exactamente el punto: el sistema busca **acumulación de indicios**, no un disparador
único. Los umbrales concretos son configurables; los pesos, no. Valores exactos en
[06 · Explicación profunda](06-deep-code-explanation.md#4-rulesrs).

---

[← 02 · Instalación](02-installation-and-execution.md) · [Índice](README.md) · [Siguiente: 04 · Mapa del código →](04-code-map.md)
