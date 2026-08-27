# 📚 Índice de documentación

Este índice organiza la documentación del proyecto por perfil de lectura y por etapa de trabajo.

> 📌 **LEER PRIMERO en cada sesión nueva:** [Plan Maestro — prioridades, análisis, visión completa](PLAN_MAESTRO.md)

---

## 📘 Documentación del sistema (técnica, arquitectónica y de auditoría)

Conjunto de 20 documentos orientados a **comprender el sistema**: incorporación de
desarrolladores, consulta técnica detallada y auditoría. Complementa —no reemplaza— la
documentación de producto listada más abajo.

- [**Índice general**](system-documentation/README.md) ← portada y convenciones
- [Descripción general](system-documentation/01-system-overview.md) · [Instalación y ejecución](system-documentation/02-installation-and-execution.md) · [Arquitectura](system-documentation/03-architecture.md)
- [Mapa del código](system-documentation/04-code-map.md) · [Referencia técnica](system-documentation/05-technical-reference.md) · [Explicación profunda](system-documentation/06-deep-code-explanation.md)
- [Base de datos](system-documentation/07-database.md) · [Flujo de datos](system-documentation/08-data-flow.md) · [APIs e integraciones](system-documentation/09-apis-and-integrations.md)
- [Configuración](system-documentation/10-configuration.md) · [Seguridad](system-documentation/11-security.md) · [Pruebas y calidad](system-documentation/12-testing-and-quality.md)
- [Despliegue y operación](system-documentation/13-deployment-and-operations.md) · [Solución de problemas](system-documentation/14-troubleshooting.md) · [Riesgos y deuda técnica](system-documentation/15-risks-and-technical-debt.md)
- [Glosario](system-documentation/16-glossary.md) · [Resumen ejecutivo](system-documentation/17-executive-summary.md) · [Guía para nuevos desarrolladores](system-documentation/18-new-developer-guide.md) · [Matriz de trazabilidad](system-documentation/19-traceability-matrix.md)
- [Versión PDF de todos los documentos](system-documentation/pdf/)

---

## 👤 Lectura rápida según perfil

### Usuario final o dueño del problema
- **[Manual de usuario](MANUAL_USUARIO.md)** — qué es cada cosa, en claro (con glosario)
- [Manual para novatos](MANUAL_PARA_NOVATOS.md)
- [Operación del software](OPERACION.md)
- [Modo de precisión ETW/WPR](PRECISION_MODE_ETW.md)
- [Solución de problemas](TROUBLESHOOTING.md)

### Desarrollador que necesita entender el proyecto
- [Análisis del repositorio](REPOSITORIO_ANALISIS.md)
- [Mini manual de Rust para este proyecto](RUST_PARA_ROOTCAUSE.md)
- [Arquitectura y escalabilidad](ARQUITECTURA_ESCALABILIDAD.md)
- [Arquitectura evolutiva y plan realista](ARQUITECTURA_EVOLUTIVA.md)
- [Arquitectura técnica resumida](ARCHITECTURE.md)
- [Heurísticas](HEURISTICAS.md)

### Reclutador o evaluador técnico
- [Marca, naming y branding técnico de RootCause](MARCA_Y_BRANDING_ROOTCAUSE.md)
- [Documento para reclutadores](RECLUTADORES.md)
- [Análisis del repositorio](REPOSITORIO_ANALISIS.md)
- [Arquitectura y escalabilidad](ARQUITECTURA_ESCALABILIDAD.md)
- [Nombres posibles del producto](NOMBRES_PRODUCTO.md)

---

## 🛠️ Build, pruebas y entrega
- [Build en Windows](BUILD_WINDOWS.md)
- [Requisitos mínimos y recomendados](REQUIREMENTS.md)
- [Comandos útiles y CLI del producto](COMMANDS.md)
- [CI en GitHub](CI_GITHUB.md)
- [Pruebas en Windows](TESTING_WINDOWS.md)
- [Checklist de release](RELEASE_CHECKLIST.md)
- [Empaquetado Windows](PACKAGING_WINDOWS.md)

---

## 📦 Producto y presentación
- [Catálogo del producto](CATALOGO_PRODUCTO.md)
- [Landing page del producto](https://vladimiracunadev-create.github.io/rootcause-windows-inspector/) — servida desde `landing/` en este mismo repo vía GitHub Pages
- [Roadmap](ROADMAP.md)
- [Nombres posibles del producto](NOMBRES_PRODUCTO.md)

---

## 🔬 Precisión forense y ETL
- [Modo de precisión ETW/WPR](PRECISION_MODE_ETW.md)
- [Resumen de ETL](TRACE_SUMMARY_ETL.md)

---

## 🗺️ Plan maestro y continuidad
- [**Plan Maestro — prioridades, análisis, visión completa**](PLAN_MAESTRO.md) ← 📌 LEER PRIMERO en cada sesión nueva
- [Arquitectura evolutiva y backlog técnico](ARQUITECTURA_EVOLUTIVA.md)

---

## 🎯 Estrategia del producto
- [Marca, naming y branding técnico de RootCause](MARCA_Y_BRANDING_ROOTCAUSE.md)
- [Roadmap](ROADMAP.md)
- [Nombres posibles del producto](NOMBRES_PRODUCTO.md)
- [Documento para reclutadores](RECLUTADORES.md)
- [Licencia y decisión de distribución](LICENCIA_Y_DECISION.md)

---

## 📋 Requerimientos estratégicos y trazabilidad
- [Modulo de deteccion de comportamiento anomalo (V1)](MODULO_DETECCION_ANOMALIAS.md)
- [Registro de requerimientos de seguridad y resiliencia](requirements/README.md)
- [REQ-SEC-001 - Deteccion de comportamiento anomalo](requirements/REQ-SEC-001-deteccion-comportamiento-anomalo.md)
- [REQ-SEC-002 - Autoproteccion y resiliencia](requirements/REQ-SEC-002-autoproteccion-y-resiliencia.md)

---

## 🎨 Identidad visual y packaging
- [Marca, naming y branding técnico de RootCause](MARCA_Y_BRANDING_ROOTCAUSE.md)
- [Empaquetado Windows](PACKAGING_WINDOWS.md)

---

## 🔒 Seguridad
- **[Qué hace RootCause frente a cada amenaza (hoy)](DETECCION_AMENAZAS.md)** — mapa honesto amenaza → detección
- **[Comparativa con el open source de seguridad/DFIR](COMPARATIVA_OSS.md)** — qué tomar/evitar de osquery, Velociraptor, Sysmon, Sigma… + oportunidades en Rust
- **[Guía sencilla: cómo tomar cosas de la competencia](GUIA_COMPETENCIA.md)** — semáforo de licencias + 5 pasos, caso a caso (versión corta y clara)
- [SECURITY.md](../SECURITY.md)
- [Registro de requerimientos de seguridad y resiliencia](requirements/README.md)

---

## 🚀 Publicación pública y experiencia demo
- [Distribución pública controlada](DEMO_PUBLICA.md)
- [Guía de uso previa](GUIA_DE_USO_PREVIA.md)
- [Limitaciones de la demo](LIMITACIONES_DEMO.md)
- [Política de privacidad local](POLITICA_DE_PRIVACIDAD_LOCAL.md)
- [Instalación transparente de la demo](INSTALACION_TRANSPARENTE_DEMO.md)
