# Vistas del dashboard del panel (TASK-213)

Estudio de qué mostrar en el dashboard del panel antes de escribir Vue. No es un
ADR: el ADR [`F11-1-panel-web`](../adr/F11-1-panel-web.md) decide la
arquitectura y el contrato; este documento decide **qué vistas** y deja claro
**qué dato les falta**. El contrato de referencia es el v1 de `tc2 panel --json`
(TASK-129 y TASK-130).

Regla rectora, del ADR F11-1 (decisión 2): el panel **no recalcula**. Si una
vista necesita un campo que el contrato no entrega, se pide como campo aditivo
con dueño en Rust; la página no lo calcula. El prototipo sí calcula esos campos,
pero dentro de un bloque `derivar` que es andamio y no se porta.

## Cómo se ha medido

Datos reales de dos proyectos, siempre sobre copias (el original de Topoplanet
solo se lee con `git clone`):

| Proyecto | develop (sha) | rama de estado (sha) | tareas | terminadas | formato |
|---|---|---|---|---|---|
| Topoplanet | `feff5953` | `19050dc9` | 1200 | 69 | 2.0 |
| TaskCodeTwo | `c080d6de` | `7498a2c1` | 302 | 276 | 2.0 |

Binario: `tc2 0.1.0-rc.1` instalado en la máquina (no construido desde
`c080d6de`; el JSON trae `coste` y `pendiente_de_ti`, comprobado). Órdenes:
`tc2 panel --json` y `tc2 metricas --json --repo <copia>`. Instante de las
fotos: 2026-12-26 hacia las 00:43 UTC. Las cifras de este documento son de esas
fotos.

Zona horaria: el dato va en UTC y los cubos diarios de las vistas son por día de
Europe/Madrid. En los bordes del día una cifra puede no coincidir con el panel de
Topoplanet.

## Hechos medidos que condicionan las vistas

| Hecho | Topoplanet | TaskCodeTwo |
|---|---|---|
| Tareas con `coste.usd_micro` no nulo | 0 de 1200 | 0 de 302 |
| Causa en `coste.avisos` | `sin-tarifa:sonnet` (60), `sin-modelo` en diseño (51) y revisión (68) | `sin-tarifa:sonnet` (235), `sin-modelo` en diseño (193) y revisión (226) |
| Terminadas sin ningún token | 1 de 69 | 38 de 276, todas cerradas del 2026-12-19 en adelante |
| Altas el mismo día | 1149 de 1200 el 2026-11-27 | 93 de 302 el 2026-11-14 |
| Estimaciones en `tarea.md` (fuera del contrato) | 0 de 1200 | 49 de 302 |
| Tareas descartadas (sin fecha de descarte) | 0 | 10 |
| Terminadas sin `fechas.cierre` | 0 | 2 (`TASK-067b`, `TASK-068a`, partes de un troceo) |
| Identificadores de parte (`NNNx`) | 32 | 97 |
| Identidad de `asignado_a` | 69 correo, 1131 sin asignar | 224 correo, 40 `@login`, 14 agente, 24 sin asignar |
| Tareas en pausa / bloqueadas abiertas | 0 / 5 | 0 / 12 |

Dos correcciones a cifras previas del plan: el hueco de tokens de TaskCodeTwo es
de **38** terminadas (no 41) y empieza el **2026-12-19** (no el 12-06). En el
contrato no hay ninguna cifra de USD, así que las vistas de coste muestran
tokens.

## Mapa de vistas contra el contrato

| Vista | Estado del dato | Qué falta (aditivo) | Dueño | Tarea destino |
|---|---|---|---|---|
| `V-avance-hito` | contrato hoy (`hitos[]`) | horas por hito: `metricas[]` reservado | `metricas::fila::Fila` | 133 |
| `V-burnup` | derivable | `por_dia[]` reservado; fecha de descarte | `panel::datos`; `Fila` para el descarte | 133 |
| `V-burndown-horas` | necesita campo nuevo | estimación por tarea: `horas[]` reservado | `estimacion` | 133 o descartar |
| `V-ritmo` | derivable | `ritmo` reservado y `ventana_28` | `panel::datos` | 133 y 135 |
| `V-cfd` | derivable, 3 bandas | `fechas.plan` y `fechas.revision` | `Fila` | 133 |
| `V-ciclo` | derivable | `metricas[]` para el cycle sin pausas | `Fila` | 133 |
| `V-coste-fase` | contrato hoy (`tokens`, `coste.fases[]`), USD vacío | USD real: tarifa y modelo registrados | `metricas::coste` | 133 |
| `V-coste-modelo` | necesita campo nuevo | `coste.fases[].modelo` | `metricas::coste::de_tarea` | 133 |
| `V-prevision` | necesita campo nuevo | campo de previsión que reutilice `cuantil` y `suma_remuestreada` | `estimacion` | 135 |
| `V-carga` | contrato hoy (`asignado_a`, `en_marcha`, `listas`) | normalizar correo y `@login` | `situacion::quien` | 134 |

Comprobado sobre los dos JSON reales: las claves `por_dia`, `ritmo`, `metricas`,
`horas`, `estimacion`, `modelo`, `fechas.plan`, `fechas.revision`, `prevision` y
`ventana_28` **no existen** en el contrato de hoy; las marcadas «contrato hoy»
sí.

## Las diez vistas

Cada vista usa el mismo identificador en este documento, en el prototipo y en el
`## Resultado` de la tarea. Cada sección tiene los mismos seis apartados.

### V-avance-hito: avance por hito

1. **Pregunta.** ¿Cuánto falta de cada hito?
2. **Campos del contrato.** `hitos[].codigo`, `hitos[].terminadas`,
   `hitos[].total`, `hitos[].titulo`.
3. **Derivación.** Ninguna para las barras. Las horas por hito suman
   `total_min` de `metricas[]` (reservado) por `hito`; las calcularía `Fila`.
4. **Por qué esta gráfica.** Barras horizontales de terminadas sobre total:
   comparan hitos de un vistazo y la longitud es lo que mejor se lee. Un
   porcentaje suelto esconde el tamaño del hito.
5. **Estado del dato.** Contrato v1 hoy; horas: derivable (campo reservado
   `metricas[]`, dueño `Fila`).
6. **Cobertura y sesgos.** Con dato: 2 de 25 hitos con alguna terminada en
   Topoplanet; 11 de 11 en TaskCodeTwo. Horas: 69 de 69 y 274 de 276 terminadas
   con `total_min`. En un proyecto 0.16 `cerrada_por` y las horas pueden venir
   `null` y la columna de horas se omite.

### V-burnup: burn-up del proyecto

1. **Pregunta.** ¿Cuánto trabajo hay, cuánto se ha terminado y cómo crece el
   alcance?
2. **Campos del contrato.** `tareas[].fechas.alta`, `tareas[].fechas.cierre`,
   `tareas[].estado`.
3. **Derivación.** Acumulado diario de altas (alcance) y de cierres. Lo
   entregaría el campo reservado `por_dia[]`, calculado en `panel::datos`.
4. **Por qué esta gráfica.** El burn-up separa el trabajo hecho del alcance. Un
   burn-down esconde que el alcance sube; aquí sube y se ve.
5. **Estado del dato.** Derivable (`por_dia[]` reservado, dueño `panel::datos`).
   Hueco real: una tarea descartada no tiene fecha de descarte y desaparece de
   toda la serie; haría falta una fecha de descarte (dueño `Fila`, que ya recorre
   `## Transiciones`).
6. **Cobertura y sesgos.** Con dato: 69 de 69 terminadas con cierre en Topoplanet
   y 274 de 276 en TaskCodeTwo, con 10 descartadas fuera. Salto de +1149 altas el
   2026-11-27 en Topoplanet (alta en bloque) y de +93 el 2026-11-14 en
   TaskCodeTwo; los troceos heredan el alta del padre y producen saltos
   parecidos. El prototipo los anota en la gráfica. En Topoplanet el alcance
   (1200) aplasta la serie de terminadas (69).

### V-burndown-horas: burn-down de horas

1. **Pregunta.** ¿Cuántas horas estimadas quedan por quemar?
2. **Campos del contrato.** Ninguno: la estimación vive en `tarea.md`
   (`estimacion.total`) y no sale en `tc2 panel --json`.
3. **Derivación.** Suma de la estimación de las tareas abiertas menos lo
   consumido. Necesita `horas[]` (reservado), con dueño `estimacion`.
4. **Por qué esta gráfica.** Es la gráfica clásica de horas restantes; solo vale
   si hay estimación en casi todas las tareas.
5. **Estado del dato.** Necesita campo nuevo: `horas[]`, dueño `estimacion`.
6. **Cobertura y sesgos.** Con dato en el contrato: 0 de 1200 y 0 de 302. Medido
   leyendo `tarea.md`: 0 de 1200 en Topoplanet y 49 de 302 en TaskCodeTwo. Con
   esa cobertura no se dibuja: el prototipo muestra la tarjeta «sin datos
   suficientes». Candidata a descartar.

### V-ritmo: ritmo de 7 y 28 días

1. **Pregunta.** ¿A qué velocidad se cierra trabajo ahora?
2. **Campos del contrato.** `tareas[].fechas.cierre`, `tareas[].id`.
3. **Derivación.** Cierres en las ventanas de 7 y 28 días y tareas raíz
   distintas (las partes `NNNx` cuentan como una). Lo entregaría `ritmo`
   (reservado) con `ventana_7` y `ventana_28`, dueño `panel::datos`.
4. **Por qué esta gráfica.** Barras diarias con dos números grandes: el ritmo es
   un conteo, y la barra por día enseña su irregularidad. Hay dos series porque
   un troceo infla los cierres sin aumentar el trabajo.
5. **Estado del dato.** Derivable (`ritmo` reservado; la ventana de 28 días no
   existe y la pide la tarea 135).
6. **Cobertura y sesgos.** Con dato en la ventana de 28 días: 50 de 69
   terminadas en Topoplanet y 168 de 274 en TaskCodeTwo. En Topoplanet los
   últimos 7 días tienen 0 cierres.

### V-cfd: flujo acumulado

1. **Pregunta.** ¿Dónde se acumula el trabajo: pendiente, en curso o terminado?
2. **Campos del contrato.** `fechas.alta`, `fechas.inicio`, `fechas.cierre`.
3. **Derivación.** Recuento diario por banda. Tres bandas salen del contrato; las
   bandas completas (plan, implementación, revisión) necesitarían `fechas.plan` y
   `fechas.revision`, dueño `Fila`.
4. **Por qué esta gráfica.** Áreas apiladas: el grosor de cada banda es el trabajo
   en esa fase y su ensanchamiento delata un cuello de botella. El pendiente va
   en un eje propio porque con un alta en bloque aplasta el resto.
5. **Estado del dato.** Derivable, aproximado (3 bandas). Campos aditivos:
   `fechas.plan`, `fechas.revision`.
6. **Cobertura y sesgos.** Con dato: 1200 de 1200 tareas en Topoplanet y 292 de
   302 en TaskCodeTwo (10 descartadas fuera). Dos terminadas sin cierre quedan
   «en curso» para siempre en TaskCodeTwo. En Topoplanet la banda pendiente es
   de 1131.

### V-ciclo: cycle time y lead time

1. **Pregunta.** ¿Cuánto tarda una tarea desde que empieza (o desde el alta) hasta
   cerrarse?
2. **Campos del contrato.** `fechas.alta`, `fechas.inicio`, `fechas.cierre`.
3. **Derivación.** Cycle = cierre menos inicio; lead = cierre menos alta. Sin
   pausas saldría de `curso_min` en `metricas[]` (reservado, dueño `Fila`).
4. **Por qué esta gráfica.** Histograma con mediana y p80: la media engaña con
   colas largas. Cycle por defecto porque el alta en bloque de Topoplanet
   convierte el lead time en tiempo de cola.
5. **Estado del dato.** Derivable; hoy con campos del contrato, la versión sin
   pausas usa `metricas[]`.
6. **Cobertura y sesgos.** Con dato: 69 de 69 y 274 de 276 terminadas con inicio
   y cierre. Cycle del prototipo: mediana 0,4 h en Topoplanet y 2,0 h en
   TaskCodeTwo (incluye pausas). Con el lead time de Topoplanet el prototipo
   avisa del alta en bloque.

### V-coste-fase: consumo por fase (equivalente API)

1. **Pregunta.** ¿En qué fases se consume más y con qué cobertura?
2. **Campos del contrato.** `tareas[].tokens` (cinco fases),
   `tareas[].coste.fases[]`, `coste.usd_micro`, `coste.equivalente_api`.
3. **Derivación.** Suma diaria de tokens por fase en el día de cierre; medias
   por tarea con dato.
4. **Por qué esta gráfica.** Columnas apiladas por día con banda gris «sin medir»:
   un hueco de medición se ve como hueco, nunca como cero.
5. **Estado del dato.** Contrato hoy para tokens. El USD existe en el contrato
   pero sale vacío (`usd_micro` nulo en todas las tareas por falta de tarifa del
   modelo o de modelo registrado), así que la vista muestra tokens y se rotula
   «equivalente API», nunca «gasto».
6. **Cobertura y sesgos.** Con dato de tokens: 68 de 69 en Topoplanet (99 %) y
   236 de 274 terminadas con cierre en TaskCodeTwo (86 %, con 8 días bajo el 80 %
   marcados «sin medir»). USD: 0 de 1200 y 0 de 302. Pregunta abierta que esta
   tarea no resuelve: por qué no se registran tokens desde el 2026-12-19.

### V-coste-modelo: consumo por modelo

1. **Pregunta.** ¿Qué modelos concentran el consumo?
2. **Campos del contrato.** Ninguno: `coste.fases[]` trae `fase`, `usd_micro`,
   `exacto`, `estimado`, `avisos` y `fuente_tarifa`, sin el modelo.
3. **Derivación.** Agrupar `fases[].modelo`. El modelo ya lo resuelve
   `metricas::coste::de_tarea` desde la elección de rol de la tarea, así que
   exponerlo es barato.
4. **Por qué esta gráfica.** Barras horizontales ordenadas por consumo: pocas
   categorías, comparación directa.
5. **Estado del dato.** Necesita campo nuevo: `coste.fases[].modelo`, dueño
   `metricas::coste::de_tarea`. Se descarta aproximarlo con
   `tc2 metricas --acierto` por no ser el contrato.
6. **Cobertura y sesgos.** Con dato: 0 de 179 fases en Topoplanet y 0 de 654 en
   TaskCodeTwo. Aun con el campo, sin tarifa del modelo el USD seguiría vacío.

### V-prevision: previsión de fin con intervalo

1. **Pregunta.** ¿Cuándo se acaba lo pendiente, con qué rango?
2. **Campos del contrato.** `fechas.cierre`, `estado`, `en_pausa`, `falta`.
3. **Derivación.** Remuestreo de los días de los últimos 28 con semilla fija,
   hasta vaciar la cola; mediana (p50) y p80. Imita la forma de
   `estimacion::Rango {mediana, p80}`; la tarea 135 debe reutilizar `cuantil` y
   `suma_remuestreada` en `estimacion`, no abrir un segundo remuestreador en
   `panel::datos`.
4. **Por qué esta gráfica.** Histograma de resultados simulados con p50 y p80
   marcados: enseña un rango, no una fecha única.
5. **Estado del dato.** Necesita campo nuevo (previsión, dueño `estimacion`,
   tarea 135).
6. **Cobertura y sesgos.** Umbral: al menos 30 cierres en 28 días; si no, no se
   da fecha. Siempre «sobre N cierres en D días». Cola sin las tareas en pausa o
   bloqueadas. Aviso de F1-17: en ToolsaWeb el p80 cubrió solo el 46,2 %. En el
   prototipo: Topoplanet con 50 cierres en 28 días y cola de 1126 da un p50 de
   unos 630 días, y TaskCodeTwo con 168 cierres y cola de 4 (12 bloqueadas)
   da 1 o 2 días: son órdenes de magnitud, no compromisos. Las partes futuras de
   un troceo no existen aún y no entran en la cola.

### V-carga: carga por persona

1. **Pregunta.** ¿Quién lleva qué y cuánto queda sin asignar?
2. **Campos del contrato.** `tareas[].asignado_a`, `en_marcha`, `listas`.
3. **Derivación.** Recuento por persona de terminadas y abiertas. La identidad
   canónica debe normalizarla el productor (`situacion::quien`), no la página.
4. **Por qué esta gráfica.** Barras horizontales por persona con «sin asignar»
   como barra propia: el trabajo sin dueño es la señal más útil.
5. **Estado del dato.** Contrato hoy, con identidad doble: la misma persona sale
   como correo y como `@login`.
6. **Cobertura y sesgos.** Con dato: 69 de 1200 en Topoplanet (una sola persona,
   la vista no informa y el prototipo lo dice) y 278 de 292 en TaskCodeTwo. En
   TaskCodeTwo, 224 tareas con correo y 40 con `@login` son la misma persona.

## Huecos del contrato: campo aditivo, dueño y tarea

| Hueco | Campo aditivo | Módulo dueño | Tarea |
|---|---|---|---|
| Serie diaria | `por_dia[]` | `panel::datos` | 133 |
| Fecha de descarte | `fechas.descarte` | `Fila` | 133 |
| Ritmo | `ritmo.ventana_7`, `ritmo.ventana_28` | `panel::datos` | 133 y 135 |
| CFD con todas las fases | `fechas.plan`, `fechas.revision` | `Fila` | 133 |
| Horas y cycle sin pausas | `metricas[]` | `Fila` | 133 |
| Estimación | `horas[]` | `estimacion` | 133 o descartar |
| Modelo por fase | `coste.fases[].modelo` | `metricas::coste::de_tarea` | 133 |
| Previsión | campo de previsión | `estimacion` | 135 |
| Identidad única | `asignado_a` normalizado | `situacion::quien` | 134 |
| Cobertura por vista | `cobertura{con_dato, total, suficiente}` por vista y por día (umbrales en Rust: 80 % de tareas con dato para coste, horas y estimación; 30 cierres y 28 días para la previsión; dos personas para la carga) | `panel::datos` | 133, 134 y 135 |
| Mediana y p80 de cycle y lead time | resumen `ciclo{mediana, p80}` y `espera{mediana, p80}` | `metricas::agregado` (el agregado entre tareas que ya usa `Calibracion`), sobre las filas de `Fila` | 133 |
| Tareas sin estimar | resumen `sin_estimar` de `horas[]` | `estimacion` | 133 |
| Hueco de tokens desde 2026-12-19 | diagnóstico, no es un campo | por determinar | TASK-262 |

## Criterios reescritos de TASK-133, TASK-134 y TASK-135

### Elección de Carlos

El 2026-12-26, sobre el prototipo publicado como artifact privado (versión
1798246324-9cd7, datos de TaskCodeTwo `c080d6de`/`7498a2c1` y Topoplanet
`feff5953`/`19050dc9`), Carlos respondió literalmente: «Todas me gustan mucho y
son las que quería». Se eligen las diez vistas, sin cambios.

| Vista | Elección | Pestaña destino | Campo del contrato que exige |
|---|---|---|---|
| `V-avance-hito` | sí | Dashboard (133) | `hitos[]` (hoy); horas por hito en `metricas[]`; `cobertura` |
| `V-burnup` | sí | Dashboard (133) | `por_dia[]`, `fechas.descarte`; `cobertura` |
| `V-burndown-horas` | sí | Dashboard (133) | `horas[]`, `sin_estimar`; `cobertura` |
| `V-ritmo` | sí | Dashboard (133) y proyección (135) | `ritmo.ventana_7`, `ritmo.ventana_28`; `cobertura` |
| `V-cfd` | sí | Dashboard (133) | `fechas.plan`, `fechas.revision`; `cobertura` |
| `V-ciclo` | sí | Dashboard (133) | `metricas[]`, `ciclo{mediana, p80}`, `espera{mediana, p80}`; `cobertura` |
| `V-coste-fase` | sí | Dashboard (133) | `tokens`, `coste.fases[]` (hoy); USD con tarifa y modelo; `cobertura` |
| `V-coste-modelo` | sí | Dashboard (133) | `coste.fases[].modelo`; `cobertura` |
| `V-prevision` | sí | Proyección (135) | campo de previsión; `cobertura` |
| `V-carga` | sí | Planificación (134) | `asignado_a` normalizado; `cobertura` |

### Criterios actuales (literales, antes de reescribir)

- TASK-133: «Tarjetas como en Topoplanet: avance, terminadas de total, pendientes, coste total, coste medio por tarea terminada, tokens con desglose diseno/implementacion/revision, ritmo de 7 dias y dias restantes»; «Tareas por estado con lo que esta en marcha, lo siguiente listo y las bloqueadas»; «Por hito en el orden del roadmap: terminadas, progreso, coste, horas plan, horas estimadas, lo que falta y real frente a estimada»; «Tareas y coste por dia, coste por tarea con la persona que la hizo y tokens por fase (ordenable), horas estimadas y reales con su desviacion, y avisos de lectura»; «Filtro por persona y por hito que afecta a toda la pestana»; «Sobre una copia de Topoplanet reproduce las cifras de su panel (test)».
- TASK-134: «Vista por persona con sus tareas en curso y las siguientes en el orden de tc2 next»; «Cada tarea muestra sus predecesoras y sucesoras y avisa si espera a una tarea de otra persona»; «Grafo de dependencias con el mismo nucleo que tc2 roadmap --grafo y resaltado del camino de una tarea»; «Las tareas sin asignar aparecen aparte».
- TASK-135: «Fecha estimada de cada tarea pendiente segun el ritmo de su persona (ultimos 7 y 28 dias) y la complejidad»; «Fecha estimada de cierre de cada hito»; «Sin datos de ritmo lo dice en lugar de inventar una fecha (test)».

### Criterios nuevos

Se suman a los actuales, que siguen en pie. Regla común: cada campo lo entrega
su módulo dueño en Rust por el contrato v1 de forma aditiva; la página no
calcula (decisión 2 del ADR F11-1). Frontera: **pintar** incluye agrupar,
sumar, contar y apilar por día, por fase, por hito o por persona campos que el
contrato ya entrega (la página puede sumar los tokens de `coste.fases[]` del
día o contar las tareas de una persona); **calcular**, que queda en Rust, es
todo lo que no se obtiene así: percentiles, ritmo y ventanas, previsiones,
umbrales y veredictos de suficiencia, normalización de identidades y fechas que
el contrato no trae. Cada vista muestra su cobertura «con dato: N de M» y su
veredicto desde el campo `cobertura`, que calcula `panel::datos` con los
umbrales de la decisión P6 del plan (80 % de tareas con dato para coste, horas
y estimación; 30 cierres y 28 días para la previsión; al menos dos personas
para la carga); sin `suficiente`, la vista dice «sin datos suficientes» en
lugar de pintar (test de `panel::datos` en el umbral y a cada lado).

TASK-133 (pestaña Dashboard):

- `V-avance-hito`, `V-burnup`, `V-ritmo`, `V-cfd`, `V-ciclo` y `V-coste-fase` se pintan con los campos `por_dia[]`, `fechas.descarte`, `ritmo.ventana_7`/`ventana_28`, `fechas.plan`/`fechas.revision`, `metricas[]` y los resúmenes `ciclo{mediana, p80}` y `espera{mediana, p80}`, que entregan `panel::datos`, `metricas::fila::Fila` y `metricas::agregado` (test por campo con fixture).
- `V-burndown-horas` se pinta con `horas[]` y su resumen `sin_estimar`, que entrega `estimacion`; una tarea sin estimación no se suma y cuenta en `sin_estimar` (test de `estimacion`).
- `V-coste-modelo` se pinta con `coste.fases[].modelo`, que entrega `metricas::coste::de_tarea`; `V-coste-fase` muestra USD solo cuando hay tarifa y modelo, y si no, tokens rotulados «equivalente API» (test).
- La paridad con Topoplanet se comprueba sobre la copia de la TASK-130: el test usa la copia que nombra `TC2_COPIA_TOPOPLANET`, fijada en la foto `feff5953`/`19050dc9`, y un instante de referencia explícito para las ventanas de 7 y 28 días (el de la extracción de esta tarea, 2026-12-26T00:43Z, en hora de Madrid como el resto del documento). Los valores esperados de los campos nuevos los calcula la TASK-133 una vez sobre esa foto y ese instante, se contrastan a mano con los recuentos de «Hechos medidos que condicionan las vistas» donde coinciden (cierres, cobertura, cola) y quedan escritos en el fixture del test; no lee el prototipo, que está fuera del repo (test). Concreta el criterio 6 actual de la TASK-133, que sigue en pie para las cifras de `herramientas/panel`.

TASK-134 (pestaña Planificación):

- `V-carga` agrupa por persona con `asignado_a` normalizado por `situacion::quien` (correo y `@login` de la misma persona cuentan una vez; el agente aparte); con una sola persona lo dice en lugar de pintar (test).

TASK-135 (proyección):

- `V-prevision` muestra la fecha de fin con mediana y p80 desde un campo de previsión que entrega `estimacion` reutilizando `cuantil` y `suma_remuestreada`, con el aviso de F1-17 de que el p80 se queda corto; con menos de 30 cierres o 28 días de historia dice «sin datos para prever» (test).
- `V-ritmo` de 28 días comparte el campo `ritmo.ventana_28` con la TASK-133.

TASK-136 (E2E y paridad):

- Su criterio 2 («Con una copia de Topoplanet, mismas cifras que su panel») se amplía a las diez vistas: la suite E2E abre la pestaña Dashboard sobre la copia y comprueba que cada vista pinta los valores del fixture de la TASK-133 y el veredicto de su campo `cobertura` (test).

Vía de aplicación (decisión P2 del plan): `tc2` no tiene orden para reescribir
los criterios de otra tarea, así que estos criterios se copian al `tarea.md` de
cada tarea cuando se planifique (`tc2 plan`), y quedan fijados aquí y en el
`## Resultado` de la TASK-213. La fricción va a la TASK-261.
