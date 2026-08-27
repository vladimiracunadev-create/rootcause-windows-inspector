# 16 · Glosario

> Versión analizada: `0.19.0` · Commit `14073dc` · Fecha: 2026-08-26
> [← Volver al índice](README.md)

---

Las definiciones están escritas para que las entienda alguien sin formación técnica. Cuando
un término tiene un significado **específico dentro de RootCause**, se indica.

---

## A

**Alerta** *(término del producto)*
Un hallazgo que RootCause considera digno de atención. Cada alerta tiene severidad, título,
detalle, una pista de qué hacer y, cuando aplica, el proceso o la ruta implicados. Por
defecto se conservan las 8 más importantes de cada captura.

**Anomalía** *(término del producto)*
Una señal detectada por el motor de comportamiento. A diferencia de una alerta simple, una
anomalía suele requerir **memoria entre capturas** —por ejemplo, "lleva tres muestras
seguidas con la CPU alta"—. Hay 17 tipos distintos.

**ARP / NDP**
Los mecanismos que usa un equipo para saber qué dirección física corresponde a cada
dirección IP de su red local. Windows mantiene una tabla con los vecinos que ha visto, y
RootCause la lee para saber qué equipos hay cerca. Es lectura pasiva: no envía nada.

**Auditoría** *(término del producto)*
Registro de las acciones ejecutadas: qué se hizo, sobre qué, cuándo y si funcionó. Se
guarda en la base de datos local. Nota: hoy solo se puede consultar con herramientas
externas.

**Autoarranque**
El conjunto de programas y tareas que se ejecutan solos al encender Windows. Es uno de los
lugares favoritos del malware para asegurarse de volver tras cada reinicio. Ver
*Persistencia*.

## B

**Baseline** *(línea base, "estado bueno conocido")* — **concepto central del producto**
Una fotografía de cómo estaba el equipo en un momento que se considera correcto. RootCause
guarda tres: qué arranca con Windows, cómo están configurados los servicios, y qué equipos
hay en la red. Después compara el presente contra esa foto para detectar cambios.

La primera foto se toma **en silencio**, sin alarmar. A partir de ahí, cualquier diferencia
se marca como NUEVA, MODIFICADA o ELIMINADA, y **se sigue mostrando hasta que la persona la
acepta**.

**Backoff**
Recomendación de esperar antes de volver a intentar algo que ha fallado varias veces
seguidas. En RootCause se muestra cuando el propio programa se ha cerrado de forma abrupta
varias veces en poco tiempo. Es informativo: no impide nada.

**BITS** *(Background Intelligent Transfer Service)*
Servicio de Windows que descarga archivos en segundo plano, sobre todo actualizaciones.
Puede explicar consumo de red o disco sin causa aparente.

## C

**Captura** *(snapshot)* — **término del producto**
Una fotografía completa del estado del equipo en un instante: procesos, memoria,
conexiones, temporales, servicios, autoarranque, red y las señales detectadas. Es la unidad
básica de trabajo de RootCause.

**CLI** *(interfaz de línea de comandos)*
La forma de usar el programa escribiendo comandos en una consola, en lugar de haciendo clic
en una ventana. Útil para automatizar.

**Cryptojacking**
Uso no autorizado del computador de otra persona para minar criptomonedas. Se manifiesta
como consumo de CPU alto y sostenido sin causa visible.

**C2** *(mando y control, *command and control*)*
La infraestructura desde la que un atacante da órdenes al software malicioso instalado. Se
manifiesta como comunicación repetida con varias direcciones de Internet.

**Correlación** — **concepto central del producto**
Juntar varias señales sueltas que apuntan al mismo culpable y tratarlas como un solo
problema. Es la diferencia entre "hay tres avisos" y "**estos tres avisos son el mismo
problema**".

## D

**Delta** *(diferencia entre muestras)*
Cuánto cambió una medida desde la última vez que se miró. RootCause no muestra "este
proceso ha escrito 40 GB desde que arrancó" —que no dice nada— sino "este proceso ha
escrito 158 MB en los últimos 5 segundos".

**Delivery Optimization**
Función de Windows que comparte partes de las actualizaciones con otros equipos para
ahorrar ancho de banda. Su caché puede crecer bastante.

**Dependencia**
Una biblioteca de código escrita por otras personas que el programa utiliza. RootCause usa
13 directamente.

## E

**EDR** *(Endpoint Detection and Response)*
Categoría de producto de seguridad que detecta y **responde** a amenazas en los equipos.
**RootCause no es un EDR**: detecta indicios y los explica, pero no bloquea ni elimina
nada.

**ETL** *(archivo de traza de eventos)*
Formato estándar de Microsoft para grabar con mucho detalle todo lo que ocurre en Windows
durante un período. Es como una caja negra: pesado pero muy completo.

**ETW** *(Event Tracing for Windows)*
El sistema de Windows que produce esas grabaciones.

**Evidencia** — **término del producto**
Los datos concretos en los que RootCause basa una afirmación: la CPU medida, las rutas
observadas, las direcciones vistas. El producto siempre la muestra, para que la persona
pueda juzgar por sí misma en lugar de creer a ciegas.

**Exfiltración**
Sacar información de un equipo sin autorización.

## F

**Falso positivo**
Una alerta sobre algo que resulta ser normal. Ejemplo: una actualización legítima de
Windows escribe mucho en disco, igual que haría un ransomware. RootCause no puede
distinguirlos por sí solo, y por eso muestra la evidencia.

**Feature flag** *(bandera de compilación)*
Un interruptor que decide qué partes del código se incluyen al compilar. RootCause usa uno
(`gui`) para producir dos versiones: una con ventana (~18 MB) y otra solo de consola
(~4 MB).

**Fingerprint** *(huella)*
Un número corto que resume un contenido. Si el contenido cambia, la huella cambia.
RootCause la usa para dos cosas: notar si alguien tocó su configuración, y evitar guardar
el mismo incidente dos veces seguidas.

**Firewall**
Filtro que decide qué comunicaciones entran y salen del equipo. RootCause puede pedirle que
bloquee una dirección concreta.

## G

**Gateway** *(puerta de enlace)*
El equipo por el que sale todo el tráfico hacia Internet: normalmente el router. Si su
dirección física cambia, o alguien cambió el router, o alguien lo está suplantando. **Es la
alerta de mayor gravedad del tab Red.**

## H

**Heartbeat** *(latido)*
Marca periódica que RootCause deja escrita para demostrar que sigue funcionando. Si el
programa muere de golpe, la marca queda incompleta y el siguiente arranque lo detecta.

**Heurística**
Una regla práctica que funciona la mayoría de las veces, sin garantía de acertar siempre.
Todo lo que hace RootCause son heurísticas: por eso habla de *indicios*, no de *veredictos*.

## I

**I/O** *(entrada/salida)*
La actividad de lectura y escritura en el disco.

**Incidente** — **término del producto**
Un problema resumido: título, gravedad, causa probable, evidencia y qué hacer. Se guarda
para poder revisarlo después.

**Indicio**
Una señal de que algo puede estar ocurriendo. **No es una prueba.** Es la palabra que
RootCause usa deliberadamente, en lugar de "detección" o "amenaza", para no prometer más de
lo que puede sostener.

## L

**LOLBin** *(*living off the land binary*)*
Un programa legítimo de Windows que un atacante usa para sus fines, precisamente porque
levanta menos sospechas que traer una herramienta propia. Ejemplos: PowerShell,
`mshta.exe`, `rundll32.exe`. RootCause vigila cuando uno de estos lanza otro programa.

## M

**MAC** *(dirección física)*
Identificador del adaptador de red de un equipo. A diferencia de la dirección IP, no cambia
cuando el router reparte direcciones. Por eso RootCause identifica a los equipos vecinos
por su MAC.

**Malware**
Software creado para hacer daño o para actuar sin permiso.

**Movimiento lateral**
Cuando un atacante que ya controla un equipo intenta alcanzar otros de la misma red.
RootCause lo señala cuando un proceso contacta con muchos equipos de la red local.

## N

**netstat**
Herramienta de Windows que lista las conexiones de red activas y qué programa tiene cada
una.

**nmap**
Herramienta muy conocida para explorar redes. RootCause dice hacer un descubrimiento
"estilo nmap, honesto": encuentra qué equipos hay, pero **no** analiza sus servicios ni
busca vulnerabilidades.

## O

**OUI**
Los primeros dígitos de una dirección MAC, que identifican al fabricante del equipo.
RootCause los traduce para poder decir "es un dispositivo de tal marca".

## P

**Persistencia** *(en seguridad)*
Los mecanismos que usa un programa para volver a ejecutarse tras cada reinicio. Es
legítimo en la mayoría de los programas y **esencial** para el malware — por eso vigilarla
es de las cosas más rentables que puede hacer una herramienta de este tipo.

**Proceso**
Un programa en ejecución. El mismo programa puede tener varios procesos a la vez.

**PID**
El número que Windows asigna a cada proceso. **Se reutiliza**: cuando un proceso muere, su
número puede acabar en otro distinto.

**Proceso protegido** — **término del producto**
Uno de los 12 procesos esenciales de Windows que RootCause **se niega a cerrar**, aunque la
persona lo pida y tenga permisos. Cerrarlos dejaría el sistema inestable.

## R

**Ransomware**
Software malicioso que cifra los archivos del equipo y pide un rescate. Se manifiesta como
escritura muy intensa y sostenida en disco — una de las señales que RootCause vigila.

**Registro de Windows**
Base de datos de configuración del sistema. Sus claves `Run` y `RunOnce` contienen
programas que se ejecutan al arrancar.

**Rogue AP** *(punto de acceso pirata)*
Un dispositivo wifi que se hace pasar por la red legítima para interceptar el tráfico.
RootCause puede dar un indicio cuando la dirección física de la puerta de enlace cambia.

**Rust**
El lenguaje de programación en el que está escrito RootCause. Se eligió porque produce
programas rápidos, de un solo archivo, sin necesidad de instalar nada más, y porque su
diseño evita por construcción muchos errores de seguridad.

## S

**Score** *(puntaje)* — **término del producto**
Un número que resume cuánta atención merece algo. **No lo produce un solo indicador**: se
acumula sumando penalizaciones. Un proceso puede llegar a "crítico" sin destacar en nada
concreto, simplemente por acumular varias señales medianas. Esa es exactamente la idea.

**Servicio de Windows**
Un programa que corre en segundo plano sin ventana, normalmente desde el arranque. Ejemplos:
Windows Update, el antivirus, el firewall.

**Severidad** — **término del producto**
Tres niveles: **Saludable** (verde), **Advertencia** (amarillo) y **Crítico** (rojo).
El motor de anomalías usa una escala de cuatro: Bajo, Medio, Alto y Crítico.

**SmartScreen**
Función de Windows que avisa al abrir un programa descargado que no está firmado
digitalmente. Los binarios de RootCause **no están firmados**, así que la advertencia es
esperada. Por eso se publican los hashes.

**Snapshot**
Ver *Captura*.

**Sparkline**
Un gráfico diminuto que muestra la evolución de una medida en el tiempo. RootCause guarda
las últimas 60 muestras, unos 5 minutos.

**SQLite**
Una base de datos que vive en un solo archivo, sin necesidad de instalar ningún servidor.
Ahí guarda RootCause su historial.

**SysMain**
Servicio de Windows que precarga en memoria los programas que usas a menudo. A veces
consume disco de forma llamativa.

## T

**%TEMP%**
La carpeta donde los programas dejan archivos temporales. Suele acumular basura. RootCause
puede limpiarla, pero **solo la del usuario, solo lo que lleva más de 24 horas sin tocarse,
y saltando lo que esté en uso**.

**Telemetría**
Datos que un programa envía a su fabricante sobre cómo se usa. **RootCause no tiene
ninguna**, y eso se puede comprobar mirando la lista de sus dependencias.

**Toast**
La notificación emergente de Windows que aparece en la esquina de la pantalla.

**tracerpt**
Herramienta de Windows que convierte una grabación ETL en algo legible.

## W

**Watchdog** *(perro guardián)*
Mecanismo que vigila que algo siga funcionando. En RootCause vigila al propio programa.

**WPA** *(Windows Performance Analyzer)*
La herramienta profesional de Microsoft para analizar grabaciones ETL. **RootCause no la
sustituye**: su resumen busca acortar el tiempo hasta el primer hallazgo útil, no llegar a
donde llega WPA.

**WPR** *(Windows Performance Recorder)*
La herramienta de Microsoft que hace esas grabaciones. RootCause la controla desde su propia
ventana.

**wuauserv**
El nombre interno del servicio de Windows Update.

---

## Términos propios de este proyecto

Palabras que significan algo concreto dentro de RootCause y que conviene no confundir:

| Término | En RootCause significa |
|---|---|
| **Aceptar la baseline** | Decirle al programa "este estado es el correcto, tómalo como referencia a partir de ahora". Es una decisión con consecuencias: lo aceptado deja de reportarse |
| **Cambio pegajoso** | Un cambio detectado se sigue mostrando en cada captura hasta que se acepta. No caduca solo |
| **Primera foto** | La primera vez que se observa una superficie vigilada. Se guarda **sin alarmar**, porque no hay nada con qué compararla |
| **Superficie vigilada** | Un área del sistema sobre la que se guarda una baseline. Hoy hay tres: autoarranque, servicios y red conocida |
| **Veredicto** | La frase que resume el estado del equipo y aparece en el banner del tab Resumen |
| **Edición** | Una de las variantes del producto: GUI completa o CLI-only |
| **Modo de precisión** | El modo que usa grabaciones ETW/WPR cuando la observación normal no basta |
| **Modo operativo liviano** | El modo principal: bajo consumo, observación frecuente |
| **Sensor forense** | Cómo se define el producto: observa, registra y explica; **no** bloquea ni elimina |

## Estados del sistema

| Estado | Dónde aparece | Significa |
|---|---|---|
| **Saludable / Healthy** | Semáforo general | Sin señales relevantes |
| **Advertencia / Warning** | Semáforo general | Algo merece atención |
| **Crítico / Critical** | Semáforo general | Algo requiere revisión ahora |
| **Bajo / Medio / Alto / Crítico** | Anomalías | Escala de riesgo del motor de detección |
| **Saludable / Degradado / Recuperado** | Salud del agente | Estado del propio RootCause |
| **NUEVA / MODIFICADA / ELIMINADA** | Baselines | Cómo cambió un elemento vigilado |

## Siglas de un vistazo

| Sigla | Significado |
|---|---|
| **API** | Interfaz para que dos programas se comuniquen |
| **ARP / NDP** | Cómo un equipo descubre a sus vecinos de red |
| **C2** | Mando y control |
| **CI/CD** | Comprobación y publicación automáticas del software |
| **CLI** | Interfaz de línea de comandos |
| **CPU** | Procesador |
| **CVE** | Identificador estándar de una vulnerabilidad conocida |
| **DFIR** | Forense digital y respuesta a incidentes |
| **EDR** | Detección y respuesta en el equipo |
| **ETL / ETW** | Grabación detallada de eventos de Windows |
| **GUI** | Interfaz gráfica |
| **I/O** | Lectura y escritura en disco |
| **IDS** | Sistema de detección de intrusiones |
| **JSON** | Formato de intercambio de datos, legible por personas y programas |
| **LOLBin** | Programa legítimo usado con fines maliciosos |
| **MAC** | Dirección física de un adaptador de red |
| **OUI** | Prefijo de la MAC que identifica al fabricante |
| **PID** | Número de un proceso |
| **RAM** | Memoria del equipo |
| **SHA-256** | Huella criptográfica usada para verificar descargas |
| **SOC** | Centro de operaciones de seguridad |
| **SQL** | Lenguaje de consulta de bases de datos |
| **UTC** | Hora universal, sin zona horaria |
| **WPA / WPR** | Herramientas de análisis y grabación de rendimiento de Microsoft |
| **XML** | Formato de datos estructurados |

---

[← 15 · Riesgos y deuda técnica](15-risks-and-technical-debt.md) · [Índice](README.md) · [Siguiente: 17 · Resumen ejecutivo →](17-executive-summary.md)
