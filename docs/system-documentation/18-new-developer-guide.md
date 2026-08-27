# 18 · Guía para un nuevo desarrollador

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

Bienvenida. Esta guía asume que sabes programar pero **no** que conozcas Rust, Windows a
bajo nivel ni este proyecto. Está pensada para llevarte de cero a tu primera contribución
útil.

---

## 1. Los cinco minutos iniciales

Si solo lees un párrafo, que sea este:

> RootCause captura el estado del equipo cada 5 segundos, **compara el presente contra una
> fotografía guardada del pasado**, y explica lo que cambió con evidencia. Todo el flujo
> pasa por una sola función: `InspectorService::collect_snapshot`. Si entiendes esa función,
> entiendes el sistema.

Tres frases más que ahorran confusión:

1. **Hay dos ediciones del mismo código.** Con `--no-default-features` desaparece la
   interfaz gráfica. Todo lo relacionado con `egui` va tras `#[cfg(feature = "gui")]`.
2. **Casi nada se lee directamente de Windows.** Se ejecutan scripts de PowerShell y se
   parsea su JSON. Todo eso vive en `src/services/windows.rs`.
3. **El producto habla de indicios, no de veredictos.** Esa honestidad está en el código:
   varios modelos tienen un campo `limitations` donde el propio sistema declara lo que no
   pudo medir. No lo quites.

## 2. Qué leer primero

Itinerario en cuatro días. No intentes leerlo todo el primer día.

### Día 1 — Entender el producto (sin tocar código)

| Orden | Documento | Tiempo | Qué te llevas |
|---|---|---|---|
| 1 | [01 · Descripción general](01-system-overview.md) — incluida la sección final "para una persona no técnica" | 30 min | Qué problema resuelve y para quién |
| 2 | `README.md` de la raíz | 20 min | El producto desde la perspectiva del usuario |
| 3 | [16 · Glosario](16-glossary.md) | 20 min | Vocabulario: baseline, indicio, delta, correlación |
| 4 | `docs/DETECCION_AMENAZAS.md` | 20 min | Mapa honesto amenaza → detección |

**Al terminar el día 1** deberías poder explicarle a alguien qué hace RootCause y, sobre
todo, **qué no hace**.

### Día 2 — Entender la arquitectura

| Orden | Documento | Tiempo |
|---|---|---|
| 1 | [03 · Arquitectura](03-architecture.md) — especialmente los diagramas 2, 4 y 8 | 45 min |
| 2 | [04 · Mapa del código](04-code-map.md) — al menos las secciones 3 y 5 | 30 min |
| 3 | [08 · Flujo de datos](08-data-flow.md) — sección 11, el ejemplo trazado | 20 min |

### Día 3 — Entender el código

| Orden | Qué | Tiempo |
|---|---|---|
| 1 | `src/models.rs` completo — es el contrato del sistema | 40 min |
| 2 | [06 · §3](06-deep-code-explanation.md#3-inspectorrs--el-ciclo-de-captura) y después `collect_snapshot` con el documento al lado | 60 min |
| 3 | `src/services/rules.rs` — `classify_process` completa | 30 min |
| 4 | `src/services/baseline.rs` completo — son 137 líneas y es el corazón forense | 20 min |

**Al terminar el día 3** deberías poder trazar el camino de un dato desde `sysinfo` hasta
la pantalla.

### Día 4 — Entorno y primera ejecución

| Orden | Qué |
|---|---|
| 1 | [02 · Instalación y ejecución](02-installation-and-execution.md) |
| 2 | Preparar el entorno (§3 de esta guía) |
| 3 | `cargo build --release` y ejecutar |
| 4 | Recorrer las 12 secciones de la interfaz con el código al lado |
| 5 | Probar `rootcause --help` y unos cuantos comandos |

## 3. Preparar el entorno

### 3.1 Requisitos

| Herramienta | Obligatoria | Nota |
|---|:--:|---|
| Windows 10/11, 64-bit | ✅ | El producto no tiene sentido fuera de Windows |
| Rust `stable` | ✅ | `rustup update stable` |
| Visual Studio Build Tools con *Desktop development with C++* | ✅ | Aporta el enlazador MSVC |
| Node.js 20 | ❌ | Solo para la extensión de VS Code |
| Inno Setup | ❌ | Solo para el instalador |
| Windows Performance Toolkit | ❌ | Solo para probar el modo de precisión |
| Python 3 con `markdown` y `xhtml2pdf` | ❌ | Solo para regenerar los PDF de esta documentación |

### 3.2 Verificación en un comando

```powershell
.\scripts\verify-environment.ps1
```

Comprueba las 12 herramientas y marca cuáles faltan.

### 3.3 ⚠️ La trampa que te va a pasar

**No ejecutes `cargo` desde bash o MSYS2.** Resuelve un `link.exe` equivocado y el enlazado
falla con un error confuso. Usa PowerShell.

Los dos scripts de la raíz existen exactamente por eso:

```powershell
powershell.exe -ExecutionPolicy Bypass -File run_fmt.ps1
```

```powershell
powershell.exe -ExecutionPolicy Bypass -File run_check.ps1
```

⚠️ **Ambos contienen rutas absolutas de la máquina del autor.** Tendrás que editar su
primera línea con las tuyas. Es un problema conocido (hallazgo R-16 en
[15 · Riesgos](15-risks-and-technical-debt.md)) — si lo arreglas de forma portable, es una
contribución bienvenida.

### 3.4 Primera compilación

```powershell
cargo build --release
```

Tardará bastante: `rusqlite` compila SQLite desde C y el perfil de release usa optimización
entre unidades. Es normal. Las siguientes van mucho más rápido.

Para iterar, usa la compilación de depuración:

```powershell
cargo run
```

### 3.5 Antes de cada commit

```powershell
.\scripts\ci-local.ps1
```

Replica el proceso de integración continua. Si pasa en local, pasa en el servidor.

## 4. Cómo está organizado el repositorio

```text
src/
├── main.rs          Punto de entrada. Decide GUI o consola
├── models.rs        31 tipos compartidos. EMPIEZA POR AQUÍ
├── config.rs        Configuración con valores por defecto tolerantes
├── i18n.rs          Traducción ES/EN
├── meta.rs          Constantes del producto
├── cli.rs           17 comandos de consola
├── app.rs           TODA la interfaz gráfica (6 998 líneas)
├── bin/
│   └── rootcause-service.rs   Esqueleto no implementado
└── services/
    ├── inspector.rs   EL ORQUESTADOR. El segundo sitio por el que empezar
    ├── rules.rs       Clasificación, alertas e incidentes
    ├── anomaly.rs     Heurísticas con memoria entre muestras
    ├── baseline.rs    Motor genérico de detección de cambios
    ├── persistence.rs Todo el SQL
    ├── windows.rs     Toda la integración con el sistema
    ├── network.rs     Parseo de conexiones
    ├── netscan.rs     Red local
    ├── temp_scan.rs   Carpetas temporales
    ├── etl.rs         Resumen de trazas
    ├── resilience.rs  Salud del propio agente
    ├── report.rs      Reporte forense
    ├── docker.rs      Espacio de Docker
    ├── ai.rs          Adaptador opcional
    └── tray.rs        Icono de bandeja
```

### 4.1 La regla de capas

```text
Presentación (app.rs, cli.rs)
        ↓  solo habla con
Orquestación (inspector.rs)
        ↓  usa
Dominio (rules, anomaly, baseline, resilience)  +  Recolección (windows, network, ...)
        ↓  persiste en
persistence.rs → SQLite
```

**La presentación nunca invoca Windows ni SQLite directamente.** Si te ves tentado de
llamar a `windows::` desde `app.rs`, para y pregúntate si no debería ser un método de
`InspectorService`.

## 5. Seguir un flujo completo

El mejor ejercicio de incorporación. Sigue el dato "un proceso escribe mucho en disco"
desde el origen hasta la pantalla:

| # | Archivo | Qué buscar |
|---|---|---|
| 1 | `services/inspector.rs` | En `collect_snapshot`, el bucle `for process in self.system.processes().values()` |
| 2 | Ídem | El cálculo del delta con `saturating_sub`. **Entiende por qué es `saturating`** |
| 3 | `services/rules.rs` | `classify_process` — cómo `write_delta_mb` suma al score |
| 4 | `services/anomaly.rs` | En `analyze`, el bloque `aggressive_write_streak` |
| 5 | Ídem | `build_process_event` con `kind: "aggressive-disk-write"` |
| 6 | `services/rules.rs` | `build_alerts` — cómo la anomalía se convierte en alerta y fija el veredicto |
| 7 | `services/rules.rs` | `derive_incident` |
| 8 | `services/persistence.rs` | `persist_incident` y su anti-duplicado |
| 9 | `app.rs` | `draw_tab_processes` — cómo se dibuja la fila |

Hazlo con [06 · Explicación profunda](06-deep-code-explanation.md) abierto al lado.

## 6. Dónde añadir cosas nuevas

| Quiero añadir… | Dónde | Cómo |
|---|---|---|
| **Una superficie vigilada nueva** (archivo `hosts`, claves de registro, extensiones del navegador) | `windows.rs` + `inspector.rs` | 1) Función que devuelva `Vec<WatchedItem>`. 2) Una constante `SurfaceSpec`. 3) Dos líneas en `collect_snapshot`. **El motor de diff no se toca** |
| Una señal de anomalía | `anomaly.rs` | Sigue el patrón de las 11 existentes en `analyze`, usando `build_process_event` |
| Un umbral configurable | `config.rs` | Campo + `#[serde(default = "...")]` + función `default_*`. **Nunca sin `default`** |
| Un comando de consola | `cli.rs` | Una rama en el `match` de `run()` + una función `cmd_*` + una línea en `print_help` |
| Una sección de la interfaz | `app.rs` | Variante en `Tab`, entrada en `Tab::ALL`, función `draw_tab_*` |
| Una acción sobre el sistema | `windows.rs` + `inspector.rs` | La ejecución en `windows.rs` **con validación de entrada**; la política y la auditoría en `inspector.rs` |
| Un campo a un modelo | `models.rs` | Con `#[serde(default)]` si puede faltar. **No requiere migración de base de datos** |
| Una columna a una tabla SQL | `persistence.rs` | ⚠️ **Para. No hay mecanismo de migración.** Lee [15 · R-13](15-risks-and-technical-debt.md) antes |

### 6.1 Ejemplo completo: añadir la vigilancia del archivo `hosts`

Es la mejor demostración de por qué el motor genérico paga. Serían tres pasos:

**Paso 1** — en `windows.rs`, una función que lea el archivo y devuelva un `WatchedItem`
por entrada, con `key` = la línea normalizada y `value` = la IP de destino.

**Paso 2** — en `inspector.rs`, una constante junto a `SERVICE_SURFACE`:

```rust
const HOSTS_SURFACE: SurfaceSpec = SurfaceSpec {
    id: "hosts",
    title_added: "Entrada nueva en el archivo hosts",
    title_modified: "Entrada de hosts modificada",
    title_removed: "Entrada de hosts eliminada",
    summary_noun: "La entrada de hosts",
};
```

**Paso 3** — en `collect_snapshot`, junto a los otros diffs, obtener los ítems y llamar a
`baseline::diff_surface` + `baseline::surface_change_event`.

**Eso es todo.** Ni una línea del algoritmo de detección de cambios. La persistencia, la
clasificación NUEVA/MODIFICADA/ELIMINADA, los ítems sintéticos de los eliminados y la
siembra silenciosa de la primera foto vienen gratis.

## 7. Cómo crear pruebas

### 7.1 Convención del proyecto

Bloque `#[cfg(test)] mod tests` al final del **mismo archivo**. No hay directorio `tests/`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombre_descriptivo_en_espanol() {
        // preparar
        let entrada = ...;
        // ejecutar
        let resultado = funcion(entrada);
        // comprobar
        assert_eq!(resultado, esperado);
    }
}
```

**Nombres en español, descriptivos y en tiempo presente** — es la convención de las 26
pruebas existentes: `proceso_temporal_con_escritura_fuerte_es_critico`,
`json_invalido_no_paniquea`, `dispositivo_nuevo_genera_evento_y_removido_no`.

### 7.2 Regla de oro: si toca estado global, restáuralo

`src/i18n.rs` lo hace bien y merece imitarse:

```rust
set_lang(Lang::En);
assert_eq!(tr("Resumen", "Overview"), "Overview");
set_lang(Lang::Es);   // ← restaurar: las pruebas corren en paralelo
```

### 7.3 Ejecutar

```powershell
cargo test --all-targets --all-features -- --nocapture
```

```powershell
cargo test netscan
```

### 7.4 Dónde faltan pruebas (buenas primeras contribuciones)

Ver [12 · §5](12-testing-and-quality.md#5-huecos-de-cobertura-priorizados). Las cuatro de
prioridad crítica son de dificultad baja y **no requieren dependencias nuevas**.

## 8. Partes que requieren cuidado especial

### 8.1 🔴 `temp_scan::clean_user_temp` — borra archivos del usuario

Es la única función del proyecto que destruye datos. Tiene tres guardas acumulativas: solo
`%TEMP%` del usuario, solo entradas de más de 24 h, y **si no puede leer la fecha de
modificación, salta la entrada en lugar de borrarla**.

**No toques ninguna de las tres.** Si cambias algo aquí, escribe una prueba primero.

### 8.2 🔴 Construcción de scripts de PowerShell

Cualquier interpolación en un script es un vector de inyección de comandos.

| Regla | Detalle |
|---|---|
| Escapar comillas simples como `''`, **nunca** como `\'` | En PowerShell, la barra invertida no escapa dentro de comillas simples. Ver el hallazgo R-01 |
| Validar con lista blanca de caracteres | Como hace `is_valid_firewall_ip` |
| Preferir argumentos de proceso a interpolación | `Command::args([...])` no tiene este problema |
| Nunca interpolar texto que venga del sistema | Nombres de proceso, rutas, mensajes de eventos: **todos son controlables por un adversario** |

### 8.3 🟠 `baseline.rs` y los diffs de línea base

Es el corazón forense. Dos invariantes que no puedes romper:

1. **La primera foto se siembra en silencio** y devuelve `false`. Si esto se rompe, la
   primera ejecución genera una avalancha de alertas y el usuario desactiva el producto.
2. **Los ítems `Removed` nunca se siembran** en la baseline. Si esto se rompe, aceptar la
   baseline reintroduce ítems que ya no existen y se genera un bucle infinito de falsa
   alarma.

### 8.4 🟠 El orden dentro de `collect_snapshot`

No es arbitrario:

- El heartbeat va **primero**, para que exista evidencia de vida aunque la captura falle.
- Los diffs de línea base van **antes** de construir las alertas, para que los cambios
  compitan por prioridad con las señales heurísticas.
- La reordenación por severidad va **después** de añadir los cambios, para que uno grave no
  quede fuera del recorte.

### 8.5 🟡 El estado en memoria debe purgarse

Cuatro mapas crecen con cada captura y los cuatro se purgan. Si añades un quinto, púrgalo
también: `process_baselines` en `inspector.rs` y los tres de `AnomalyTracker`.

### 8.6 🟡 `app.rs` y el préstamo de estado

Las funciones de dibujo no pueden mutar `RootCauseApp` mientras se les presta parte de su
estado. El patrón del proyecto es pasar *callbacks* o devolver una intención:

```rust
fn draw_tab_processes<F: FnMut(u32), G: FnMut(Option<Severity>)>(…)
```

Si el compilador te pelea con préstamos en la interfaz, casi siempre la respuesta es esta.

## 9. Convenciones que debes respetar

| Ámbito | Convención |
|---|---|
| Formato | `cargo fmt` obligatorio. `max_width = 100`, edición 2024 |
| Análisis estático | `clippy` con `-D warnings`. **Cero advertencias.** Evita `#[allow]` sin comentario que lo justifique |
| Idioma del código | Identificadores en inglés |
| Idioma de comentarios y mensajes | **Español** |
| Nombres de pruebas | Español, descriptivos |
| Documentación de módulo | `//!` al inicio de **cada** archivo, explicando el porqué |
| Documentación de elementos públicos | `///` en tipos y funciones públicas |
| Comentarios | **Explican decisiones, no sintaxis.** Si el comentario repite el código, sobra |
| Errores | `Result` con `anyhow` y `.context(...)`; absorber con valor por defecto en recolección; error visible como `Alert` cuando afecta al usuario |
| Desbordamiento | `saturating_add` / `saturating_sub` en acumuladores |
| Configuración | Todo campo nuevo con `#[serde(default)]` |
| Mensajes de commit | Español, con `Co-Authored-By` cuando aplique |
| Documentación del producto | Si tu cambio es visible para el usuario, actualiza el `README.md`, la landing y esta documentación |

### 9.1 El estándar de comentarios de este proyecto

Mira este ejemplo real de `src/services/netscan.rs` y toma la medida:

```rust
/// El `value` es constante a propósito: un cambio de IP por DHCP es normal y NO
/// debe marcarse como cambio; lo que importa es que aparezca (o desaparezca)
/// una MAC.
```

Eso es lo que se espera. No `// asigna value` .

## 10. Tareas apropiadas para empezar

Ordenadas de menos a más ambiciosas. Todas son contribuciones reales al proyecto.

### Nivel 1 — Familiarización (1–3 h cada una)

| # | Tarea | Documento de referencia |
|---|---|---|
| 1 | Escribir la prueba de `rules::classify_process` que verifica la acumulación de indicios | [12 · §6](12-testing-and-quality.md#6-un-ejemplo-de-test-propuesto) tiene el código casi entero |
| 2 | Escribir pruebas de `network::classify_connection` para sus tres reglas | [06 · §9.2](06-deep-code-explanation.md#92-classify_connection--tres-reglas-en-orden) |
| 3 | Sincronizar las cuatro referencias de versión desactualizadas | [15 · R-17](15-risks-and-technical-debt.md) |
| 4 | Extraer los pesos de `classify_process` a constantes con nombre | [15 · R-21](15-risks-and-technical-debt.md) |
| 5 | Hacer portables `run_check.ps1` y `run_fmt.ps1` | [15 · R-16](15-risks-and-technical-debt.md) |

### Nivel 2 — Contribución real (1–2 días cada una)

| # | Tarea | Documento |
|---|---|---|
| 6 | **Corregir el escapado de comillas del toast** | [15 · R-01](15-risks-and-technical-debt.md) — es el hallazgo crítico. Alta visibilidad, esfuerzo mínimo |
| 7 | Añadir `cargo audit` al proceso de integración continua | [15 · R-03](15-risks-and-technical-debt.md) |
| 8 | Añadir la compilación de la edición sin interfaz a la integración continua | [12 · §9.2](12-testing-and-quality.md#92-lo-que-la-ci-no-comprueba) |
| 9 | Escribir las pruebas de `persistence.rs` con SQLite en memoria | [12 · §5](12-testing-and-quality.md#5-huecos-de-cobertura-priorizados) |
| 10 | Escribir las pruebas de `baseline::diff_surface` | Ídem |
| 11 | Exponer la auditoría: `rootcause audit [N] [--json]` | [15 · R-08](15-risks-and-technical-debt.md) |

### Nivel 3 — Diseño (varios días)

| # | Tarea | Documento |
|---|---|---|
| 12 | Que un error de base de datos deje de ser un fallo silencioso | [15 · R-02](15-risks-and-technical-debt.md) — el segundo hallazgo crítico |
| 13 | Añadir una superficie vigilada nueva (`hosts` es la candidata natural) | §6.1 de esta guía |
| 14 | Sistema de logs con nivel configurable | [15 · R-04](15-risks-and-technical-debt.md) |
| 15 | Mover la captura a un hilo aparte | [15 · R-11 y R-12](15-risks-and-technical-debt.md) |
| 16 | Dividir `app.rs` en submódulos | [15 · R-06](15-risks-and-technical-debt.md) |

## 11. Flujo de trabajo para un cambio

```mermaid
flowchart TD
    A["Leer el código afectado"] --> B["Escribir la prueba primero<br/>si es lógica pura"]
    B --> C["Implementar"]
    C --> D["run_fmt.ps1"]
    D --> E["ci-local.ps1"]
    E --> F{"¿Verde?"}
    F -->|No| C
    F -->|Sí| G{"¿Visible para el usuario?"}
    G -->|Sí| H["Actualizar README,<br/>landing y esta documentación"]
    G -->|No| I["git commit en español"]
    H --> I
    I --> J["git push"]
    J --> K["Verificar CI en verde"]
```

## 12. Preguntas frecuentes de quien acaba de llegar

**¿Por qué se ejecuta PowerShell en lugar de usar las APIs de Windows directamente?**
Menos dependencias y llegada rápida a datos útiles. El coste es real —cada llamada arranca
un proceso— y está registrado como deuda. Si migras alguna función a la API nativa, hazlo
de una en una y con pruebas.

**¿Por qué no hay un cliente HTTP para la integración de IA?**
Para no arrastrar una pila TLS completa por una función opcional. El coste es que la clave
de API queda visible en la línea de comandos del proceso hijo. Ver
[15 · R-30](15-risks-and-technical-debt.md).

**¿Por qué la traducción no usa un diccionario de claves?**
Está explicado en el propio `src/i18n.rs`: con `tr("Resumen", "Overview")` es imposible que
una clave quede huérfana o mal escrita, y una cadena sin traducir se queda en español sin
estado roto intermedio. Para dos idiomas es un buen intercambio.

**¿Por qué `app.rs` tiene 6 998 líneas?**
Crecimiento orgánico. Está registrado como deuda (R-06) y la división propuesta está en ese
documento. No es una decisión defendida, es una tarea pendiente.

**¿Puedo usar `unwrap()`?**
En pruebas, sí. En código de producción, no: el perfil de release usa `panic = "abort"`, así
que un panic mata el proceso. Usa `Result`, `unwrap_or_default()` o `if let`.

**¿Cómo pruebo algo que necesita Windows?**
Separa el parseo de la ejecución, como hace `netscan.rs`: `windows::network_scan_raw`
ejecuta y `netscan::scan_from_json` parsea. La segunda es una función pura y testeable. **Es
el patrón a replicar.**

**Borré la base de datos y dejaron de aparecer alertas de cambios. ¿Es un fallo?**
No: al perder las líneas base, la siguiente ejecución las siembra de nuevo en silencio. Es
el comportamiento correcto para una instalación nueva y un riesgo conocido para una
existente (R-15).

**¿Dónde están los logs?**
No hay. Es la carencia operativa principal del producto (R-04). Para depurar, usa
`println!` temporalmente o ejecuta desde consola con `cargo run -- status`.

## 13. Contactos y recursos

| Recurso | Ubicación |
|---|---|
| Repositorio | <https://github.com/vladimiracunadev-create/rootcause-windows-inspector> |
| Página del producto | <https://vladimiracunadev-create.github.io/rootcause-windows-inspector/> |
| Plan maestro (leer al iniciar sesión de trabajo) | `docs/PLAN_MAESTRO.md` |
| Índice de documentación de producto | `docs/INDEX.md` |
| Índice de esta documentación | [README](README.md) |
| Política de seguridad | `SECURITY.md` |
| Reportar una vulnerabilidad | **No abrir issue público.** Ver `SECURITY.md` |

## 14. Lista de comprobación de incorporación

```text
☐ Leído 01 · Descripción general, incluida la sección para no técnicos
☐ Leído el README de la raíz
☐ Leído 16 · Glosario — entiendo qué es una "baseline" y qué es un "indicio"
☐ Leído 03 · Arquitectura y sus diagramas
☐ Leído src/models.rs completo
☐ Leído collect_snapshot con 06 · §3 al lado
☐ Entorno verificado con verify-environment.ps1
☐ cargo build --release en verde
☐ La aplicación arranca y he recorrido las 12 secciones
☐ ci-local.ps1 en verde
☐ He trazado un flujo completo (§5 de esta guía)
☐ Entiendo por qué el escapado de PowerShell importa (§8.2)
☐ Entiendo las dos invariantes del motor de baseline (§8.3)
☐ Primera tarea de nivel 1 elegida
```

---

[← 17 · Resumen ejecutivo](17-executive-summary.md) · [Índice](README.md) · [Siguiente: 19 · Matriz de trazabilidad →](19-traceability-matrix.md)
