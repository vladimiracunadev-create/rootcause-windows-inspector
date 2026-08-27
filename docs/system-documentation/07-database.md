# 07 · Base de datos

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

## 1. Motor y ubicación

| Aspecto | Valor |
|---|---|
| **Motor** | SQLite |
| **Driver** | `rusqlite` 0.31 con feature `bundled` |
| **Modo** | Incrustado, archivo local, sin servidor |
| **Archivo** | `%LOCALAPPDATA%\RootCauseInspector\rootcause-history.db` |
| **Creación** | Automática e idempotente en `PersistenceStore::new` |
| **Migraciones** | No existen. Ver [§8](#8-migraciones-y-evolución-del-esquema) |
| **Usuarios concurrentes** | Uno (el usuario local) |
| **Autenticación** | Ninguna. La protege el sistema de archivos de Windows |

La feature `bundled` significa que **SQLite se compila desde fuente dentro del binario**.
Consecuencias: no hace falta instalar SQLite, no hay dependencia de DLL externa, y la
versión de SQLite queda fijada por `Cargo.lock` (auditable). El coste es un primer build
más lento y ~1 MB de binario, cifra que el propio `docs/PLAN_MAESTRO.md` menciona al
plantear la decisión pendiente SQLite vs JSON.

## 2. Forma de conexión

```rust
let connection = Connection::open(&self.db_path)?;
```

**Cada método de `PersistenceStore` abre su propia conexión.** No hay pool, ni conexión
persistente, ni `Mutex`. Es una decisión válida para un archivo local de un solo usuario:
elimina toda clase de problemas de estado compartido a cambio de un coste de apertura
despreciable a esta escala. Un ciclo de captura completo realiza unas 6 aperturas.

**Configuración de conexión**: ninguna. No se ajustan `PRAGMA journal_mode`,
`synchronous`, `foreign_keys` ni `busy_timeout`. Se usan los valores por defecto de SQLite,
lo que implica journal en modo `DELETE` (no WAL) y claves foráneas **desactivadas** — algo
que en este esquema da igual, porque no hay ninguna declarada.

## 3. Diagrama entidad-relación

```mermaid
erDiagram
    SNAPSHOTS {
        INTEGER id PK "AUTOINCREMENT"
        TEXT collected_at "RFC 3339 UTC"
        REAL cpu_usage "porcentaje"
        REAL memory_used_gb
        REAL memory_total_gb
        REAL temp_total_mb
        REAL network_rx_mb_delta
        REAL network_tx_mb_delta
        REAL io_read_mb_delta
        REAL io_write_mb_delta
        TEXT dominant_process "nombre (pid)"
        TEXT alerts_json "array de Alert"
        TEXT created_at "CURRENT_TIMESTAMP"
    }
    INCIDENTS {
        INTEGER id PK "AUTOINCREMENT"
        TEXT incident_id "UUID lógico, indexado"
        TEXT fingerprint "clave anti-duplicado"
        TEXT collected_at "RFC 3339 UTC"
        TEXT severity "Debug de Severity"
        TEXT kind
        TEXT title
        TEXT summary
        TEXT payload_json "IncidentSummary completo"
        TEXT created_at "CURRENT_TIMESTAMP"
    }
    AUDIT_LOG {
        INTEGER id PK "AUTOINCREMENT"
        TEXT occurred_at "RFC 3339 UTC"
        TEXT action "verbo de la accion"
        TEXT target "PID, IP, servicio, ruta"
        INTEGER success "booleano 0/1"
        TEXT detail
        TEXT created_at "CURRENT_TIMESTAMP"
    }
    PERSISTENCE_BASELINE {
        TEXT entry_key PK "kind US location US name"
        TEXT entry_kind
        TEXT location
        TEXT name
        TEXT command "valor comparado"
        TEXT target_path "nullable"
        TEXT first_seen "CURRENT_TIMESTAMP"
    }
    BASELINE {
        TEXT surface PK "service o network-device"
        TEXT entry_key PK
        TEXT value "valor comparado"
        TEXT label
        TEXT detail
        TEXT first_seen "CURRENT_TIMESTAMP"
    }
```

> **`US`** en el diagrama representa el separador ASCII 0x1F (*Unit Separator*), que el
> código escribe como `\u{1f}`.

### 3.1 Por qué no hay relaciones

El diagrama no muestra ninguna línea entre tablas porque **el esquema no declara ninguna
clave foránea**. No es una omisión del diagrama: es el diseño real, y responde a cinco
naturalezas distintas de dato que no se relacionan entre sí:

| Tabla | Naturaleza |
|---|---|
| `snapshots` | Serie temporal de métricas |
| `incidents` | Registro de hallazgos |
| `audit_log` | Bitácora de acciones humanas |
| `persistence_baseline` | Fotografía de un estado deseado |
| `baseline` | Fotografía de un estado deseado, genérica |

Las dos primeras podrían relacionarse por `collected_at`, pero el código nunca hace ese
`JOIN`: el incidente ya lleva toda su evidencia dentro de `payload_json`. Las de baseline
representan el presente, no una historia, y por eso se reemplazan por completo en lugar de
acumularse.

**Consecuencia para un auditor**: la integridad referencial no está garantizada por el
motor. Nada impide que exista un incidente sin snapshot correspondiente, y de hecho ocurre
—`persist_incident` puede insertar mientras `persist_snapshot` falla, o el recorte de
retención puede eliminar un snapshot antiguo dejando vivo su incidente—.

## 4. Diccionario de datos

### 4.1 Tabla `snapshots`

Serie temporal de métricas globales. Una fila por captura.

| Columna | Tipo | Nulo | Por defecto | Descripción | Origen en el código |
|---|---|:--:|---|---|---|
| `id` | INTEGER | No | AUTOINCREMENT | Clave primaria | SQLite |
| `collected_at` | TEXT | No | — | Instante de la captura, RFC 3339 en UTC | `snapshot.collected_at.to_rfc3339()` |
| `cpu_usage` | REAL | No | — | CPU global, porcentaje | `overview.cpu_usage_percent` |
| `memory_used_gb` | REAL | No | — | Memoria usada, GB | `overview.memory_used_gb` |
| `memory_total_gb` | REAL | No | — | Memoria total, GB | `overview.memory_total_gb` |
| `temp_total_mb` | REAL | No | — | Peso total de temporales, MB | `overview.temp_total_mb` |
| `network_rx_mb_delta` | REAL | No | — | Recepción entre muestreos, MB | `overview.network_rx_mb_delta` |
| `network_tx_mb_delta` | REAL | No | — | Transmisión entre muestreos, MB | `overview.network_tx_mb_delta` |
| `io_read_mb_delta` | REAL | No | — | Lectura agregada entre muestreos, MB | `overview.io_read_mb_delta` |
| `io_write_mb_delta` | REAL | No | — | Escritura agregada entre muestreos, MB | `overview.io_write_mb_delta` |
| `dominant_process` | TEXT | No | — | `"nombre (pid)"` del primer proceso ordenado, o `"Sin datos"` | `snapshot.processes.first()` |
| `alerts_json` | TEXT | No | — | Array JSON de `Alert` serializado | `serde_json::to_string(&snapshot.alerts)` |
| `created_at` | TEXT | No | `CURRENT_TIMESTAMP` | Marca del motor, en hora local de SQLite | SQLite |

> ⚠️ **`collected_at` y `created_at` no son equivalentes.** El primero es UTC en RFC 3339
> generado por la aplicación; el segundo es el `CURRENT_TIMESTAMP` de SQLite en formato
> `YYYY-MM-DD HH:MM:SS`. **Todas las consultas del código usan `collected_at` o `id`;
> `created_at` no se lee nunca.** Es un campo de diagnóstico.

**Índices**: solo el implícito de `id`. Las consultas ordenan por `id DESC` con `LIMIT`, lo
que aprovecha el índice de la clave primaria.

**Retención**: `history_limit`, 1 000 filas por defecto. Ver [§6](#6-retención-y-recorte).

### 4.2 Tabla `incidents`

Registro de hallazgos correlacionados.

| Columna | Tipo | Nulo | Por defecto | Descripción |
|---|---|:--:|---|---|
| `id` | INTEGER | No | AUTOINCREMENT | Clave primaria |
| `incident_id` | TEXT | No | — | Identificador lógico del incidente. **Indexado** |
| `fingerprint` | TEXT | No | — | Huella para descartar repeticiones inmediatas |
| `collected_at` | TEXT | No | — | RFC 3339 UTC |
| `severity` | TEXT | No | — | Representación `Debug` del enum: `Healthy` / `Warning` / `Critical` |
| `kind` | TEXT | No | — | Tipo del incidente |
| `title` | TEXT | No | — | Título legible |
| `summary` | TEXT | No | — | Resumen legible |
| `payload_json` | TEXT | No | — | **`IncidentSummary` completo serializado**, incluidas evidencia, anomalías y consejo de IA |
| `created_at` | TEXT | No | `CURRENT_TIMESTAMP` | Marca del motor |

**Índice**: `idx_incidents_incident_id` sobre `incident_id`, usado por
`load_incident_by_id` (que a su vez usa `update_incident_ai`).

**Nota de diseño**: `severity`, `kind`, `title` y `summary` están **duplicados** — existen
como columnas y también dentro de `payload_json`. Es desnormalización deliberada: permite
filtrar y listar sin deserializar el payload completo. El riesgo teórico de divergencia es
nulo porque ambas se escriben en la misma sentencia `INSERT`.

**Retención**: `incident_limit`, 300 filas por defecto.

### 4.3 Tabla `audit_log`

Bitácora de acciones ejecutadas por el usuario o por el agente.

| Columna | Tipo | Nulo | Por defecto | Descripción |
|---|---|:--:|---|---|
| `id` | INTEGER | No | AUTOINCREMENT | Clave primaria |
| `occurred_at` | TEXT | No | — | RFC 3339 UTC |
| `action` | TEXT | No | — | Verbo. Catálogo en [05 · §7](05-technical-reference.md#7-acciones-auditadas) |
| `target` | TEXT | No | — | Objetivo: PID, IP, nombre de servicio, ruta |
| `success` | INTEGER | No | — | Booleano (0/1). `rusqlite` mapea `bool` a INTEGER |
| `detail` | TEXT | No | — | Descripción del resultado |
| `created_at` | TEXT | No | `CURRENT_TIMESTAMP` | Marca del motor |

**Índices**: ninguno más allá de la clave primaria.

> ⚠️ **`audit_log` no tiene recorte de retención.** Es la única tabla que crece sin límite.
> A efectos prácticos el crecimiento es lento —las acciones son manuales, salvo
> `agent-start`/`agent-stop` que son una por ejecución—, pero es una diferencia de diseño
> que conviene conocer. Ver [15 · Riesgos](15-risks-and-technical-debt.md).

> ⚠️ **No hay ninguna función de lectura de `audit_log` en el código.** `record_audit`
> escribe; nada lee. La auditoría existe para inspección externa (con cualquier cliente
> SQLite), no para consumo desde la aplicación. Ver [15 · Riesgos](15-risks-and-technical-debt.md).

### 4.4 Tabla `persistence_baseline`

Fotografía del "estado bueno conocido" del autoarranque.

| Columna | Tipo | Nulo | Clave | Descripción |
|---|---|:--:|:--:|---|
| `entry_key` | TEXT | No | **PK** | `entry_kind␟location␟name`. **No incluye el comando** |
| `entry_kind` | TEXT | No | | `Registry Run (HKCU)`, `Startup Folder (All Users)`, `Scheduled Task`… |
| `location` | TEXT | No | | Ruta de registro, carpeta o `TaskPath` |
| `name` | TEXT | No | | Nombre del valor, archivo o tarea |
| `command` | TEXT | No | | **El valor que se compara** para detectar modificación |
| `target_path` | TEXT | Sí | | Ejecutable extraído del comando, si se pudo |
| `first_seen` | TEXT | No | | `CURRENT_TIMESTAMP` de la primera siembra |

**Por qué la clave excluye el comando**: si el comando formara parte de la clave, cambiar
el comando de una entrada existente produciría una *eliminación* más un *alta*, en lugar de
una *modificación*. Distinguir esos dos casos es exactamente lo que importa: un binario
secuestrado en una entrada de arranque legítima es más grave que una entrada nueva y menos
grave que una desaparecida.

**Ciclo de vida**: se reemplaza **por completo** (`DELETE` + `INSERT` en transacción) al
sembrar la primera foto o cuando el usuario acepta la baseline. No acumula historia.

### 4.5 Tabla `baseline`

Motor genérico. Misma idea que la anterior, pero para cualquier superficie vigilada.

| Columna | Tipo | Nulo | Clave | Descripción |
|---|---|:--:|:--:|---|
| `surface` | TEXT | No | **PK (1/2)** | Identificador de superficie |
| `entry_key` | TEXT | No | **PK (2/2)** | Clave estable del ítem dentro de la superficie |
| `value` | TEXT | No | | El valor comparado |
| `label` | TEXT | No | | Nombre legible |
| `detail` | TEXT | No | | Contexto empaquetado |
| `first_seen` | TEXT | No | | `CURRENT_TIMESTAMP` |

**Clave primaria compuesta** `(surface, entry_key)`: permite que varias superficies
convivan en la misma tabla sin colisión.

**Superficies en uso en la versión 0.19.0:**

| `surface` | `entry_key` | `value` | `label` | `detail` |
|---|---|---|---|---|
| `service` | Nombre del servicio | `StartMode` + ruta del binario | Nombre para mostrar | Contexto |
| `network-device` | MAC normalizada (o `ip:<IP>`) | **Cadena vacía, a propósito** | Nombre o IP del equipo | `ip␟vendor␟hostname` |

El `value` vacío en `network-device` es una decisión de diseño, no un descuido: garantiza
que un dispositivo **nunca** pueda clasificarse como `Modified`, solo como `Added` o
`Removed`. Sin ella, cada renovación de DHCP produciría una falsa alarma de "cambio". Ver
[06 · §10.3](06-deep-code-explanation.md#103-la-decisión-más-interesante-del-módulo).

## 5. Consultas del sistema

Inventario completo. Todas viven en `src/services/persistence.rs`.

### 5.1 Escritura

| Función | Sentencia | Notas |
|---|---|---|
| `persist_snapshot` | `INSERT INTO snapshots (…) VALUES (?1…?11)` | Seguido de `trim_snapshots` |
| `persist_incident` | `SELECT fingerprint … LIMIT 1` + `INSERT INTO incidents (…)` | La lectura previa es el anti-duplicado |
| `update_incident_ai` | `UPDATE incidents SET payload_json = ?2 WHERE incident_id = ?1` | Precedido de `load_incident_by_id` |
| `record_audit` | `INSERT INTO audit_log (…) VALUES (?1…?5)` | |
| `replace_persistence_baseline` | `DELETE FROM persistence_baseline` + `INSERT OR REPLACE` por ítem | **Transaccional** |
| `replace_baseline` | `DELETE FROM baseline WHERE surface = ?1` + `INSERT OR REPLACE` por ítem | **Transaccional**, solo la superficie indicada |

### 5.2 Lectura

| Función | Sentencia |
|---|---|
| `load_recent` | `SELECT id, collected_at, cpu_usage, memory_used_gb, memory_total_gb, io_write_mb_delta, temp_total_mb, dominant_process, alerts_json FROM snapshots ORDER BY id DESC LIMIT ?1` |
| `load_recent_incidents` | `SELECT payload_json FROM incidents ORDER BY id DESC LIMIT ?1` |
| `latest_incident` | `SELECT payload_json FROM incidents ORDER BY id DESC LIMIT 1` |
| `load_incident_by_id` | `SELECT payload_json FROM incidents WHERE incident_id = ?1 ORDER BY id DESC LIMIT 1` |
| `latest_summary_line` | `SELECT collected_at, cpu_usage, temp_total_mb, dominant_process FROM snapshots ORDER BY id DESC LIMIT 1` |
| `load_persistence_baseline` | `SELECT entry_key, entry_kind, location, name, command, target_path FROM persistence_baseline` |
| `load_baseline` | `SELECT entry_key, value, label, detail FROM baseline WHERE surface = ?1` |

### 5.3 Recorte

```sql
DELETE FROM snapshots WHERE id NOT IN (
    SELECT id FROM snapshots ORDER BY id DESC LIMIT ?1
)
```

Idéntica para `incidents`.

### 5.4 Parámetros vinculados

**Todas las consultas usan parámetros vinculados** (`?1`, `?2`, …) mediante `params![]` o
`query_map`. **No existe una sola sentencia SQL construida por concatenación de cadenas.**
Esto elimina la inyección SQL como vector de ataque. Ver
[11 · Seguridad](11-security.md#8-riesgos-de-inyección).

## 6. Retención y recorte

| Tabla | Límite | Origen del límite | Cuándo se aplica |
|---|---|---|---|
| `snapshots` | 1 000 filas | `collection.history_limit` | En cada `persist_snapshot` |
| `incidents` | 300 filas | `collection.incident_limit` | En cada `persist_incident` que inserta |
| `audit_log` | **Sin límite** | — | Nunca |
| `persistence_baseline` | Tamaño del estado actual | — | Reemplazo completo |
| `baseline` | Tamaño del estado actual por superficie | — | Reemplazo por superficie |

**Estimación de tamaño.** `INFERENCIA` a partir del ancho de las columnas y del contenido
típico: con los límites por defecto, `snapshots` ronda entre 0,5 y 2 MB (dominado por
`alerts_json`), e `incidents` entre 1 y 5 MB (dominado por `payload_json`, que puede
incluir eventos de anomalía completos). La base total se mantiene en el orden de unos pocos
megabytes. `REQUIERE VALIDACIÓN` con datos reales.

**Consideración de rendimiento del recorte.** El `DELETE … NOT IN (SELECT … LIMIT)` se
evalúa en cada inserción. Con 1 000 filas el coste es irrelevante. Si alguien subiera
`history_limit` a un valor muy alto, el recorte pasaría a ser el coste dominante de cada
captura. **Riesgo de configuración**, no de código.

## 7. Relaciones e integridad

| Mecanismo | Presente | Comentario |
|---|:--:|---|
| Claves primarias | ✅ | Todas las tablas |
| Clave primaria compuesta | ✅ | `baseline(surface, entry_key)` |
| Claves foráneas | ❌ | Ninguna declarada |
| Restricciones `NOT NULL` | ✅ | Todas las columnas salvo `persistence_baseline.target_path` |
| Restricciones `CHECK` | ❌ | Ninguna |
| Restricciones `UNIQUE` | ➖ | Solo las implícitas de las claves primarias |
| Índices secundarios | ✅ | Uno: `idx_incidents_incident_id` |
| Transacciones | ✅ | Solo en los dos `replace_*_baseline` |
| Disparadores (triggers) | ❌ | Ninguno |
| Vistas | ❌ | Ninguna |
| Procedimientos almacenados | ❌ | SQLite no los soporta |
| Funciones definidas por el usuario | ❌ | Ninguna |

### 7.1 Ausencia de transacciones en el ciclo de captura

`persist_snapshot` y `persist_incident` se ejecutan como sentencias independientes, sin
transacción que las agrupe. Si el proceso muere entre ambas, puede quedar un incidente sin
su snapshot o al revés.

**Impacto real: bajo.** Los datos son observacionales, no contables: una fila faltante en
una serie temporal de 1 000 muestras no invalida nada, y el incidente lleva su evidencia
dentro. **Impacto documental: relevante** para un auditor que espere garantías ACID de
extremo a extremo. Registrado en [15 · Riesgos](15-risks-and-technical-debt.md).

## 8. Migraciones y evolución del esquema

**No hay sistema de migraciones.** El esquema se garantiza con un único lote idempotente:

```sql
CREATE TABLE IF NOT EXISTS snapshots (…);
CREATE TABLE IF NOT EXISTS incidents (…);
CREATE INDEX IF NOT EXISTS idx_incidents_incident_id ON incidents(incident_id);
CREATE TABLE IF NOT EXISTS audit_log (…);
CREATE TABLE IF NOT EXISTS persistence_baseline (…);
CREATE TABLE IF NOT EXISTS baseline (…);
```

**Qué funciona con este enfoque**: añadir una tabla o un índice nuevos. Una base existente
los adquiere en el siguiente arranque sin intervención. Así llegaron `persistence_baseline`
(v0.12) y `baseline` (v0.13).

**Qué NO funciona**: añadir, renombrar, cambiar de tipo o eliminar una **columna** de una
tabla existente. `CREATE TABLE IF NOT EXISTS` no toca una tabla que ya existe, así que la
base antigua se quedaría sin la columna nueva y toda consulta que la mencione fallaría en
tiempo de ejecución.

**Mitigación actual, y por qué ha bastado**: el esquema está diseñado para no necesitar
cambios de columna. La información variable viaja dentro de `payload_json` y
`alerts_json`, que son texto libre. Añadir un campo a `IncidentSummary` **no requiere tocar
el esquema** — el nuevo campo simplemente aparece dentro del JSON, y los incidentes
antiguos lo reciben por `#[serde(default)]` al deserializarse.

**Si algún día hace falta cambiar una columna**, el camino mínimo es leer
`PRAGMA user_version`, aplicar los `ALTER TABLE` que correspondan y actualizar la versión.
Hoy `user_version` no se usa. Recomendación registrada en
[15 · Riesgos](15-risks-and-technical-debt.md).

## 9. Respaldo y recuperación

### 9.1 Lo que existe

`export_history_backup` escribe las últimas `limit` filas de `snapshots`, serializadas como
JSON legible, en `rootcause-history-backup.json`, junto a la base de datos.

```rust
let backup_path = self.db_path.parent().unwrap_or(Path::new("."))
    .join("rootcause-history-backup.json");
```

**Alcance y límites de este respaldo**:

| Aspecto | Estado |
|---|---|
| Cubre `snapshots` | ✅ Parcialmente: solo las columnas que expone `SnapshotRow` |
| Cubre `incidents` | ❌ |
| Cubre `audit_log` | ❌ |
| Cubre las baselines | ❌ |
| Ubicación | Junto a la base de datos — **el mismo fallo de disco pierde ambos** |
| Restauración automática | ❌ **No existe ninguna función que lea este archivo** |

Es un respaldo **de consulta**, no de restauración: sirve para inspeccionar el historial
fuera de la aplicación, no para recuperar el estado. Registrado en
[15 · Riesgos](15-risks-and-technical-debt.md).

### 9.2 Respaldo completo manual

Recomendado para un entorno donde la evidencia importe. Con la aplicación cerrada:

```powershell
Copy-Item "$env:LOCALAPPDATA\RootCauseInspector\rootcause-history.db" "D:\backup\rootcause-$(Get-Date -Format yyyyMMdd).db"
```

Copiar el archivo completo preserva **las cinco tablas**, incluidas las baselines y la
auditoría.

### 9.3 Recuperación

| Escenario | Procedimiento | Efecto |
|---|---|---|
| Base corrupta o ilegible | Borrar `rootcause-history.db` | Se recrea vacía. **Se pierden historial, incidentes, auditoría y las tres baselines** |
| Restaurar desde copia | Cerrar la aplicación, sustituir el archivo | Estado completo del momento de la copia |
| Inspección sin la aplicación | Abrir con cualquier cliente SQLite | Solo lectura recomendada |

> ⚠️ **La consecuencia menos evidente de borrar la base**: al perder las baselines, la
> siguiente ejecución las siembra de nuevo **en silencio**. Si en ese momento el equipo ya
> estaba comprometido, el estado comprometido pasa a ser el "estado bueno conocido" y los
> cambios previos dejan de reportarse para siempre. Borrar la base es una operación
> forense significativa, no solo una limpieza de espacio.

## 10. Datos sensibles almacenados

Inventario para evaluación de privacidad. **Todo permanece en el equipo local**; nada se
transmite salvo el envío explícito y opt-in al proveedor de IA.

| Dato | Dónde | Sensibilidad | Comentario |
|---|---|---|---|
| Nombres y PID de procesos | `snapshots.dominant_process`, `incidents.payload_json` | Media | Revelan qué software usa la persona |
| Rutas de ejecutables | `payload_json`, `persistence_baseline.target_path` | Media | Pueden incluir el nombre de usuario en la ruta |
| Líneas de comandos | `payload_json` (dentro de la evidencia) | **Alta** | Pueden contener credenciales pasadas por argumento |
| Direcciones IP remotas | `payload_json` | Media | Con qué servicios se comunica el equipo |
| Direcciones MAC y hostnames de la red local | `baseline` (superficie `network-device`) | Media | Inventario de la red doméstica o de oficina |
| Nombres de tareas y entradas de arranque | `persistence_baseline` | Baja | |
| Mensajes de eventos de Windows | `payload_json` si forman parte de la evidencia | Media | |
| Acciones del usuario | `audit_log` | Baja | Qué hizo y cuándo |
| **Credenciales, tokens o claves** | — | — | ❌ **Ninguna.** La clave de IA vive solo en una variable de entorno |

**La fila de mayor riesgo es la de líneas de comandos.** Un proceso lanzado con una
contraseña como argumento —una mala práctica frecuente en scripts— deja esa contraseña
capturada en la evidencia del incidente. Es inherente a la captura forense y no es un
defecto del producto, pero debe constar. Ver
[11 · Seguridad](11-security.md#11-protección-de-datos-personales).

## 11. Relación tabla ↔ módulo

| Tabla | Escribe | Lee | Modelo asociado | Se muestra en |
|---|---|---|---|---|
| `snapshots` | `persist_snapshot` ← `collect_snapshot` | `load_recent`, `latest_summary_line` | `SystemSnapshot` → `SnapshotRow` | Tab Historial, `rootcause history` |
| `incidents` | `persist_incident` ← `collect_snapshot`; `update_incident_ai` ← flujo IA | `load_recent_incidents`, `latest_incident`, `load_incident_by_id` | `IncidentSummary` | Tab Resumen, `rootcause incidents`, reporte |
| `audit_log` | `record_audit` ← acciones y resiliencia | **Nadie** | `AuditRecord` | En ningún sitio |
| `persistence_baseline` | `replace_persistence_baseline` ← siembra y aceptación | `load_persistence_baseline` ← `diff_persistence_baseline` | `PersistenceEntry` | Tab Autostart, `rootcause autostart` |
| `baseline` | `replace_baseline` ← siembra y aceptación | `load_baseline` ← `baseline::diff_surface` | `WatchedItem` | Tab Red, `rootcause services`, `rootcause network` |

## 12. Alternativa evaluada: JSON en lugar de SQLite

`docs/PLAN_MAESTRO.md` §III registra esta decisión como pendiente del autor. Se reproduce
aquí con el estado actual verificado:

| Criterio | SQLite (actual) | JSON |
|---|---|---|
| Tamaño del binario | +~1 MB por `rusqlite` bundled | Ahorra ese ~1 MB |
| Consultas del historial | `ORDER BY … LIMIT` nativo | Cargar todo en memoria y ordenar |
| Comparación A vs B del tab Historial | Trivial | Requiere iterar |
| Integridad ante corte abrupto | ACID por sentencia | Riesgo de archivo truncado |
| Retención | `DELETE … NOT IN` | Reescritura completa del archivo |
| Baselines por superficie | Clave primaria compuesta | Estructura anidada a mano |
| Inspección externa | Cualquier cliente SQLite | Cualquier editor de texto |

**Estado**: decisión abierta, del autor. El análisis del código sugiere que migrar a JSON
implicaría reescribir las cinco tablas y perder las garantías transaccionales de las
baselines, a cambio de ~1 MB de binario. `REQUIERE VALIDACIÓN` — es una decisión de
producto, no técnica.

---

[← 06 · Explicación profunda](06-deep-code-explanation.md) · [Índice](README.md) · [Siguiente: 08 · Flujo de datos →](08-data-flow.md)
