# Plan — TASK-213: Estudio y prototipo del dashboard del panel con datos reales

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian.)

Fuentes: `salida-brainstorm-arquitectura-1.md` (en adelante **[arq]**) y
`salida-brainstorm-riesgos-1.md` (**[rie]**). Las dos salidas están completas;
no faltó ningún rol. Los dos roles discrepan en cinco puntos (ver
«Desacuerdos»), así que no salta la alarma de «sin discrepancias».

El unificador comprobó en develop `c080d6de` (solo lectura, sin `cargo` ni
`tc2`): `panel::datos::Fechas` en `crates/tc2/src/panel/datos.rs:203`,
`CosteDeFase` en `datos.rs:271`, `componer` en `datos.rs:434`,
`estimacion::cuantil` en `crates/tc2/src/estimacion/estimar.rs:120`,
`Rango{mediana, p80}` en `estimar.rs:51-56`, `suma_remuestreada` en
`estimar.rs:317` y el test `paridad_con_topoplanet` en
`crates/tc2/tests/panel.rs:565`. También leyó los criterios actuales de
TASK-133, TASK-134 y TASK-135, y comprobó que TASK-135 depende de 134, TASK-136
de 133, 134 y 135, y TASK-092 de 136. El resto de las referencias
fichero:línea son de los roles y van atribuidas.

## Enfoque propuesto

Duracion estimada: 170 min

(Trabajo de agente: extracción, 20 min; documento, 45 min; prototipo, 70 min;
barrido y publicación, 10 min; elección y criterios, 25 min. La espera a la
respuesta de Carlos no cuenta: es una pausa de puerta humana, no trabajo.)

La TASK-213 **no toca código de producción** ([arq]). Entrega un documento en
`docs/`, un prototipo publicado como artifact privado y un mapa de huecos del
contrato. Ese mapa, filtrado por la elección de Carlos, es lo que reescribe los
criterios de las 133 y 134 (y propone cambios a la 135 y la 136).

### Paso 1. Extracción de datos reales, solo lectura

1. **Copias, nunca los originales** ([arq] §3, [rie] «Estados intermedios»):
   - Topoplanet: clon local en
     `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\topoplanet`, con la
     rama local `taskcodetwo/tareas` creada desde la del clon. Es el mismo
     montaje que el test `paridad_con_topoplanet` (`tests/panel.rs:557-565`).
   - TaskCodeTwo: clon de `develop` `c080d6de` con su rama de estado, en
     `...\task-213\taskcodetwo`, para que ningún `git` del extractor corra en
     el árbol principal.
   - En el original de Topoplanet no se ejecuta nada: solo el `git clone`
     desde él. Comprobación antes y después de clonar: `git status --porcelain`
     del original y de `tareas/`, y listado de `.git/taskcodetwo/`. Deben ser
     idénticos; la evidencia va al `## Resultado`.
2. **Binario fijado** ([arq] §3.2, [rie] «Binario equivocado»): el `tc2`
   construido desde `c080d6de`. Se anotan `tc2 --version` y los dos
   `generado{instante, rama_estado, develop}`. Antes de construir nada se valida
   que el JSON trae `coste` y `pendiente_de_ti`. Si falta alguno, se para.
3. **Órdenes permitidas, sobre las copias:**
   - `tc2 panel --json`, redirigido a un fichero. Es la fuente principal.
   - `tc2 metricas --json --repo <copia>`, solo para las columnas que el
     contrato reserva en `metricas[]` (`total_min`, `curso_min`, etc.; [arq]
     cita `metricas/mod.rs:801-817`). Se une por `id`. Ver el desacuerdo D2.
   - **Prohibidas:** `tc2 panel` sin `--json` (arranca el servidor, escribe
     `panel.json` y abre el navegador; [rie]), `--trabajo`, `tc2 estimar` sin ID
     (hace un commit de estado; [arq]), `fetch` y `worktree add`.
   - Si falla la configuración de Topoplanet (`tarifas`), no se arregla: se
     extrae solo TaskCodeTwo y se anota ([rie]).
4. **Lista blanca y seudónimos** ([rie] §1, regla del proyecto). Un script
   `extraer.ps1`, fuera del repo, construye `datos-<proyecto>.json` con solo
   estos campos:
   - por tarea: `id`, `hito`, código de hito, `estado`, `carril`, `en_pausa`,
     `dependencias`, `fechas{alta, inicio, cierre}`, `tokens` (cinco fases),
     `coste{usd_micro, completo, exacto, fases[]{fase, usd_micro, exacto, estimado}}`,
     y `asignado_a` y `cerrada_por` **seudonimizados**;
   - en la raíz: `por_estado`, `hitos[]`, `en_marcha` y `listas` (solo ID),
     `generado`;
   - de `metricas`: `id` y los cinco minutos, `rondas` y `a_la_primera`.
   - **Fuera:** `rama`, `avisos[].detalle`, `ultima_transicion` con texto
     libre, cualquier ruta y cualquier correo.
   - Personas: el correo y `@charliebk` pasan a `persona-1`; `agente-claude`
     pasa a `agente`; `null` se queda como «sin asignar». La tabla de
     equivalencias se queda en local.
   - **Títulos:** en Topoplanet se sustituyen por `código de hito · ID` (p. ej.
     `H2-23 · TASK-143`), salvo que Carlos diga otra cosa. En TaskCodeTwo se
     dejan truncados a 60 caracteres (decisión por defecto P3).
5. Todo (JSON, script, tabla de seudónimos y clones) vive en
   `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\`, nunca en el repo, y se
   borra al cerrar la tarea tras comprobar que no queda nada sin subir.

### Paso 2. Documento `docs/panel/vistas-del-dashboard.md`

Va en una carpeta nueva, `docs/panel/`, como `docs/ci/` o
`docs/distribucion/` ([arq]). Es un único documento, porque el criterio 1 dice
«Documento» en singular, y enlaza a `docs/adr/F11-1-panel-web.md`. No es un
ADR. Contenido:

1. **Una sección por vista, con identificador estable** ([rie] §7) que se
   repite en el documento, en el prototipo y en el `## Resultado`:
   `V-avance-hito`, `V-burnup`, `V-burndown-horas`, `V-ritmo`, `V-cfd`,
   `V-ciclo`, `V-coste-fase`, `V-coste-modelo`, `V-prevision`, `V-carga`.
2. Cada sección tiene siempre estos apartados ([arq] §1 más [rie] §2, §4 y §5):
   1. pregunta que responde;
   2. campos del contrato v1 que usa, con su nombre exacto;
   3. derivación, y qué módulo de Rust debe calcularla;
   4. por qué esa gráfica y no otra;
   5. **estado del dato**, con etiqueta visible: «contrato v1 hoy»,
      «derivable (campo reservado X, dueño Y)» o «necesita campo nuevo: X,
      dueño Y»;
   6. **cobertura y sesgos con las cifras medidas**: «con dato: N de M»,
      exclusiones y su recuento, y qué muestra con un proyecto 0.16 (campo
      `null`).
3. **Mapa de vistas contra el contrato** (estados de [arq] §2, matizados con
   [rie] §4):

   | Vista | Estado | Qué falta (aditivo, dueño) | Tarea destino |
   |---|---|---|---|
   | V-avance-hito | existe (`hitos[]`) | horas por hito: `metricas[]` reservado, dueño `Fila` | 133 |
   | V-burnup | derivable | `por_dia[]` reservado (dueño `panel::datos`); fecha de descarte (hueco real: hoy una descartada sale de toda la serie) | 133 |
   | V-burndown-horas | falta | `estimacion` no sale en el contrato (`horas[]` reservado); en Topoplanet hay 0 estimaciones ([rie]) | 133 o descartar |
   | V-ritmo | derivable | `ritmo` reservado; añadir `ventana_28` (la de 28 días la pide la 135) | 133 y 135 |
   | V-cfd | parcial: 3 bandas | `fechas.plan` y `fechas.revision`; dueño `Fila`, que ya recorre `## Transiciones` | 133 |
   | V-ciclo | derivable | `metricas[]` para el cycle sin pausas | 133 |
   | V-coste-fase | existe (`coste.fases[]`) | — | 133 |
   | V-coste-modelo | falta (barato) | `fases[].modelo`; dueño `metricas::coste::de_tarea`, que ya lo resuelve (`coste.rs:268`, según [arq]) | 133 |
   | V-prevision | falta | campo de previsión con dueño `estimacion`, que reutilice `cuantil` y `suma_remuestreada` | **135** |
   | V-carga | existe (`asignado_a`, `en_marcha`, `listas`) | normalizar correo y `@login` en el productor (`situacion::quien`), no en la página | 134 |

4. **Tabla final «Hueco → campo aditivo → módulo dueño → tarea»**: es la regla
   del contrato de que un campo nuevo nombra a su dueño (ADR F11-1, «Reglas del
   contrato»).
5. **Hechos medidos que condicionan las vistas** ([rie], tabla de partida;
   se vuelven a medir sobre la copia en el paso 1 y se citan con el sha):
   - 41 de las 276 terminadas de TaskCodeTwo tienen tokens `null` desde
     ~2026-12-06;
   - 1149 de las 1200 tareas de Topoplanet tienen alta el 2026-11-27;
   - Topoplanet tiene 0 estimaciones;
   - los troceos heredan `creado`;
   - hay identidades dobles: correo y `@login`.
6. **Zona horaria:** el dato va en UTC y los cubos diarios de la vista, en
   Europe/Madrid. El documento avisa de que en los bordes del día no casa con
   el panel de Topoplanet ([rie] §5).
7. **Sección «Criterios reescritos»**: se rellena en el paso 5.

### Paso 3. Prototipo `prototipo-dashboard.html`

- Es **un único HTML autocontenido** en la carpeta de pruebas ([arq] §4). Lleva
  los dos JSON de lista blanca incrustados
  (`<script type="application/json" id="datos-topoplanet">` y
  `id="datos-taskcodetwo"`) y un selector de proyecto. Los datos tienen la
  forma del contrato v1, sin transformar.
- **Gráficas en SVG escrito a mano, sin biblioteca ni CDN** ([arq] y [rie] §8):
  la Vue solo depende de `vue`, y el ADR fija `default-src 'self'`.
- **Las derivaciones van aisladas en un bloque `derivar`** ([arq], la decisión
  que más le preocupa): una función por campo que falta (`ritmoDe`,
  `porDiaDe`, `cfdTresBandas`, `ciclo`, `prevision`). Cada función lleva en un
  comentario el campo aditivo y el módulo dueño de Rust que la sustituye. Una
  cabecera del bloque dice: «andamio del prototipo; la 133 no lo porta (ADR
  F11-1, decisión 2: el panel no recalcula)».
- **Cada vista muestra siempre** ([rie], el riesgo que más le preocupa):
  - su identificador `V-…`;
  - la etiqueta de estado del dato;
  - «con dato: N de M» y las exclusiones con su recuento (p. ej. «12 sin
    inicio, fuera»);
  - en coste, «equivalente API», nunca «gasto».
- **Las vistas sin dato o bajo el umbral no se dibujan**: llevan una tarjeta
  «sin datos suficientes: falta X, lo daría el campo Y». No se inventan datos.
  - Coste: umbral de cobertura del 80 % por periodo. Los días cuyas cerradas
    no tienen tokens se pintan como banda gris «sin medir», nunca como 0. Los
    medios se dividen por las tareas con dato ([rie] §2).
  - Previsión: ver D4.
  - Carga: «sin asignar» va como barra propia. En Topoplanet se dice que, con
    una persona y sin asignaciones, la vista no informa ([rie] §6).
- **Ritmo por unidad de trabajo** ([rie] §3): hay dos series, cierres y tareas
  raíz (las partes `NNNx` cuentan como una), y la leyenda lo dice.
- **Burn-up:** los saltos por alta en bloque y por troceo se marcan con una
  anotación en la propia gráfica ([rie] §5).
- **Ciclo:** por defecto, cycle time (`inicio → cierre`). El lead time va con
  su advertencia (D3).
- **Cabecera**, por proyecto: `generado.instante`, `rama_estado` y `develop`
  (sha), y versión de `tc2` ([rie] §9).
- **Pie de cada vista:** «comenta en esta vista: sí / no / variante» ([arq]).

### Paso 4. Barrido y publicación

1. Barrido del HTML final con un patrón fijo antes de **la primera**
   publicación ([rie] §1): `@`, `C:\\`, `C:/`, `sesion:`, `agente:`, `ghp_`,
   `github_pat_`, `glpat-`, `BEGIN .* KEY`, el dominio del correo y cualquier
   título de Topoplanet sacado de la copia. Debe dar 0 coincidencias. La salida
   del barrido va al `## Resultado`.
2. Se publica con `publish_files` como artifact **privado** de Carlos, y se
   anota el enlace en el `## Resultado`.
3. Si algo sin seudonimizar llega a publicarse, no se tapa con una versión
   encima: se borra el artifact entero (`delete_artifact`, con confirmación de
   Carlos) y se publica uno nuevo ([rie] «Publicado a medias»).

### Paso 5. Elección de Carlos y criterios reescritos (puerta humana)

1. La elección llega por comentarios del artifact (se leen con
   `read_comments`) o por su respuesta en el chat. Se anota en el
   `## Resultado` como **tabla cerrada** ([rie] §7):
   `vista V-… | sí/no/variante | pestaña (133 Dashboard / 134 Planificación / 135 Previsión) | campo del contrato que exige | texto literal de Carlos con fecha | sha de la foto que vio`.
   Sin esa tabla rellena, el criterio 3 no se marca.
2. Antes de reescribir nada se copia en el `## Resultado` el **texto literal de
   los criterios actuales** de TASK-133, 134 y 135, para poder restaurarlos
   ([rie] «Vuelta atrás»).
3. Se reescriben los criterios por la vía de la decisión por defecto P2 (ver
   «Lo que necesita decisión»). Cada criterio nuevo:
   - nombra su `V-…` y el campo del contrato;
   - si la vista exige un campo nuevo, añade un criterio aparte: «el campo X lo
     entrega `<dueño>`; la página no calcula»;
   - la paridad con Topoplanet de la 133 (criterio 6) y de la 136 se reformula
     a «las vistas elegidas que tienen equivalente en Topoplanet dan sus mismas
     cifras», para que no contradiga los bloques que Carlos descarte ([rie]
     §7 y «Compatibilidad»).
4. Si la elección descarta bloques de la tabla «Se reproduce» del ADR F11-1,
   el documento lo dice, y se propone una adenda del ADR como criterio de la
   133 (no se edita el ADR en esta tarea).

### Qué se crea, qué se extiende y qué no se toca

- **Se crea, en el repo:** `docs/panel/vistas-del-dashboard.md`.
- **Se crea, fuera del repo:** `extraer.ps1`, los JSON, la tabla de seudónimos,
  los dos clones y `prototipo-dashboard.html`. También el artifact privado.
- **Se extiende solo en papel**, como criterios de otras tareas:
  - `Fechas` (`datos.rs:203`): `plan` y `revision`;
  - `CosteDeFase` (`datos.rs:271`): `modelo`;
  - entrega de los reservados `metricas[]`, `por_dia[]` y `ritmo`
    (`ventana_7` y `ventana_28`);
  - previsión con dueño `estimacion`.
- **No se toca:** `crates/tc2/web/src/*`, el servidor, el contrato y el ADR.

## Reutilizacion (Regla 4D)

**Se reutiliza, sin copiar:**

- **Contrato v1 de `panel::datos`:** `componer` (`crates/tc2/src/panel/datos.rs:434`),
  `Fechas` (`:203`) y `CosteDeFase` (`:271`). El prototipo lee la salida de
  `tc2 panel --json` con su forma exacta, igual que la leerá `Dashboard.vue`.
  No hay un extractor paralelo que lea `tarea.md` a mano ([rie] §4).
- **Métricas por tarea de `metricas::fila::Fila`:** `fila.rs:63-78` y la salida
  JSON de `metricas/mod.rs:801-817`, ambas según [arq]. Es lo que el contrato
  reserva para `metricas[]`. Se usa la salida de `tc2 metricas --json`; no se
  recalculan minutos en JS.
- **Estimación:** `estimacion::cuantil` (`estimar.rs:120`), `Rango{mediana, p80}`
  (`estimar.rs:51-56`) y `suma_remuestreada` (`estimar.rs:317`; la usa
  `progreso::lote`, `lote.rs:165` según [arq]). El prototipo **imita su forma**
  (mediana y p80), no inventa otro juego de percentiles. El criterio que se
  propone para la 135 dice que la previsión reutiliza esas funciones en
  `estimacion` y no abre un segundo remuestreador en `panel::datos` ([arq]).
- **Coste por modelo:** `metricas::coste::de_tarea`, que ya resuelve el modelo
  con `Fila.acierto.eleccion[rol].modelo` (`coste.rs:268`, `acierto.rs:36`,
  según [arq]). Por eso el campo que falta es barato.
- **Identidades:** `situacion::quien` y `personas.yml`, que ya son dueños de la
  equivalencia entre correo y login ([rie] §6). La normalización se pide al
  productor, no se reimplementa en la página.
- **Montaje de la copia de Topoplanet:** el del test `paridad_con_topoplanet`
  (`crates/tc2/tests/panel.rs:557-565`) y la medida de la adenda TASK-130,
  punto 9.

**Se crea nuevo, y por qué:**

- `docs/panel/vistas-del-dashboard.md`: no hay documento de vistas. El ADR
  F11-1 decide arquitectura y contrato, no qué gráficas ni por qué; mezclarlo
  en el ADR lo diluiría.
- El bloque `derivar` del prototipo: es andamio fuera del repo, que se borra.
  Existe solo porque los campos reservados aún no se entregan. Cada función
  nombra al dueño de Rust que la sustituye, para que no se convierta en código
  del panel (decisión 2 del ADR F11-1).
- `extraer.ps1`: es un filtro de lista blanca y seudónimos que no existe en el
  repo y que no debe existir en él, porque es privacidad de esta publicación,
  no del producto.

## Desacuerdos entre roles, y como se resuelven

**D1. ¿Pueden salir del equipo `asignado_a` y los títulos?**

- [arq]: el contrato ya los serializa, no son «lo que nunca sale». Señala el
  límite y deja el análisis a riesgos.
- [rie]: es CRÍTICO, porque el artifact sale de la máquina. Propone lista
  blanca, seudónimos, títulos de Topoplanet sustituidos y barrido.
- **Gana [rie]**: el ADR protege las identidades porque el panel no sale de
  `127.0.0.1`, y el artifact sí sale, así que el argumento de [arq] no se
  aplica fuera de la máquina. Además lo exige la regla del proyecto para esta
  tarea.

**D2. ¿Cuál es la fuente de datos del prototipo?**

- [arq] une `tc2 metricas --json` por `id` y sugiere aproximar el coste por
  modelo con `tc2 metricas --acierto --json` (sin verificar).
- [rie] quiere solo `tc2 panel --json`, para que el prototipo no prometa lo
  que la Vue no puede construir.
- **Gana [rie] en el principio, con una excepción acotada:**
  - `metricas --json` se admite solo porque sus columnas son exactamente el
    campo reservado `metricas[]` del contrato, con dueño ya fijado (`Fila`), y
    las vistas que lo usan llevan la etiqueta «derivable: campo reservado
    `metricas[]`»;
  - la aproximación del coste por modelo con `--acierto` **se descarta**: no
    está verificada y su agregado `modelo:rol` no es el contrato. Esa vista sale
    como marcador «necesita `fases[].modelo`».

**D3. ¿Lead time o cycle time por defecto? ¿El CFD es posible?**

- [arq] pone los dos tiempos al mismo nivel y da el CFD por parcial (tres
  bandas derivables).
- [rie] pide cycle time por defecto y dice que el contrato no da el CFD.
- **Se reparte con motivo, sin promediar:**
  - **cycle por defecto (gana [rie])**: el alta en bloque de Topoplanet (1149
    de 1200 el mismo día) convierte el lead time en tiempo de cola;
  - **CFD de tres bandas pintado como «aproximado: faltan `fechas.plan` y
    `fechas.revision`» (gana [arq])**: con `alta`, `inicio` y `cierre` las tres
    bandas sí salen del contrato. La advertencia de [rie] de que la banda
    «pendiente» de Topoplanet aplasta el resto va en la propia vista, con eje
    o escala separada para lo pendiente.

**D4. Previsión: ¿qué percentiles y cuándo se dibuja?**

- [arq] propone p50 y p80 si el ritmo de 28 días es mayor que 0.
- [rie] propone p50, p85 y p95, y no dar fecha si N < 30 cierres o D < 28 días.
- **Percentiles: gana [arq]**, porque `estimacion::Rango` ya es `{mediana, p80}`
  (`estimar.rs:51-56`) y otro juego de percentiles sería Desviación (4D).
- **Umbral: gana [rie]**, porque «ritmo mayor que 0» deja pasar intervalos
  falsamente precisos (Topoplanet: 69 cierres y 1131 pendientes).
- Además, siempre «sobre N cierres en D días», el aviso de F1-17 (el p80
  cubrió el 46,2 % en ToolsaWeb) y fuera de la cola las tareas en pausa o
  bloqueadas, con su recuento.

**D5. ¿Cómo se registra la elección?**

- [arq]: comentarios del artifact por vista.
- [rie]: identificadores estables y una tabla cerrada.
- Son compatibles y se suman: comentarios **o** chat como entrada; tabla
  cerrada con `V-…` y sha como registro.

**Coincidencias** (sin discrepancia, se adoptan tal cual):

- la previsión es de la 135;
- SVG sin biblioteca;
- las derivaciones no pasan a la Vue;
- trabajar sobre una copia de Topoplanet;
- los ficheros temporales fuera del repo.

## Riesgos aceptados y que los contiene

| Riesgo ([rie]) | Gravedad | Contención en este plan |
|---|---|---|
| Publicar identidades, títulos de Topoplanet o rutas | CRÍTICO | Lista blanca, seudónimos, títulos sustituidos por el ID, barrido con 0 coincidencias antes de la primera publicación y, si algo se cuela, se borra el artifact entero. Riesgo residual aceptado: los ID, hitos y cifras de Topoplanet salen al servidor de claude.ai en un artifact privado (plan B en P1). |
| Gráficas de coste que «mejoran» por el hueco de tokens | CRÍTICO | «Con dato: N de M», banda «sin medir» y umbral del 80 %. **Pregunta abierta que no resuelve la 213:** por qué no se registran tokens desde el 2026-12-06. Se da de alta una tarea de investigación (decisión por defecto P5). |
| Previsión falsamente precisa | IMPORTANTE | D4: umbral, «sobre N en D», aviso del 46,2 % y unidad de trabajo. |
| Vistas que el contrato no sostiene | IMPORTANTE | Etiqueta de estado del dato en cada vista y tabla de huecos con su dueño. Lo que no sale del contrato (o de un reservado) no se dibuja. |
| Lead time y burn-up deformados por el alta en bloque y los troceos | IMPORTANTE | Cycle por defecto, anotaciones en la gráfica y recuento de exclusiones. |
| Carga por persona duplicada | IMPORTANTE | Identidad canónica por seudónimo y «sin asignar» aparte. La normalización se pide al productor. |
| Elección ambigua o fuera de la 133 y la 134 | IMPORTANTE | Identificadores `V-…`, tabla cerrada, copia literal de los criterios viejos y vía P2. |
| Escribir en Topoplanet | IMPORTANTE (mandato) | Solo un `git clone` desde el original; todo lo demás sobre la copia; `status` antes y después en el `## Resultado`. |
| Foto vieja sin decirlo | MENOR | El sha y el instante van en la cabecera del artifact y en la tabla de elección. |
| Prototipo con dependencias externas | MENOR | SVG a mano, sin CDN. |
| **El prototipo se convierte en el código del panel** (lo que más preocupa a [arq]) | IMPORTANTE | Bloque `derivar` fuera del repo, con el dueño de Rust en cada función; los huecos pasan como **criterios** («el campo X lo entrega `<dueño>`; la página no calcula»), nunca como código. |
| La tarea espera días a Carlos | Aceptado | El paso 5 es una puerta humana. Los pasos 1 a 4 son verificables sin él, y la elección cita el sha de la foto que vio. |

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

La tarea no cambia código de producción, así que no añade tests de `cargo`. Las
«pruebas» son comprobaciones reproducibles cuya salida va al `## Resultado`. El
revisor independiente las repite sobre su propia copia.

**Criterio 1 — Documento en `docs/` con cada vista: pregunta, datos (contrato de la TASK-129) y por qué esa gráfica.**

1. Comprobación de estructura: las diez secciones `V-…` existen y cada una tiene
   los seis apartados (búsqueda de encabezados en
   `docs/panel/vistas-del-dashboard.md`).
2. Comprobación de nombres: cada campo citado como «contrato v1 hoy» existe en
   el JSON real de `tc2 panel --json` de la copia (búsqueda de la clave), y
   cada campo marcado como «falta» **no** existe en él. Ninguna etiqueta miente.

**Criterio 2 — Prototipo navegable con datos reales de los dos proyectos, publicado como artifact privado.**

1. Validación de la extracción: el JSON trae `coste` y `pendiente_de_ti`, y los
   recuentos del prototipo (terminadas y total por proyecto) coinciden con
   `por_estado` del JSON de la copia. Van con el sha.
2. Barrido de privacidad del HTML final con el patrón del paso 4: 0
   coincidencias, con la salida literal. Y `git status --porcelain` del
   original de Topoplanet y de su `tareas/` idéntico antes y después.
3. Navegación: abrir el HTML local (Playwright o Chrome), cambiar de proyecto y
   comprobar que cada vista pinta una gráfica o su tarjeta «sin datos
   suficientes» y que no hay errores en consola. Se anota el enlace del
   artifact privado.

**Criterio 3 — Elección anotada y criterios de TASK-133 y TASK-134 reescritos.**

1. La tabla cerrada de elección está en el `## Resultado`, con el texto literal
   de Carlos, la fecha y el sha.
2. La copia literal de los criterios anteriores de 133, 134 y 135 está en el
   `## Resultado`. Los criterios nuevos están aplicados por la vía P2 y cada uno
   nombra su `V-…`. Es verificable leyendo el destino que fija P2.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que Carlos lo
apruebe con `tc2 approve`.

**Lo único bloqueante, por enunciado: la elección de vistas.** Es de Carlos y
llega después del paso 4, por comentarios del artifact o por el chat.

Lo demás se ha tomado con lo recomendado. Cada punto es una **decisión por
defecto (recomendada), revisable por Carlos al aprobar**:

- **P1. Publicar datos de Topoplanet en el artifact:** sí, seudonimizados, con
  lista blanca y con los títulos sustituidos por su ID. Plan B si Carlos no
  quiere datos de Topoplanet en la nube: el mismo HTML como fichero local en su
  navegador, y un artifact solo con TaskCodeTwo.
- **P2. Vía para reescribir los criterios de 133, 134 y 135.** No hay orden de
  `tc2` que edite criterios de otra tarea; la rama de estado no se edita a mano.
  Recomendación:
  1. **No descartar ni sustituir por tareas nuevas.** La 135 depende de la
     134, la 136 de 133, 134 y 135, y la 092 (la versión) de la 136.
     Descartarlas obliga a recolocar dependencias con `tc2 dependencias`, que
     exige a la persona, y deja avisos `depende_de_descartada`.
  2. Los **criterios reescritos se fijan en `docs/panel/vistas-del-dashboard.md`**,
     sección «Criterios reescritos de TASK-133, TASK-134 y TASK-135», y en el
     `## Resultado` de la 213. Ese texto pasa a ser el enunciado vigente.
  3. Se **aplican en el `tarea.md` al planificar cada tarea**: el `tc2 plan`
     de la 133, la 134 y la 135 toma esa sección como enunciado, y su plan
     final reescribe los criterios antes de `approve`. Mientras tanto, en el
     `## Resultado` de la 213 queda escrito que los criterios del `tarea.md`
     de esas tareas están sustituidos por los de `docs/panel/`.
  4. Se da de alta (sin preguntar, regla «aprobar tareas necesarias») una
     tarea de fricción: «orden de tc2 para reescribir criterios de una tarea
     sin aprobar, exigiendo a la persona como `dependencias`». Si existe antes
     de planificar la 133, se usa esa orden en vez del punto 3.
- **P3. Títulos de TaskCodeTwo:** se mantienen, truncados a 60 caracteres. Son
  del propio repo de tc2 y la página no los necesita completos.
- **P4. Cambios que tocan la 135 y la 136:** la previsión y el ritmo de 28 días
  se proponen como criterios de la 135, y la paridad con Topoplanet de la 133 y
  la 136 se reformula a las vistas elegidas. Va por la misma vía que P2, aunque
  el enunciado de la 213 solo nombre la 133 y la 134, porque si no las tareas
  quedan con requisitos contradictorios ([rie] §7).
- **P5. Hueco de tokens desde el 2026-12-06:** la 213 no lo investiga. Se da de
  alta una tarea de diagnóstico.
- **P6. Umbrales del prototipo:** cobertura de coste del 80 % y previsión con
  N ≥ 30 cierres y D ≥ 28 días. Carlos puede cambiarlos al elegir; el valor
  final pasa al criterio de la tarea destino.

## Troceo

Son 170 minutos estimados, por encima de la regla de una hora. **No se
trocea**, por cuatro motivos:

1. **Los tres criterios son una sola cadena.** El criterio 3 es la elección
   sobre el prototipo del criterio 2, que se construye sobre el mapa del
   criterio 1. Una parte «documento y prototipo» sin la elección no cierra nada
   que otra tarea pueda usar: la 133 y la 134 esperan a la elección, no al
   prototipo.
2. **Trocear rompe dependencias.** La 133 y la 134 dependen de `TASK-213`. Si
   se trocea en 213a y 213b, como en precedentes del proyecto (el padre
   desaparece), hay que recolocar esas dependencias con `tc2 dependencias`, que
   exige a la persona. Eso es más fricción y más tiempo de Carlos que lo que se
   ahorra.
3. **El tramo largo no es código revisable.** El prototipo es andamio fuera
   del repo y se revisa por evidencia (barrido, recuentos y navegación), no
   línea a línea. El diff del repo es un único documento.
4. **La puerta humana ya parte la tarea en dos tiempos sin abrir tareas
   nuevas.** Los pasos 1 a 4 se completan y se dejan con evidencia; la tarea
   espera la elección (`en_pausa` con motivo «espera elección de Carlos» si se
   alarga); el paso 5 cierra.

**Condición de revisión:** si la extracción del paso 1 falla en Topoplanet y
obliga a trabajar sobre otro origen, o si la elección de Carlos tarda más de 7
días (la foto envejece), se reconsidera trocear: la 213 cerraría los criterios 1
y 2 con una foto, y una tarea nueva cargaría con la elección.
