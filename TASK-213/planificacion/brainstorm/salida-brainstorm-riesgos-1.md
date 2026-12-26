# Salida de brainstorm — TASK-213, rol riesgos (ronda 1)

Pregunta: ¿por dónde se rompe esto?

Todo lo que sigue lo he mirado en disco el 2026-12-25 (develop `c080d6de`, rama de estado en `tareas/` de TaskCodeTwo y `Topoplanet/tareas/`, que es un worktree: existe `Topoplanet/tareas/.git`). Los recuentos son de un barrido de solo lectura de las primeras 40 líneas de cada `tarea.md` (frontmatter); no he ejecutado `tc2` ni `cargo`.

Datos de partida que condicionan todos los riesgos:

| Hecho | TaskCodeTwo | Topoplanet |
|---|---|---|
| Tareas terminadas | 276 | 69 de 1200 (1131 planificadas; coincide con la medida del ADR F11-1, adenda TASK-130, línea 407) |
| Terminadas con `tokens_implementacion: null` | 41 (las más recientes; la primera con fecha `actualizado` 2026-12-06; p. ej. TASK-129, 130, 243, 244, 246) | 9 |
| Tareas con `estimacion` no nula | 48 (39 terminadas) | **0** |
| `asignado_a` | `"charlie.bk@gmail.com"` 224, `@charliebk` (forma `{id, login}`) 39, `"agente-claude"` 14, `null` 25 | `"charlie.bk@gmail.com"` 69, `null` 1131 |
| Fecha de alta (`creado`) | repartida, pero las partes de un troceo heredan la del padre en la parte `a` (TASK-066a `2026-11-14`, 066b-d `2026-12-12`) | **1149 de 1200 el mismo día (`2026-11-27`)**: alta en bloque |

Contrato que hoy entrega `tc2 panel --json` (`crates/tc2/src/panel/datos.rs:93-122` y `:214-284`): `tareas[]` con `estado`, `hito`, `asignado_a`, `cerrada_por`, `dependencias`, `falta`, `en_pausa`, `ultima_transicion`, `carril`, `tokens` (cinco fases, `null` = sin registrar), `fechas{alta, inicio, cierre}` y `coste` (µUS$ por fase, `completo`, `exacto`, `fuente_tarifa`, avisos); más `por_estado`, `en_marcha`, `listas`, `siguiente`, `bloqueadas`, `hitos`, `avisos`, `pendiente_de_ti`. **No** entrega aún `metricas[]`, `progreso[]`, `por_dia[]`, `horas[]` ni `ritmo` (ADR F11-1, línea 382: «siguen reservados a su tarea»), ni el historial completo de transiciones, ni el modelo usado por fase, ni la estimación de la tarea.

## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

### 1. CRÍTICO — El prototipo publica datos que el contrato promete no sacar nunca

Escenario: se genera el JSON con `tc2 panel --json` en los dos proyectos y se incrusta tal cual en el HTML del artifact. `asignado_a` lleva el «texto heredado de la 0.16» (`datos.rs:223`), que en 293 tareas es un correo personal (`charlie.bk@gmail.com`). El ADR F11-1 dice que de la página no salen «identidades» (línea 111); el panel local lo tolera porque no sale de `127.0.0.1`, pero el artifact sí sale de la máquina (servidor de claude.ai). Además los títulos de Topoplanet llevan estrategia de producto y dependencias de terceros (TASK-373 «plataforma Merchant of Record…», TASK-143/147/148/311 «— bloqueada: falta… su licencia / condiciones de uso… del IGN»). Y si se tira de algo más que el frontmatter (informes, `## Coste`, PoC), aparecen identificadores de sesión (`sesion:f7ef1603-…`, `agente:ae62d302…` en TASK-013 `## Coste`) y rutas absolutas `C:\Users\nullcad2025\…` (396 apariciones en 131 ficheros de `TaskCodeTwo/tareas` fuera de `tarea.md`; una en `Topoplanet/tareas/TASK-013b/revision/…`).

Contención:
- **Lista blanca, no lista negra**: el JSON del prototipo se construye con un filtro explícito de campos (id, hito, código de hito, estado, fechas, tokens, `coste.usd_micro`/`completo`/`exacto`, `dependencias`, `en_pausa`). Nada de `rama`, `avisos[].detalle`, `titulo` por defecto.
- `asignado_a` y `cerrada_por` se **seudonimizan** antes de salir: el correo y `@charliebk` pasan a `persona-1` (tabla de equivalencias que se queda en local, en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\`), `agente-claude` a `agente`.
- Títulos de Topoplanet: solo con un «sí» explícito de Carlos anotado en el `## Resultado`; por defecto, código de hito + id (`H2-23 · TASK-143`). Los de TaskCodeTwo son del propio repo público/privado de tc2 y se pueden dejar, pero truncados.
- Antes de publicar, un barrido del HTML final con un patrón fijo (`@`, `C:\\`, `C:/`, `sesion:`, `agente:`, `ghp_`, `github_pat_`, `glpat-`, `BEGIN .* KEY`) que debe dar 0; su salida va al `## Resultado` como evidencia.
- Si Carlos no quiere que salgan datos de Topoplanet a la nube ni seudonimizados, plan B: el mismo HTML como fichero local abierto en su navegador (la guía de artifacts lo prevé para contenido sensible) y el artifact solo con TaskCodeTwo.

### 2. CRÍTICO — Gráficas de coste y tokens que «mejoran» por un hueco de telemetría

Escenario: burn-up de coste, «coste por día» o «coste por fase» sobre TaskCodeTwo. Las 41 terminadas más recientes (desde ~2026-12-06, justo el tramo en que se trabaja con tc2 2.0) tienen tokens `null`, así que su `coste.usd_micro` es `null` (adenda TASK-243, decisión 2). Si el prototipo suma `null` como 0, la curva se aplana justo al final y parece que el proyecto se ha vuelto gratis; «coste medio por terminada» baja porque el denominador cuenta tareas sin coste. Es un sesgo de censura por la derecha, no ruido: falta lo más reciente y lo más caro (las tareas de panel y seguridad).

Contención:
- Toda agregación de coste/tokens lleva dos cifras: **«con dato: N de M»** y el importe; el medio se divide por las tareas **con** dato, nunca por las terminadas.
- En las series temporales, los días cuyas tareas cerradas no tienen tokens se pintan como hueco (línea discontinua o banda gris «sin medir»), no como 0.
- Regla del documento de `docs/`: una vista de coste solo se propone si la cobertura del periodo es ≥ un umbral visible (p. ej. 80 %); si no, la vista dice «sin datos suficientes» en vez de dibujar.
- Antes de culpar a la gráfica, averiguar **por qué** se dejó de registrar tokens desde el 06-12 (puede ser un fallo de `tc2 modelos`/`## Coste` en la 2.0 que merece su tarea). Lo anoto como pregunta abierta; no lo he verificado.

### 3. IMPORTANTE — Previsión de fin con un intervalo falsamente preciso

Escenarios:
- **Topoplanet**: 69 cerradas en ~4 semanas y 1131 pendientes. Un Monte Carlo sobre el rendimiento diario da un intervalo estrecho (las simulaciones remuestrean los mismos 28 días) para una proyección de más de un año: el intervalo refleja la variabilidad de la muestra, no la incertidumbre real (cambio de hitos, H20 IFC frente a H0 cimientos, tareas `— bloqueada: falta licencia` que no dependen del ritmo, Carlos repartido entre proyectos).
- **TaskCodeTwo**: el ritmo está inflado por los troceos (066 → a-d, 187 → a-e, 209 → a-e; una tarea de trabajo cuenta como cinco cierres) y por las cadenas automáticas, que cierran varias tareas por día y luego nada.
- **Por estimación**: Topoplanet tiene 0 tareas con `estimacion`; TaskCodeTwo, 39 terminadas. Cualquier previsión «por horas estimadas» en Topoplanet sale de la nada.

Contención:
- La previsión se dibuja como **abanico ancho con percentiles 50/85/95** y el texto lleva siempre «sobre N cierres en D días»; si N < 30 o D < 28, la vista no da fecha sino «sin datos para prever» (la regla «lo que no se sabe no se inventa», ADR F11-1 línea 108, y el criterio 3 de la TASK-135).
- Contar por **unidad de trabajo**: las partes `NNNx` de un troceo cuentan como una para el ritmo (o se muestran las dos series, partes y tareas raíz) — y decirlo en la leyenda.
- Excluir de la cola de la previsión las tareas con `en_pausa` o bloqueo declarado, con su recuento a la vista.
- No proponer «horas estimadas / real frente a estimada» para Topoplanet: la vista muestra «sin estimaciones en este proyecto».

### 4. IMPORTANTE — Vistas cuyo dato el contrato no da (el prototipo promete y la Vue no puede cumplir)

Escenario: el prototipo se hace con un script que lee `tarea.md` directamente (más rico que el contrato) y Carlos elige vistas que luego la TASK-133 no puede construir sobre `GET /api/v1/panel`. Casos concretos:

| Vista pedida | ¿Lo da el contrato hoy? | Qué falta |
|---|---|---|
| Avance por hito | Sí (`hitos[]`) | — |
| Burn-up/burn-down | Parcial: `fechas.alta` y `fechas.cierre` | Alcance histórico: descartadas no entran (`hitos[].total` no las cuenta) y la fecha de descarte no está; el alcance pasado se reconstruye mal |
| Ritmo 7 y 28 días | Derivable de `fechas.cierre`; `ritmo` reservado | El campo `ritmo` oficial solo es de 7 días |
| Flujo acumulado (CFD) | **No** | Hace falta la fecha de entrada en cada etapa (`## Transiciones` completo); el contrato solo da `inicio`, `cierre` y `ultima_transicion` |
| Lead time / cycle time | Sí con `alta`→`cierre` e `inicio`→`cierre` | Pero con los sesgos del punto 5 |
| Coste por fase | Sí (`coste.fases[]`) | — |
| Coste por modelo | **No** | `CosteDeFase` no lleva modelo (`datos.rs:271-284`); `roles.*.modelo` es el planificado, no el usado (`## Modelos` lo escribe `tc2 modelos`, fuera del contrato) |
| Previsión con intervalo | Derivable, con las reservas del punto 3 | `estimacion` no está en el contrato (`horas[]` reservado) |
| Carga por persona | Sí (`asignado_a`) | Pero ver punto 6 |

Contención:
- El prototipo se alimenta **solo** de la salida de `tc2 panel --json` (más una función pura en el propio HTML para derivar); nada de leer `tarea.md` a mano. Lo que no sale de ahí no se dibuja.
- Cada vista del documento y del prototipo lleva una etiqueta visible: **«contrato v1 hoy»**, **«derivable en la página»** o **«necesita campo nuevo: <nombre>, dueño <módulo>»** (la regla del ADR: un campo nuevo nombra su dueño en una adenda). Así Carlos elige sabiendo que elegir CFD o coste por modelo compra una adenda al contrato y trabajo en `metricas`.

### 5. IMPORTANTE — Lead time, cycle time y burn-up deformados por la forma en que nacen las tareas

Escenarios:
- **Alta en bloque de Topoplanet**: 1149 de 1200 creadas el 2026-11-27. El burn-up dibuja el alcance como una pared vertical ese día; el lead time (`alta`→`cierre`) de cualquier tarea de Topoplanet mide cuánto esperó en la cola, no cuánto costó hacerla, y crece solo por esperar. El CFD (si se hiciera) es una banda «planificada» gigantesca que aplasta todo lo demás.
- **Troceos de TaskCodeTwo**: la parte `a` hereda el `creado` del padre (066a: 2026-11-14) y las demás nacen el día del troceo (066b-d: 2026-12-12). El histograma de lead time sale bimodal por artefacto: la `a` parece lenta y las demás instantáneas. El padre desaparece (no hay `TASK-066/`), así que el alcance «sube» el día del troceo sin que haya trabajo nuevo.
- **Tareas sin `start`** (cerradas por la 0.16 o migradas): `fechas.inicio` es `null` (adenda TASK-130, decisión 3); si la página lo trata como 0 o como `alta`, el cycle time se inventa.
- **Día UTC frente a día local**: las fechas del contrato van en UTC; Topoplanet cuenta por el día local de su commit (ADR, línea 399). Un cierre a las 00:30 en España cae en el día anterior: «cerradas por día» no casará con el panel de Topoplanet en los bordes.

Contención:
- Lead time solo con `inicio` no nulo y, por defecto, **cycle time** (`inicio`→`cierre`), que no depende de la alta en bloque; el lead time con su advertencia.
- Mostrar el número de tareas excluidas por cada regla («12 sin inicio, fuera»).
- Para el alcance del burn-up, marcar los saltos por troceo y por alta en bloque con una anotación en la propia gráfica.
- Decidir y escribir en el documento la zona horaria de los cubos diarios (Europe/Madrid para la vista, UTC en el dato), y avisar de que no casa al día con Topoplanet.

### 6. IMPORTANTE — «Carga por persona» que cuenta a la misma persona dos veces y a un agente como persona

Escenario: en TaskCodeTwo la misma persona aparece como `"charlie.bk@gmail.com"` (224) y como `@charliebk` (39), y `"agente-claude"` (14) sale como una tercera «persona». En Topoplanet las 1131 pendientes tienen `asignado_a: null`: la carga por persona de lo pendiente está vacía. La gráfica sugiere un equipo de tres en un proyecto de una persona, y ninguna carga en el otro.

Contención:
- El prototipo agrupa por una identidad canónica (seudónimo del punto 1) y muestra «sin asignar» como barra propia, que en Topoplanet será casi todo: la vista debe decir que con una persona y sin asignaciones no informa (y quizá Carlos la descarte, que es un resultado válido).
- No resolver la equivalencia correo ↔ login en la página: es lógica de `situacion::quien`/`personas.yml`. Si Carlos elige esta vista, el documento pide que la normalización la haga el productor (campo o adenda), no la Vue.

### 7. IMPORTANTE — La elección de Carlos queda ambigua y no se puede trasladar a TASK-133/134

Escenarios:
- Carlos contesta «me gustan la 2, la 5 y la del abanico» en el chat o en un comentario del artifact; el número de vista cambia entre versiones del artifact y nadie sabe qué eligió.
- Elige la previsión con intervalo, que por título y criterios es de la **TASK-135** («Fecha estimada… según el ritmo… (últimos 7 y 28 días)»), no de la 133 ni de la 134; el criterio 3 de la TASK-213 solo habla de reescribir 133 y 134.
- Elige quitar bloques de Topoplanet (p. ej. «horas plan») y la TASK-133 conserva «Sobre una copia de Topoplanet reproduce las cifras de su panel (test)» y la TASK-136 «Con una copia de Topoplanet, mismas cifras que su panel»: los criterios quedan contradictorios entre sí.

Contención:
- Cada vista tiene un **identificador estable** (`V-avance-hito`, `V-burnup`, `V-ritmo`, `V-cfd`, `V-ciclo`, `V-coste-fase`, `V-coste-modelo`, `V-prevision`, `V-carga`), igual en el documento, en el prototipo y en el `## Resultado`.
- La elección se anota como tabla cerrada: `vista | sí/no/variante | pestaña (Dashboard=133, Planificación=134, Previsión=135) | campo de contrato que exige | texto literal de Carlos con fecha`. Sin esa tabla rellena, el criterio 3 no se marca.
- Por cada vista elegida, el criterio reescrito de 133/134 nombra el `V-…` y el campo del contrato; si toca a 135 o 136, se dice y se propone el cambio a esas tareas en vez de meterlo a la fuerza en 133/134.
- Comprobar antes de empezar con qué orden se reescriben los criterios de una tarea ajena planificada: en `docs/referencia.md` no he encontrado una orden que edite criterios de otra tarea (solo `new`, `plan`, `descartar`, `dependencias`), y `tareas/` no se edita a mano (CLAUDE.md). Si la vía es `tc2 plan TASK-133`, eso abre su fase de diseño; si es descartar y dar de alta, cambian los IDs y se rompen las dependencias de 135 y 136. Esto hay que resolverlo en el plan, no al final.

### 8. MENOR — El prototipo se aleja de lo que el panel Vue ya pinta

La Vue actual (`crates/tc2/web/src/Dashboard.vue`) solo pinta `por_estado`, `hitos` y `siguiente`, en texto. Un prototipo con librería de gráficas externa (CDN) no se podrá trasladar: el ADR fija `Content-Security-Policy: default-src 'self'` (línea 190) y la TASK-241 empaqueta la app sin recursos externos. Contención: el prototipo usa SVG hecho a mano o una librería que se pueda embeber, y el documento dice el peso que añade a `tc2.exe`.

### 9. MENOR — Datos de una foto vieja sin decirlo

`tc2 panel --json` lee la rama de estado local sin `fetch` (`crates/tc2/src/panel/mod.rs:8`). Si el clon de Topoplanet no está al día, el prototipo enseña una foto pasada. Contención: el artifact muestra en la cabecera `generado.instante` y `generado.rama_estado` (sha) de cada proyecto, y la tabla de elección los repite.

## Estados intermedios y fallos parciales

- **Escribir en Topoplanet sin querer (SOLO LECTURA)**. `tc2 panel` **sin** `--json` arranca el servidor y escribe `panel.json` en el directorio común de git (`.git/taskcodetwo/`; mensaje de `crates/tc2/src/i18n/catalogo/panel.rs:33`), y además abre el navegador. En Topoplanet ya existe `.git/taskcodetwo/estado.lock`, señal de que tc2 trabaja allí. Contención: contra Topoplanet solo `tc2 panel --json`, redirigido a un fichero en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\`; nunca el servidor, nunca `--trabajo`, ningún `fetch` ni `worktree add` en ese clon. Comprobación antes/después: `git -C Topoplanet status --porcelain`, `git -C Topoplanet/tareas status --porcelain` y listado de `.git/taskcodetwo/` idénticos; anotarlo en el `## Resultado`.
- **Binario equivocado**: el `tc2` del PATH puede ser anterior a la adenda TASK-243 (`coste`) o a la 244 (`pendiente_de_ti`). Si el JSON no trae `coste`, el prototipo dibujaría coste 0. Contención: anotar `tc2 version` y validar que el JSON trae las claves esperadas antes de construir; si faltan, parar.
- **Topoplanet a mitad de una tarea suya**: si Carlos o un agente están en una transición de Topoplanet mientras se extrae, `panel --json` lee contra el sha fijado al abrir (`fuente::abrir`), así que la foto es coherente; pero conviene no extraer mientras haya un `estado.lock` tomado (riesgo bajo: la lectura no toma el cerrojo, solo puede ver un estado de un instante).
- **Configuración inválida en Topoplanet**: `panel_de` lee `tarifas` de la configuración y una configuración que no vale hace fallar la orden (adenda TASK-243, decisión 6). Si falla, no «arreglar» la configuración de Topoplanet: extraer solo TaskCodeTwo y anotar el fallo.
- **Publicado a medias**: si el artifact sale con un solo proyecto o con datos sin seudonimizar y se corrige después, la versión anterior queda en el historial de versiones del artifact. Contención: el barrido del punto 1 va **antes** de la primera publicación; si algo se cuela, se borra el artifact entero (`delete_artifact`, con confirmación de Carlos) y se publica uno nuevo, no una versión encima.
- **La tarea se queda esperando a Carlos**: el criterio 3 depende de su elección. Si la tarea pasa a revisión sin ella, el revisor no puede comprobar el criterio; si espera días, la foto envejece. Contención: el plan separa «documento + prototipo» (verificable ya) de «elección anotada + criterios reescritos» (puerta humana), y la elección cita el sha de la foto que vio.
- **Ficheros temporales**: los JSON extraídos y la tabla de seudónimos contienen el correo; viven en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\` y se borran al cerrar (regla de CLAUDE.md), nunca en el repo ni en `docs/`.

## Compatibilidad hacia atrás

- **Proyectos 0.16 y mixtos**: el contrato admite `formato: "0.16"` con `cerrada_por: null`, `rama_estado: null` y avisos `restos_016` (adenda TASK-130). TaskCodeTwo y Topoplanet son 2.0 hoy, pero el documento de `docs/` describe vistas para todos los proyectos: cada vista debe decir qué muestra cuando el campo es `null` por ser 0.16 (p. ej. sin `cerrada_por` no hay «quién cerró»).
- **Tareas antiguas con formas viejas**: `asignado_a` como cadena (correo, `agente-claude`) frente a `{id, login}`; tokens solo con total (sin reparto) que dan `coste.fases[].estimado: true`; `modelo: null` en el diseño de las primeras tareas (TASK-013). Las vistas no pueden asumir la forma nueva.
- **Criterios actuales de TASK-133**: hoy fijan paridad con Topoplanet (tarjetas, «horas plan», «real frente a estimada»). Reescribirlos sin reflejarlo en la TASK-136 (paridad E2E) deja dos tareas con requisitos opuestos. Y la tabla de bloques del ADR F11-1 («Se reproduce», líneas 114-135) dejaría de ser cierta: si Carlos descarta bloques, el ADR necesita una adenda que lo diga, o la decisión vieja seguirá pareciendo vigente.
- **Contrato v1 solo crece**: si una vista elegida exige campo nuevo (CFD, coste por modelo, estimación), entra como aditivo con dueño en adenda (lo vigila el test `contrato_v1_solo_crece_de_forma_aditiva`, adenda TASK-244). No se renombra ni se cambia el significado de `fechas` o `tokens` para encajar una gráfica.

## Vuelta atrás

- **Documento en `docs/`**: un fichero nuevo; se revierte con el PR. No deja nada inservible.
- **Artifact**: privado de Carlos; se borra con `delete_artifact` (él confirma). Lo que no se deshace es que los datos ya hayan estado en el servidor: por eso la seudonimización y la lista blanca van antes de publicar, no después.
- **Criterios de TASK-133/134 reescritos**: es lo único con coste de deshacer. Si se reescriben y luego Carlos cambia de opinión, hay que volver a reescribir por la misma vía (y si la vía fue descartar + `new`, los IDs viejos quedan descartados para siempre y las dependencias de 135/136 apuntan a una descartada: aviso `depende_de_descartada`). Contención: copiar en el `## Resultado` de la TASK-213 el texto literal de los criterios anteriores de 133 y 134 antes de cambiarlos, para poder restaurarlos.
- **Topoplanet**: si se cumple la contención de solo lectura, no hay nada que deshacer allí. Si por error se arrancó el servidor, el único resto es `Topoplanet/.git/taskcodetwo/panel.json` (no versionado); se borra y se anota.

## El riesgo que más me preocupa (UNO solo)

**Que el prototipo convenza a Carlos con gráficas que el dato no sostiene.** Es una puerta de decisión: lo que elija se convierte en criterios de 133/134 y en meses de trabajo. Con 41 de las 276 cerradas de TaskCodeTwo sin tokens justo en el tramo más reciente, Topoplanet sin una sola estimación, 1149 de sus 1200 tareas dadas de alta el mismo día y los troceos multiplicando cierres, las vistas más vistosas (burn-up de coste, previsión con intervalo, lead time, carga por persona) son precisamente las que mienten con estos datos. Si el prototipo no enseña en cada vista su cobertura («con dato: N de M»), sus exclusiones y la etiqueta «contrato hoy / derivable / campo nuevo», Carlos elegirá por estética y el sesgo pasará a requisito. La contención mínima no negociable: cobertura y exclusiones visibles en cada gráfica, y «sin datos suficientes» en lugar de dibujar cuando no llega al umbral.
