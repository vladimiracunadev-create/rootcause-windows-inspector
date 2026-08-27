# Documentación del sistema — RootCause Windows Inspector

> Portada e índice navegable de la documentación técnica, funcional, arquitectónica
> y operativa del repositorio.

---

## 1. Identificación

| Campo | Valor |
|---|---|
| **Sistema** | RootCause Windows Inspector |
| **Nombre del paquete** | `rootcause-windows-inspector` (binario: `rootcause`) |
| **Versión analizada** | `0.19.0` (`Cargo.toml`, campo `version`) |
| **Commit analizado** | `14073dcf5b83d70e77ecebb198d8f0dc14449a7b` (rama `master`) |
| **Fecha del análisis** | 2026-08-26 |
| **Lenguaje principal** | Rust (edición 2024) |
| **Plataforma objetivo** | Windows 10 / 11 (64-bit) |
| **Licencia** | Apache License 2.0 |
| **Repositorio** | <https://github.com/vladimiracunadev-create/rootcause-windows-inspector> |

## 2. Descripción breve

RootCause es un **sensor forense de ciberseguridad y diagnóstico para Windows**, escrito
en Rust. Observa de forma agnóstica las distorsiones de recursos del equipo (CPU, memoria,
disco, red, procesos, autoarranque, servicios y equipos vecinos de la red local),
correlaciona esas señales en incidentes y explica la causa probable con evidencia.

No es un antivirus ni un EDR: no elimina malware ni bloquea por firma. Entrega **indicios
con evidencia**, no veredictos.

## 3. Propósito de esta documentación

Permitir que:

1. Un desarrollador nuevo se incorpore al proyecto sin depender de conocimiento tácito.
2. Una persona no técnica entienda qué hace el sistema y para qué sirve.
3. Un desarrollador experimentado consulte detalles de API, modelos y flujos.
4. Un auditor revise arquitectura, persistencia, dependencias, seguridad y deuda técnica.
5. Otro agente de IA use estos documentos como contexto verificable del repositorio.

## 4. Público destinatario por documento

| Documento | Usuario final | Dev nuevo | Dev senior | Auditor | Dirección |
|---|:--:|:--:|:--:|:--:|:--:|
| 01 · Descripción general | ✅ | ✅ | ○ | ○ | ✅ |
| 02 · Instalación y ejecución | ✅ | ✅ | ✅ | ○ | ○ |
| 03 · Arquitectura | ○ | ✅ | ✅ | ✅ | ○ |
| 04 · Mapa del código | ○ | ✅ | ✅ | ✅ | ○ |
| 05 · Referencia técnica | ○ | ○ | ✅ | ✅ | ○ |
| 06 · Explicación profunda | ○ | ✅ | ✅ | ✅ | ○ |
| 07 · Base de datos | ○ | ✅ | ✅ | ✅ | ○ |
| 08 · Flujo de datos | ○ | ✅ | ✅ | ✅ | ○ |
| 09 · APIs e integraciones | ○ | ✅ | ✅ | ✅ | ○ |
| 10 · Configuración | ✅ | ✅ | ✅ | ✅ | ○ |
| 11 · Seguridad | ○ | ○ | ✅ | ✅ | ✅ |
| 12 · Pruebas y calidad | ○ | ✅ | ✅ | ✅ | ○ |
| 13 · Despliegue y operación | ○ | ○ | ✅ | ✅ | ○ |
| 14 · Solución de problemas | ✅ | ✅ | ✅ | ○ | ○ |
| 15 · Riesgos y deuda técnica | ○ | ○ | ✅ | ✅ | ✅ |
| 16 · Glosario | ✅ | ✅ | ○ | ✅ | ✅ |
| 17 · Resumen ejecutivo | ✅ | ○ | ○ | ✅ | ✅ |
| 18 · Guía para nuevo desarrollador | ○ | ✅ | ○ | ○ | ○ |
| 19 · Matriz de trazabilidad | ○ | ✅ | ✅ | ✅ | ○ |

✅ destinatario principal · ○ lectura opcional

## 5. Tabla de contenidos

| # | Documento | Contenido | Estado |
|---|---|---|---|
| — | [README](README.md) | Portada, índice y convenciones | ✅ Completo |
| 01 | [Descripción general del sistema](01-system-overview.md) | Qué es, qué resuelve, casos de uso, explicación no técnica | ✅ Completo |
| 02 | [Instalación y ejecución](02-installation-and-execution.md) | Requisitos, compilación, ejecución, pruebas, errores frecuentes | ✅ Completo |
| 03 | [Arquitectura](03-architecture.md) | Estilo, capas, patrones, diagramas Mermaid | ✅ Completo |
| 04 | [Mapa completo del código](04-code-map.md) | Inventario jerárquico de directorios, módulos y funciones | ✅ Completo |
| 05 | [Referencia técnica](05-technical-reference.md) | Catálogo de funciones, tipos, constantes, comandos y errores | ✅ Completo |
| 06 | [Explicación profunda del código](06-deep-code-explanation.md) | Flujo interno módulo a módulo, decisiones y casos límite | ✅ Completo |
| 07 | [Base de datos](07-database.md) | Esquema SQLite, diccionario de datos, consultas, ERD | ✅ Completo |
| 08 | [Flujo de datos](08-data-flow.md) | Origen, validación, transformación, almacenamiento, consumo | ✅ Completo |
| 09 | [APIs e integraciones](09-apis-and-integrations.md) | CLI, JSON, PowerShell, VS Code, IA externa, utilidades nativas | ✅ Completo |
| 10 | [Configuración](10-configuration.md) | `rootcause-config.json` campo por campo, variables de entorno | ✅ Completo |
| 11 | [Seguridad](11-security.md) | Superficie de ataque, controles presentes y ausentes | ✅ Completo |
| 12 | [Pruebas y calidad](12-testing-and-quality.md) | 26 tests, cobertura observable, huecos priorizados | ✅ Completo |
| 13 | [Despliegue y operación](13-deployment-and-operations.md) | CI/CD, artefactos, release, logs, respaldo y rollback | ✅ Completo |
| 14 | [Solución de problemas](14-troubleshooting.md) | Síntoma → causa → diagnóstico → solución | ✅ Completo |
| 15 | [Riesgos y deuda técnica](15-risks-and-technical-debt.md) | Hallazgos clasificados por severidad e impacto | ✅ Completo |
| 16 | [Glosario](16-glossary.md) | Términos técnicos y de dominio en lenguaje claro | ✅ Completo |
| 17 | [Resumen ejecutivo](17-executive-summary.md) | Presentación del sistema para decisión | ✅ Completo |
| 18 | [Guía para un nuevo desarrollador](18-new-developer-guide.md) | Itinerario de incorporación y primeras tareas | ✅ Completo |
| 19 | [Matriz de trazabilidad](19-traceability-matrix.md) | Funcionalidad → módulo → función → persistencia → prueba | ✅ Completo |

**Recursos adicionales**

- [`assets/`](assets/) — recursos gráficos de esta documentación (actualmente vacío;
  las capturas del producto viven en [`docs/images/`](../images/)).
- [`pdf/`](pdf/) — versión PDF de cada documento, generada por script.

## 6. Cómo generar los PDF

Los Markdown de esta carpeta son la **fuente única**. Los PDF se generan a partir de ellos:

```bash
python scripts/build-docs-pdf.py
```

Detalle de requisitos, opciones y limitaciones conocidas en
[13 · Despliegue y operación → Generación de la documentación en PDF](13-deployment-and-operations.md#8-generación-de-la-documentación-en-pdf).

## 7. Documentación añadida en el propio código

Este análisis también completó la documentación **dentro del código fuente**. Estado antes
y después, medido sobre los 24 archivos `.rs`:

| Métrica | Antes | Después |
|---|---:|---:|
| Archivos con documentación de módulo (`//!`) | 24 / 24 | 24 / 24 |
| Elementos públicos con documentación (`///`) | 160 / 202 (79 %) | **202 / 202 (100 %)** |
| Líneas de código fuente | 17 393 | 17 535 |

Se añadieron **42 bloques `///`** (142 líneas), todos en elementos públicos que no tenían
documentación: los diez structs de configuración, el motor de anomalías, el monitor de
resiliencia, las tres funciones centrales de `rules.rs` y varios accesores.

**No se modificó ni una línea de código existente.** El cambio es puramente aditivo:
`git diff -- src/` muestra 142 inserciones, todas líneas `///`, y cero eliminaciones.
`rustfmt --edition 2024 --check` sobre los nueve archivos afectados devuelve código de
salida `0`, lo que confirma que parsean correctamente y respetan `rustfmt.toml`.

> Las cifras de líneas de este conjunto de documentos reflejan el estado **posterior** a
> esa adición.

## 8. Relación con la documentación previa del repositorio

Este conjunto **no reemplaza** la documentación que ya existía en `docs/`; la
complementa y la referencia. La documentación previa está orientada a producto,
marca, roadmap y operación; esta está orientada a comprensión del sistema y auditoría.

| Ya existía | Este conjunto aporta |
|---|---|
| [`docs/PLAN_MAESTRO.md`](../PLAN_MAESTRO.md) — hoja de ruta y prioridades | Estado verificado del código en el commit analizado |
| [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) — arquitectura resumida | Arquitectura con diagramas, capas y flujos completos (03) |
| [`docs/COMMANDS.md`](../COMMANDS.md) — comandos CLI | Catálogo de comandos con parámetros y códigos de salida (05, 09) |
| [`docs/HEURISTICAS.md`](../HEURISTICAS.md) — heurísticas | Umbrales exactos, scores y kinds verificados en el código (06) |
| [`docs/DETECCION_AMENAZAS.md`](../DETECCION_AMENAZAS.md) — mapa amenaza→detección | Trazabilidad señal → función → persistencia → prueba (19) |
| [`docs/INDEX.md`](../INDEX.md) — índice de docs de producto | Índice de documentación de sistema (este archivo) |

## 9. Convenciones utilizadas

### 9.1 Marcadores de confianza

Toda afirmación de estos documentos está anclada a evidencia del repositorio. Cuando
algo no se pudo comprobar, se marca explícitamente:

| Marcador | Significado |
|---|---|
| *(sin marcador)* | **Hecho verificado**: leído directamente en el código, la configuración o el historial del repositorio. Se cita archivo y, cuando aplica, línea o símbolo. |
| `INFERENCIA` | Conclusión razonada a partir del código, no una afirmación literal del repositorio. |
| `REQUIERE VALIDACIÓN` | Depende de ejecución en Windows real, de servicios externos o de una decisión humana pendiente. |
| `NO DOCUMENTADO EN EL REPOSITORIO` | El repositorio no contiene la información. |
| `NO IDENTIFICADO` | Se buscó y no se encontró evidencia en ningún sentido. |

### 9.2 Referencias a código

- Los archivos se citan con ruta relativa a la raíz del repositorio: `src/services/inspector.rs`.
- Los símbolos se citan con su nombre real en el código, sin traducir:
  `InspectorService::collect_snapshot`.
- Las líneas citadas corresponden al commit analizado y pueden desplazarse en commits
  posteriores; el nombre del símbolo es la referencia estable.

### 9.3 Idioma

Documentación en español, igual que el resto del repositorio y que los comentarios del
código. Los identificadores de código, los `kind` de anomalía y los nombres de columnas
SQL se mantienen en su forma original (inglés o español según el código) para garantizar
trazabilidad textual.

### 9.4 Datos sensibles

Ningún documento contiene credenciales, tokens ni claves reales. Los valores de ejemplo
son ficticios y están marcados como tales. Los hallazgos de seguridad se describen sin
publicar valores explotables.

## 10. Elementos pendientes de validar

Lista viva de lo que esta documentación **no** pudo verificar en este análisis. El detalle
y la recomendación de cada punto están en
[15 · Riesgos y deuda técnica](15-risks-and-technical-debt.md).

| # | Pendiente | Motivo | Documento |
|---|---|---|---|
| 1 | Compilación y ejecución real del binario | **Comprobado**: `cargo check` falla en este equipo con `error: linker \`link.exe\` not found`, al compilar los *build scripts* de las dependencias — antes de llegar al código del proyecto. Lo confirma la CI en `windows-latest` | [02](02-installation-and-execution.md), [12](12-testing-and-quality.md) |
| 2 | Resultado de la suite de tests (`cargo test`) | Mismo motivo que (1). Los 26 tests se inventariaron por lectura, no por ejecución. Sí se verificó que los 9 archivos modificados parsean: `rustfmt --check` devuelve `0` | [12](12-testing-and-quality.md) |
| 3 | Comportamiento real de los scripts PowerShell de recolección | Requiere una sesión Windows con permisos y los servicios objetivo activos | [06](06-deep-code-explanation.md), [09](09-apis-and-integrations.md) |
| 4 | Contrato exacto del proveedor IA configurado | El endpoint es configurable por el usuario; el repositorio solo asume forma compatible con OpenAI | [09](09-apis-and-integrations.md) |
| 5 | `meta::EMAIL` vacío y `meta::GITLAB` sin confirmar | Decisión pendiente del autor, marcada como `TODO` en `src/meta.rs` | [15](15-risks-and-technical-debt.md) |
| 6 | Vulnerabilidades conocidas de las dependencias | No se ejecutó `cargo audit` ni consulta a bases de CVE en este análisis | [11](11-security.md) |
| 7 | Publicación efectiva en Scoop / Winget / Chocolatey | Los manifests existen pero declaran hashes de marcador en algunos canales | [13](13-deployment-and-operations.md) |

---

*Documentación generada por análisis estático del repositorio en el commit
`14073dc`. Si el código cambia, actualizar primero los Markdown de esta carpeta y
regenerar los PDF.*
