# Brainstorm TASK-213 — rol arquitectura (ronda 1)

Pregunta: dado lo que ya existe, ¿dónde encaja este cambio y qué forma tiene?

Todo lo citado lo he leído en develop `c080d6de` (rutas bajo
`C:\Users\nullcad2025\Documents\sources\Personal\TaskCodeTwo` salvo que diga
Topoplanet). No he ejecutado `tc2` ni `cargo`: las cifras de tamaño y tiempo
que cito son las medidas que ya constan en el ADR F11-1.

## Enfoque propuesto, con rutas y nombres concretos

La TASK-213 no toca código de producción. Entrega tres piezas y un mapa de
huecos del contrato. El mapa es lo que reescribe los criterios de las 133 y 134.

### 1. Un documento: `docs/panel/vistas-del-dashboard.md`

- Carpeta nueva `docs/panel/`, igual que `docs/ci/` y `docs/distribucion/`,
  que agrupan documentación por tema. No es un ADR: no decide arquitectura,
  aunque la usa. Enlaza a `docs/adr/F11-1-panel-web.md`.
- **Un solo documento con una sección por vista.** El criterio 1 dice
  «Documento en docs/» en singular. Si se quisiera un fichero por vista
  (`docs/panel/vistas/<vista>.md`), habría que reescribir el criterio. Aquí
  recomiendo uno solo, porque la tabla de huecos se lee entera.
- Cada sección lleva siempre los mismos cinco apartados:
  1. Pregunta que responde.
  2. Campos del contrato v1 que usa, con su nombre exacto.
  3. Derivación: qué se calcula y quién debe calcularlo en Rust.
  4. Por qué esa gráfica y no otra.
  5. Estado del dato: **existe**, **derivable** (sale de campos existentes
     pero hace falta un campo nuevo con su módulo dueño) o **falta**.
- El documento termina con una tabla «Hueco → campo aditivo propuesto →
  módulo dueño → tarea que lo implementa». Es la regla del contrato: un campo
  nuevo nombra a su dueño (ADR F11-1, «Reglas del contrato», línea 112).

### 2. Mapa de las ocho vistas contra el contrato real

Lo que `panel::datos::componer` serializa hoy (`crates/tc2/src/panel/datos.rs:93-122`):

- en la raíz: `tareas[]`, `coste`, `por_estado`, `en_marcha`, `listas`,
  `siguiente`, `bloqueadas`, `hitos`, `avisos` y `pendiente_de_ti`;
- por tarea (`:214-245`): `fechas{alta,inicio,cierre}`, `tokens` por fase,
  `coste{usd_micro,completo,exacto,fases[]}`, `asignado_a` y `cerrada_por`.

Siguen **reservados y sin entregar**: `metricas[]`, `progreso[]`, `por_dia[]`,
`horas[]` y `ritmo` (adenda TASK-130, línea 382; confirmado: `datos.rs` no
tiene ninguno).

| Vista | Lo que existe | Lo que falta (aditivo, módulo dueño) | Estado |
|---|---|---|---|
| Avance por hito | `hitos[]{total,terminadas}` (`datos.rs:376`); coste por hito sumando `tareas[].coste.usd_micro` por `hito` | horas por hito: `metricas[].total_min` (reservado; dueño `metricas::fila::Fila`) | existe / derivable |
| Burn-up y burn-down (en tareas) | `tareas[].fechas.alta` (día de `creado`) y `.cierre` (`Fila::creado`, `Fila::cierre`, `fila.rs:63-70`) | serie diaria `por_dia[]` (reservado, dueño `panel::datos`). **Hueco real:** la descartada no tiene fecha de descarte, así que el alcance no puede bajar en su día: desaparece de toda la serie | derivable, con el hueco dicho |
| Burn-down en horas | — | estimación por pendiente: el campo `estimacion` del frontmatter no sale en el contrato | falta |
| Ritmo de 7 y 28 días | `fechas.cierre` | `ritmo` (reservado, dueño `panel::datos`); el ADR solo pide 7 días y la 28 la pide la TASK-135 | derivable |
| Flujo acumulado (CFD) | `alta`, `inicio` y `cierre` dan tres bandas: pendiente, en curso y terminada | `fechas.plan` (primer `plan`) y `fechas.revision` (primera `review`), que `Fila` ya recorre en `## Transiciones` para `diseno_min` y `revision_min` (`fila.rs:71-78`) pero no guarda como instante. Dueño `Fila`; aditivo en `Fechas` | parcial |
| Lead time y cycle time | lead = `cierre − alta` (resolución de día, porque `creado` es día); cycle de calendario = `cierre − inicio` | el cycle sin pausas es `Fila::total_min`/`curso_min`, en `metricas[]` (reservado) | derivable |
| Coste por fase | `tareas[].coste.fases[]{fase,usd_micro,exacto,estimado}` (`datos.rs:271`) | — | existe |
| Coste por modelo | — | `CosteDeFase` **no lleva `modelo`**, aunque `metricas::coste` ya lo resuelve con `Fila.acierto.eleccion[rol].modelo` (`coste.rs:268`, `acierto.rs:36`). Campo aditivo `fases[].modelo`; dueño `metricas::coste::de_tarea` | falta (barato) |
| Previsión de fin con intervalo | entradas: `fechas.cierre` (rendimiento) y número de pendientes | nada en el contrato. El remuestreo ya existe: `estimacion::suma_remuestreada` (`estimar.rs:317`), usado por `progreso::lote` (`lote.rs:165`). **La vista es de la TASK-135 (F11-7)**, no de la 133 ni la 134 | falta |
| Carga por persona | `asignado_a` (por `situacion::quien`), `cerrada_por`, `en_marcha`, `listas` y `falta` | — (WIP por persona: una pasada sobre `tareas[]`) | existe |

Dato que el prototipo debe enseñar tal cual: en Topoplanet `asignado_a` es un
**correo** heredado (`tareas/TASK-005/tarea.md:14`), no un `@login`.
`situacion::quien` lo pasa como texto heredado. La vista de persona tendrá dos
claves para la misma persona hasta que se normalice. Eso es dominio, no lo
resuelvo aquí; lo dejo apuntado.

### 3. Cómo extraer los datos reales (sin tocar Topoplanet)

Precedente interno: la adenda TASK-130, punto 9, midió `tc2 panel --json`
sobre una **copia congelada** de Topoplanet (`feff5953`: 1200 tareas, 69
terminadas, unos 10 s en frío). Se repite así:

1. **Copia, nunca el original.** Clon local en
   `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\topoplanet` con la rama
   local `taskcodetwo/tareas` creada desde la del clon, el mismo montaje que
   usa el test `paridad_con_topoplanet`. Motivos:
   - `tc2 panel --json` no escribe nada en modo lectura (`panel/mod.rs:8-9`),
     pero sí lanza `git` (`fuente::cierres`, `config::de_base_o_suelo`, que lee
     `origin/develop`);
   - Topoplanet es solo lectura por mandato;
   - la copia fija un sha que se puede citar.

   TaskCodeTwo se lee igual, en un clon de `develop` `c080d6de` con su rama de
   estado. Así ningún `git` del extractor corre en el árbol de trabajo
   principal mientras otras tareas lo usan.
2. **Binario fijado:** el `tc2` construido desde `c080d6de`, que lleva
   `coste` (TASK-243) y `pendiente_de_ti`. El que está instalado puede ser
   anterior. Se anotan `tc2 --version` y los dos `generado{rama_estado,develop}`.
3. **Por cada copia, dos órdenes de solo lectura:**
   - `tc2 panel --json`: la línea de contrato con el objeto en la clave `panel`
     (adenda TASK-130, decisión 8);
   - `tc2 metricas --json --repo <copia>`: las `filas` con `total_min`,
     `diseno_min`, `curso_min`, `revision_min`, `rondas` y `a_la_primera`
     (`metricas/mod.rs:801-817`). Es exactamente lo que el contrato reserva
     para `metricas[]`. El prototipo las une por `id` y deja escrito que esa
     unión hará falta en `panel::datos` (Regla 4D: el dueño es `Fila`).
   - **Prohibido `tc2 estimar` sin ID**: rellena las abiertas y hace un commit
     de estado (`estimacion/mod.rs:13-14`). Con ID no escribe, pero son 1131
     llamadas en Topoplanet. El burn-down en horas queda como «falta», no se
     extrae.
4. Los JSON y el script del extractor (`extraer.ps1`) viven en
   `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\`, fuera del repo (la
   misma regla que los ficheros de `tc2 import`). Se borran al cerrar la tarea.

### 4. Cómo construir el prototipo

- **Un único HTML autocontenido**, `prototipo-dashboard.html`, en la misma
  carpeta de pruebas, publicado como artifact privado con `publish_files`.
  Lleva los dos objetos `panel` y las `filas` de métricas incrustados como
  `<script type="application/json" id="datos-topoplanet">` y
  `id="datos-taskcodetwo"`, y un selector de proyecto arriba. La forma de los
  datos es la del contrato v1 sin transformar: el prototipo lee
  `panel.tareas[...]` igual que lo leerá `Dashboard.vue`.
- **Gráficas en SVG escrito a mano, sin biblioteca.** `crates/tc2/web/package.json`
  solo depende de `vue` y no hay biblioteca de gráficas (decisión «sin
  dependencias»). Una vista que el prototipo pinte con Chart.js o D3 prometería
  algo que la 133 no puede construir sin una dependencia nueva. Si alguna vista
  exige biblioteca, el documento lo dice como coste de esa vista.
- **Las derivaciones en JS se aíslan en una sola sección `derivar`**, con una
  función por campo que falta (`ritmoDe`, `porDiaDe`, `fechasPlanRevision`,
  `prevision`...). Cada una lleva un comentario con el campo aditivo y el
  módulo dueño de la tabla del documento. Son andamio del prototipo: la 133 no
  las porta a Vue, sino que las implementa en su dueño de Rust (ADR F11-1,
  decisión 2: «el panel no recalcula»; adenda TASK-243, decisión 5).
- **Las vistas sin datos se pintan con un marcador.** Burn-down en horas, CFD
  con cinco bandas y coste por modelo aparecen como una tarjeta «sin dato»: qué
  falta y qué campo lo daría. No se rellenan con datos inventados, por la regla
  del contrato «lo que no se sabe no se inventa». Si se puede aproximar algo
  (CFD de tres bandas, coste por modelo a partir de `tc2 metricas --acierto
  --json`, si su agregado `modelo:rol` lo permite; no lo he verificado), se
  pinta la aproximación con la etiqueta «aproximado: falta X».
- **Previsión:** se pinta solo si el ritmo de 28 días es mayor que 0, con un
  intervalo p50/p80 por remuestreo del rendimiento diario. Lleva el aviso de
  F1-17: el p80 cubrió el 46,2 % en ToolsaWeb (`F1-17-progreso-y-estimacion.md:415-423`).
  Sin ritmo, «sin ritmo, sin fecha» (criterio 3 de la TASK-135).
- **Coste:** siempre «equivalente API», nunca «gasto», con la cobertura a la
  vista (cuántas tareas tienen `completo` y cuántas `exacto`). En Topoplanet
  muchas tareas anotan solo el alias y salen con `usd_micro: null` (adenda
  TASK-243, decisión 2).
- **La elección de Carlos, por comentarios del artifact.** Cada vista lleva su
  ancla y un pie del tipo «comenta: sí / no / cambiar». El agente lee los
  comentarios con `read_comments`, los anota en el `## Resultado` de la 213 y
  reescribe con ellos los criterios de las 133 y 134 (criterio 3). Así la
  elección queda escrita y no depende del chat.

### 5. Orden de construcción

1. Extractor y los cuatro JSON de las dos copias, con sha y versión anotados.
2. Documento: tabla de vistas y tabla de huecos, sin gráficas todavía.
3. Prototipo con las vistas que existen o son derivables; marcadores para las
   que faltan. Se publica.
4. Comentarios de Carlos, criterios reescritos de la 133 y la 134. Como la
   previsión y el ritmo de 28 días caen en la 135, también se reescribe la 135
   o se avisa de ella.

## Qué se extiende y qué se crea

**Se crea**

- `docs/panel/vistas-del-dashboard.md`, con su tabla de huecos.
- Fuera del repo: `extraer.ps1`, los JSON y `prototipo-dashboard.html`, en
  `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-213\`.
- El artifact privado.

**Se extiende, solo en papel** (lo implementan las tareas que reescribe la elección):

- `panel::datos::Fechas` (`datos.rs:203`) con `plan` y `revision`, que salen de
  `Fila`, para el CFD de cinco bandas.
- `panel::datos::CosteDeFase` (`datos.rs:271`) con `modelo`, que ya resuelve
  `metricas::coste::de_tarea`.
- La entrega de los reservados `metricas[]`, `por_dia[]` y `ritmo` (este último
  con `ventana_7` y `ventana_28`), cada uno con el dueño que ya fija la tabla
  del contrato.
- Previsión: un campo nuevo, cuyo dueño propuesto es `estimacion`, que
  reutilice `cuantil`, `VUELTAS` y la semilla determinista de
  `suma_remuestreada`. No es un segundo remuestreador en `panel::datos`.
  Pertenece a la TASK-135.

**Se reescribe**

- Los criterios de `tareas/TASK-133/tarea.md` y `tareas/TASK-134/tarea.md`,
  vía `tc2` (la rama de estado no se edita a mano).

**No se toca:** `crates/tc2/web/src/*` (`Dashboard.vue` hoy solo tiene
`por_estado`, `hitos` y `siguiente`), el servidor ni el contrato. La 213 no
añade campos: los propone.

## Límites que cruza

- **Contrato JSON v1 (ADR F11-1):** la 213 lo **lee** y propone adiciones con
  su dueño. Ninguna cambia `version` (todas son aditivas, como las adendas 243
  y 244). Lo vigila el test `contrato_v1_solo_crece_de_forma_aditiva`, citado
  en la adenda 244.
- **Datos de otro repo:** Topoplanet, solo lectura y siempre sobre una copia
  propia.
- **Rama de estado:** la reescritura de los criterios de 133, 134 y 135 es una
  escritura de estado por `tc2`, no a mano.
- **Publicación fuera de la máquina:** el artifact saca de la máquina títulos
  de tareas y correos de `asignado_a` de los dos repos. Es privado y de Carlos;
  el contrato ya los serializa (no son «lo que nunca sale»). El límite
  existe y lo deja anotado; su análisis es del rol de riesgos.
- **Frontera de la TASK-135:** previsión y ritmo de 28 días son criterios de la
  135. El enunciado de la 213 solo habla de reescribir la 133 y la 134.

## La decisión de diseño que más me preocupa (UNA sola)

**Dónde viven las derivaciones que el prototipo necesita: ritmo, serie por
día, CFD, lead/cycle y previsión.**

El prototipo solo puede enseñar burn-up, CFD o previsión si las calcula en JS
sobre `tareas[]`, porque el contrato todavía no las da. Si se elige esa vista,
el camino de menor resistencia para la 133 es copiar ese JS a `Dashboard.vue`.
Eso rompe la decisión 2 del ADR F11-1 («un único productor; el panel no
recalcula») y la decisión 5 de la adenda TASK-243. Además duplica en el
navegador lo que `estimacion` y `metricas` ya saben hacer, con otra semilla y
otro redondeo: Regla 4D, Duplicación, y Disfraz si el prototipo parece hecho.

Mi propuesta:

- todo cálculo del prototipo va en el bloque `derivar` y cada función lleva el
  campo y el dueño de Rust que lo sustituye;
- la tabla de huecos del documento es lo que pasa a criterio de la 133 (por
  ejemplo, «`ritmo` y `por_dia[]` los entrega `panel::datos`; la página no
  calcula»), no el código del prototipo.

Si el unificador o Carlos prefieren que la página calcule esas series (más
rápido de entregar), eso exige una adenda al ADR F11-1 que lo diga. No debe
colarse por la vía del prototipo.
