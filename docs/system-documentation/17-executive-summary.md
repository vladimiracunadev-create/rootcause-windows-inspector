# 17 · Resumen ejecutivo

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

**Destinatarios**: dirección, clientes, evaluadores técnicos y posibles colaboradores.
Documento autocontenido: no requiere leer los demás.

---

## 1. Qué es

**RootCause Windows Inspector** es un software forense de ciberseguridad y diagnóstico para
Windows, escrito en Rust y distribuido bajo licencia Apache 2.0.

Parte de una premisa concreta: **cualquier distorsión anómala de los recursos de un equipo
—CPU, disco, memoria, red, procesos, autoarranque o servicios— puede ser el primer indicio
de que algo está ocurriendo.** No solo lentitud: también malware activo, persistencia,
exfiltración, un binario secuestrado o un control de seguridad que se apagó.

RootCause vigila esas distorsiones de forma **agnóstica** —no necesita saber *qué* amenaza
es para notar que algo se comporta distinto—, **correlaciona las señales** en incidentes y
**explica la causa probable con evidencia**.

> **Diagnóstico primero. Intervención después.**

## 2. Qué necesidad cubre

Windows expone métricas dispersas y sin interpretación. El Administrador de tareas dice
*qué* proceso consume, pero no *por qué* eso importa ni *qué* hacer al respecto. Y no
guarda memoria: no puede decir si algo cambió respecto a ayer.

Existen dos grandes categorías de producto, y entre ellas hay un hueco:

| Categoría | Qué hace | Qué no responde |
|---|---|---|
| Herramientas del sistema (Administrador de tareas, Process Monitor) | Muestran datos crudos | *¿Cuál es la causa? ¿Esto es normal?* |
| Antivirus y EDR | Detectan y eliminan amenazas conocidas | *¿Por qué va lento? ¿Qué cambió en mi equipo?* |
| **RootCause** | **Interpreta, compara con el pasado y explica con evidencia** | — |

Ese hueco es el nicho: **diagnóstico interpretado con memoria histórica**.

## 3. Quién lo utiliza

| Perfil | Qué obtiene |
|---|---|
| Usuario avanzado | Veredicto visual del estado del equipo y acciones seguras de un clic |
| Administrador de sistemas | Edición de consola de ~4 MB, integrable en scripts y tareas programadas |
| Analista de seguridad | Incidentes correlacionados con evidencia, baselines y reportes archivables |
| Desarrollador | Severidad del equipo en la barra de estado de VS Code mientras programa |

## 4. Capacidades principales

**Observación continua** — procesos con severidad y motivo explicado, presión de CPU, RAM y
disco, conexiones de red por proceso, carpetas temporales, servicios y eventos del sistema.

**Detección de cambios contra una línea base** — es la capacidad diferencial. El producto
guarda una fotografía del "estado bueno conocido" de tres superficies —qué arranca con
Windows, cómo están configurados los servicios, qué equipos hay en la red local— y avisa
cuando algo cambia. La primera fotografía se toma en silencio; los cambios se siguen
mostrando hasta que la persona los acepta explícitamente.

**Detección de comportamiento anómalo** — 17 tipos de señal, entre ellas: escritura masiva
sostenida (compatible con ransomware), CPU alta y persistente (compatible con minería no
autorizada), comunicación con múltiples destinos de Internet (compatible con infraestructura
de mando y control), exploración de la red local (movimiento lateral), ejecución desde
rutas de escritura de usuario, uso de binarios legítimos como vector, y desactivación de
controles de seguridad.

**Correlación** — cuando varias señales apuntan al mismo proceso, se agrupan en un solo
incidente con una puntuación conjunta. Es la diferencia entre "hay tres avisos" y
"**estos tres avisos son el mismo problema**".

**Evidencia y trazabilidad** — historial local en base de datos, incidentes con toda su
evidencia, auditoría de acciones ejecutadas y reportes forenses archivables en Markdown.

**Modo de precisión** — control integrado de las grabaciones ETW/WPR de Microsoft cuando la
observación normal no basta, con resumen automático de la traza.

**Intervención controlada** — finalizar procesos no protegidos, bloquear una dirección
remota por firewall, detener servicios de una lista corta, limpiar temporales de forma
conservadora. Siempre manual, siempre auditado.

## 5. Posicionamiento honesto

Es el aspecto más distintivo del producto, y conviene que la dirección lo entienda porque
condiciona cómo se comunica:

**RootCause declara explícitamente lo que NO hace.** No es un antivirus ni un EDR: no
elimina malware, no bloquea por firma, no pone nada en cuarentena. No es un sistema de
detección de intrusiones de red. No sustituye a Windows Performance Analyzer.

Habla de **indicios**, no de veredictos. Cuando dice "esto es sospechoso", está diciendo
"esto se salió de lo habitual, míralo" — y muestra siempre en qué se basa, para que la
persona juzgue.

Esa honestidad es una **decisión de producto sostenida en el código**: los modelos de datos
incluyen campos `limitations` donde el propio sistema declara lo que no pudo medir.

**Por qué importa comercialmente**: en un mercado saturado de productos que prometen
detección total, la credibilidad verificable es un diferenciador — especialmente ante
compradores técnicos.

## 6. Tecnologías

| Aspecto | Elección | Razón |
|---|---|---|
| Lenguaje | Rust, edición 2024 | Binario único sin runtime, seguridad de memoria, bajo consumo |
| Interfaz | `eframe`/`egui` | Nativa, sin navegador embebido ni framework pesado |
| Persistencia | SQLite incrustado | Sin servidor, sin dependencia externa, auditable |
| Integración con el sistema | Procesos hijos (PowerShell, `netstat`, WPR) | Sin driver de kernel, sin instalación de componentes |
| Dependencias | **13 directas** (2 opcionales) | Superficie de terceros deliberadamente pequeña |
| Distribución | GitHub Releases + manifests para Scoop, Winget y Chocolatey | — |

**Dato relevante para evaluación de riesgo**: no hay ningún cliente HTTP entre las
dependencias. Eso hace **verificable** —no solo declarable— que el producto no tiene
telemetría.

## 7. Arquitectura resumida

Aplicación monolítica de escritorio en capas, con un núcleo de servicios compartido por dos
interfaces intercambiables seleccionadas en compilación.

```mermaid
flowchart LR
    A["Interfaz gráfica<br/>12 secciones"] --> C["Motor central"]
    B["Consola<br/>17 comandos"] --> C
    C --> D["Reglas y<br/>detección"]
    C --> E["Recolección<br/>del sistema"]
    C --> F["Base de datos<br/>local"]
    E --> G["Windows"]
```

**Dos ediciones del mismo código fuente**: completa con interfaz gráfica (~18 MB) y solo
consola (~4 MB), útil para servidores y automatización.

**No abre puertos, no escucha, no hay servidor.** Todo el procesamiento es local.

## 8. Estado actual

| Dimensión | Estado |
|---|---|
| Madurez funcional | **Alta.** Motor, persistencia, heurísticas y correlación completos |
| Madurez de la interfaz | **Alta** en funcionalidad; 12 secciones, bilingüe, tres temas |
| Integración continua | **Verde.** Formato, análisis estático estricto, 26 pruebas y compilación en cada cambio |
| Documentación | **Muy extensa.** 36 documentos de producto + este conjunto de 20 |
| Calidad del código | **Alta.** Comentarios que explican decisiones, no que repiten código |
| Cobertura de pruebas | **Media.** 26 pruebas, con huecos en módulos críticos |
| Distribución pública | **Parcial.** Publicado en GitHub; los canales de gestores de paquetes no están cerrados |
| Firma digital | **Ausente.** Objetivo declarado de la versión 1.0 |

**Recorrido**: 15 versiones publicadas desde la 0.5. La 0.19.0 añadió la vigilancia de la
red local. El código y la documentación evolucionan de forma coordinada.

## 9. Fortalezas

| # | Fortaleza | Por qué importa |
|---|---|---|
| 1 | **Detección de cambios contra línea base** | Es lo que ninguna herramienta gratuita equivalente hace bien. Convierte "apareció algo nuevo" en una señal accionable |
| 2 | **Correlación de señales** | Eleva la calidad de la detección por encima de la suma de sus reglas |
| 3 | **Cero telemetría verificable** | Argumento comercial sólido y auditable, no una promesa |
| 4 | **Código auditable y licencia permisiva** | Elimina la objeción del "binario opaco" |
| 5 | **Superficie de ataque mínima** | Sin puertos, sin servidor, sin driver de kernel |
| 6 | **Calidad de ingeniería** | Análisis estático con cero tolerancia a advertencias, arquitectura sin ciclos, manejo de errores consistente |
| 7 | **Honestidad como principio de diseño** | Diferenciador real ante compradores técnicos |
| 8 | **Cinco formatos de entrega** | Instalador, portable, consola, módulo PowerShell y extensión de editor |
| 9 | **Degradación elegante** | Todo componente opcional que falte se muestra como no disponible; el producto sigue funcionando |

## 10. Riesgos

Análisis completo en [15 · Riesgos y deuda técnica](15-risks-and-technical-debt.md).
Resumen para decisión:

| Riesgo | Severidad | Impacto en el negocio | Esfuerzo de corrección |
|---|:--:|---|:--:|
| Escapado incorrecto en una notificación del sistema | 🔴 | Vulnerabilidad de ejecución de código. **En un producto de seguridad, un hallazgo así daña la credibilidad más que el daño técnico que produce** | **Muy bajo** |
| Un error de base de datos deja la detección ciega sin avisar | 🔴 | El producto parecería funcionar sin hacerlo. Riesgo reputacional alto | Bajo |
| Sin auditoría de vulnerabilidades de dependencias | 🟠 | 317 paquetes sin vigilancia de CVE | Bajo |
| Sin sistema de registro (logs) | 🟠 | Cualquier fallo en el equipo de un cliente es indiagnosticable a distancia. **Impacto directo en el coste de soporte** | Medio |
| Cobertura de pruebas incompleta en módulos críticos | 🟠 | Riesgo de regresión en cada versión | Medio |
| Un archivo de 6 998 líneas concentra el 40 % del código | 🟠 | Fricción de mantenimiento y de incorporación | Medio |
| Sin firma digital | 🟠 | Advertencia de SmartScreen en cada instalación. **Barrera real de adopción** | Alto (coste económico) |
| Metadatos de contacto incompletos | 🟡 | Bloquea la distribución pública formal | Muy bajo |
| Desincronización de versión en cuatro lugares | 🟡 | Confusión sobre qué versión está soportada | Muy bajo |

### 10.1 Lectura para decisión

**Los dos riesgos críticos suman menos de un día de trabajo.** No requieren rediseño, ni
dependencias nuevas, ni decisiones de producto: son correcciones acotadas y bien
localizadas.

**El riesgo con mayor impacto económico a medio plazo es la ausencia de logs**, porque
determina cuánto cuesta atender a cada usuario que reporta un problema.

**El riesgo con mayor impacto en adopción es la ausencia de firma digital**, y es el único
que requiere desembolso (aproximadamente 70–200 USD anuales según el propio análisis del
proyecto).

## 11. Oportunidades de mejora

| # | Oportunidad | Valor | Esfuerzo |
|---|---|---|:--:|
| 1 | Corregir los dos hallazgos críticos | Elimina el riesgo reputacional principal | Muy bajo |
| 2 | Firma digital | Elimina la barrera de instalación | Medio + coste |
| 3 | Sistema de logs | Reduce el coste de soporte | Medio |
| 4 | Cerrar la publicación en gestores de paquetes | Descubribilidad: `winget install` es un canal real | Bajo |
| 5 | Completar las pruebas de los módulos críticos | Reduce el riesgo de regresión | Medio |
| 6 | Servicio de Windows 24/7 | **Elimina la limitación más importante del producto**: hoy solo observa mientras la ventana está abierta | Alto |
| 7 | Exponer la auditoría en el producto | La capacidad ya existe y funciona; solo falta la ventana | Bajo |
| 8 | Añadir superficies vigiladas | El motor de línea base es genérico: archivo `hosts`, claves de registro, extensiones del navegador | Bajo por superficie |
| 9 | Edición orientada a centros de operaciones | Feature flags sobre el mismo código | Medio |

### 11.1 La oportunidad de mayor apalancamiento

**El motor de línea base es genérico y está infrautilizado.** Hoy vigila tres superficies.
Añadir una cuarta —el archivo `hosts`, por ejemplo, o las extensiones del navegador—
requiere una función que produzca la lista, una descripción de textos y dos líneas en el
orquestador. **El algoritmo de detección no se toca.**

Cada superficie nueva es una capacidad de seguridad completa a coste marginal. Es la
inversión con mejor relación valor/esfuerzo de todo el análisis.

## 12. Límites conocidos

Declarados por el propio producto y verificados en el código:

- **Sin observación cuando la aplicación está cerrada.** El servicio 24/7 es un esqueleto
  documentado, no una implementación.
- Solo Windows 10 y 11.
- El escaneo de carpetas temporales está acotado a propósito: no indexa el disco completo.
- La visión de red proviene de la tabla de vecinos y de las conexiones activas, no de
  captura de paquetes.
- El resumen de trazas no sustituye a la herramienta profesional de Microsoft.
- Detener servicios o procesos es una mitigación puntual, no una solución.

## 13. Modelo de licencia y propiedad

| Aspecto | Estado |
|---|---|
| Licencia | Apache 2.0 — uso, modificación y redistribución libres con atribución |
| Concesión de patentes | Incluida (propia de Apache 2.0) |
| Marca | **No se ceden derechos sobre el nombre ni la marca** |
| Código fuente | Público y auditable |
| Binarios en el repositorio | No se distribuyen — decisión explícita que favorece la auditoría |

El nombre "RootCause" está declarado en el repositorio como **nombre de trabajo**, con una
revisión de alternativas pendiente antes de una publicación formal. Es una decisión abierta
con implicaciones de marca.

## 14. Próximos pasos recomendados

Ordenados por relación valor/esfuerzo:

| Orden | Acción | Plazo | Coste |
|---|---|---|---|
| **1** | Corregir los dos hallazgos críticos de seguridad y correctitud | Inmediato | < 1 día |
| **2** | Añadir auditoría de dependencias al proceso de integración continua | Inmediato | < 1 día |
| **3** | Sincronizar las cuatro referencias de versión desactualizadas | Inmediato | < 1 día |
| **4** | Completar los metadatos de contacto (bloquean la distribución formal) | Inmediato | Decisión del autor |
| **5** | Implementar el sistema de logs | 2 semanas | Bajo |
| **6** | Completar las pruebas de los módulos críticos | 1 mes | Medio |
| **7** | Cerrar la publicación en Scoop, Winget y Chocolatey | 1 mes | Bajo |
| **8** | Evaluar la firma digital | 1–2 meses | 70–200 USD/año |
| **9** | Dividir el archivo de interfaz | 2 meses | Medio |
| **10** | Añadir superficies vigiladas nuevas | Continuo | Bajo por superficie |
| **11** | Evaluar el servicio 24/7 para la versión 2.0 | 6 meses | Alto |

### 14.1 Recomendación de secuencia

Las acciones **1 a 4 suman menos de tres días** y cierran todos los bloqueantes de
credibilidad y de distribución. Son el punto de partida evidente.

La acción **5 (logs) habilita todo lo demás**: sin ella, cualquier problema reportado por
un usuario es una conjetura. Conviene priorizarla sobre mejoras más visibles pero menos
habilitantes.

## 15. Valoración global

**RootCause es un producto técnicamente sólido, honestamente posicionado y con una
capacidad diferencial real** —la detección de cambios contra línea base con memoria
histórica— que ninguna herramienta gratuita equivalente cubre bien.

Su ingeniería está por encima de lo habitual en proyectos de este tamaño: arquitectura sin
ciclos de dependencia, análisis estático con cero tolerancia a advertencias, manejo de
errores consistente y una densidad de comentarios que explica **decisiones**, no sintaxis.

Sus carencias son de **madurez operativa**, no de diseño: faltan logs, pruebas en los
módulos críticos, firma digital y el cierre de los canales de distribución. Ninguna
requiere rediseño.

**Los dos hallazgos críticos de este análisis son correcciones de menos de un día.** En un
producto de seguridad, corregirlos antes de cualquier promoción del producto no es
opcional: la credibilidad es el activo principal, y es más frágil que el código.

---

[← 16 · Glosario](16-glossary.md) · [Índice](README.md) · [Siguiente: 18 · Guía para un nuevo desarrollador →](18-new-developer-guide.md)
