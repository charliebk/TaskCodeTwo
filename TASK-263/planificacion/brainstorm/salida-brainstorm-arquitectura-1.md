# Brainstorm TASK-263 — rol arquitectura, ronda 1

Pregunta: dado lo que ya existe, ¿dónde encaja «el panel como puesto de trabajo
único» y qué forma tiene? Todo lo citado se ha leído en `develop` (`c080d6de`)
y en la rama de estado; nada se ha ejecutado salvo lecturas. Las decisiones de
Carlos del 2026-12-26 se toman como dadas (no se discuten aquí).

---

## 1. Enfoque propuesto, con rutas y nombres concretos

### 1.0 Idea rectora: el panel no gana poder, gana caminos

El precedente interno más cercano ya resuelve la forma de todo lo que pide la
tarea: **`panel::accion` + `panel::trabajo` + `--confirmar so`** (TASK-245/246).

- El panel no ejecuta lógica de dominio: lanza **el propio `tc2`**
  (`std::env::current_exe()`) como hijo con el entorno limpio
  (`presencia::TOKENS_GH`, `presencia::SSH_QUITADAS`, `TC2_TOKEN_*` fuera),
  sin stdin, con plazo, y devuelve solo la línea de contrato
  (`crates/tc2/src/panel/accion.rs:1-19`, `:97-109`).
- El trabajo largo vive en memoria y se consulta por sondeo
  (`POST /api/v1/trabajos` → 202, `GET /api/v1/trabajos/<id>`;
  `crates/tc2/src/panel/trabajo.rs:1-13`).
- La garantía de persona está **en el hijo**, no en el endpoint
  (decisión (a) de F11-1 y adenda TASK-245): el desafío firmado con la clave
  `ecdsa-sk` + Windows Hello.

La propuesta es **generalizar ese patrón** a cada pieza nueva, sin un segundo
camino: cada botón de la familia Acción es *una orden de tc2 que ya existe o
que se crea como orden de CLI*, lanzada como hijo; si es una decisión de
persona, con `--confirmar so`. El panel nunca escribe en la rama de estado ni
en `develop` por su cuenta (Regla 4D, Duplicación: el dueño de cada escritura
sigue siendo su orden). Lo único nuevo de verdad es **la consola del agente**,
que es un hijo de otra naturaleza (Claude Code, no `tc2`).

### 1.1 Organización de pestañas en tres familias

Hoy: `crates/tc2/web/src/App.vue` tiene dos pestañas (`dashboard`,
`planificacion`) en un `ref` plano, y la página no tiene nada de la bandeja
(ni `pendiente_de_ti` ni `/trabajos` aparecen en `web/src`, comprobado con grep).

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Una barra con todas las pestañas y color por familia | Barra única; el color marca la familia | Descartada: con 11 pestañas la familia se lee mal y Acción se confunde con Trabajo |
| **B. Tres grupos de pestañas con cabecera de familia** | `nav` con tres `role="tablist"`: Información (azul, icono ojo), Trabajo (gris/ámbar, icono engranaje), Acción (rojo/violeta, icono mano y marca «firma con Hello») | **Recomendada**: cumple «muy diferenciadas»; cada grupo es un componente propio |
| C. Aplicaciones Vue separadas por familia | Tres bundles | Descartada: tres builds en `xtask web` sin beneficio |

Forma:

- `web/src/App.vue` pasa a un enrutador mínimo `familia/pestana` y tres
  componentes de grupo: `familias/Informacion.vue` (Dashboard = TASK-133,
  Proyección = TASK-135), `familias/Trabajo.vue` (Planificación por persona,
  Tareas con su fase, Actividad del agente), `familias/Accion.vue` (Bandeja,
  Editor de plan, Consola, Nueva tarea, Asignar, Proyecto).
- **`Accion.vue` se importa de forma diferida** (`defineAsyncComponent`) y
  solo si `panel.modo === "trabajo"`: en modo lectura la familia no aparece
  y su código ni se descarga. La garantía sigue siendo la del servidor
  (en lectura solo `GET`/`HEAD`, 405 al resto; F11-1 «Modo lectura»), no la
  de la página.
- El contador de la Bandeja sale del contrato (`decisiones[]`, ver 1.2), no
  de un cálculo en JS (decisión 2 de F11-1).

### 1.2 Bandeja de decisiones (con Hello)

Hoy existe: `pendiente_de_ti[]` (`{id, titulo, puerta, desde, version}`,
adenda TASK-244/246; clasificador único `auto::puerta_de`,
`crates/tc2/src/panel/mod.rs:116-175`), `POST /api/v1/trabajos` **solo con
`approve`** y `MAX_LOTE = 5`, `finish --confirmar so` de una tarea por CLI,
y `approve --pedir-cambios <fichero>` **sin** camino `--confirmar so` (la
sinopsis de `docs/referencia.md:75` los da como excluyentes). No existe orden
para: elecciones, troceo, ronda extra (TASK-261 planificada).

Tipos de decisión que pide Carlos y su orden subyacente:

| Decisión | Orden de tc2 | Hoy |
|---|---|---|
| Aprobar plan | `approve TASK… --confirmar so --vistas` | existe (lote ≤ 5) |
| Pedir cambios al plan | `approve TASK --pedir-cambios <f> --confirmar so` | falta el camino confirmado |
| Elecciones del plan (P1=a…) | `approve TASK --elecciones P1=a,P2=b --confirmar so` | **nueva** (ver abajo) |
| Troceo | `approve TASK --troceo --confirmar so` | **nueva** |
| Ronda extra | `ronda-extra TASK --confirmar so` (TASK-261) | planificada sin `--confirmar so` |
| Cerrar / mergear | `finish TASK --confirmar so` + `POST` N=1 | CLI existe; `POST` es TASK-258 |

Alternativas para «elecciones» y «troceo»:

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Texto libre en el plan; la persona contesta en el chat | Como hoy | Descartada: no hay nada que firmar ni que pintar como botones |
| **B. Bloque estructurado en la planificación** | El agente guarda `planificacion/decisiones.yml` con `tc2 plan guardar TASK decisiones.yml <f>`: lista de `{id, pregunta, opciones[{id, texto}], recomendada}` y, si propone troceo, `troceo: [{sufijo, titulo, criterios[], dependencias[]}]`. La respuesta va en **el mismo `approve`**: el desafío firma `(id, version del plan, hash de respuestas)` y el commit de estado escribe `respuestas.yml` | **Recomendada**: un gesto por decisión, reutiliza `Plan-Blob`, la revalidación de versión y el lote |
| C. Orden aparte `tc2 decidir` con su propio commit firmado | Separa elegir de aprobar | Descartada: dos gestos para lo que la persona vive como una decisión; duplica el bucle de `aprobar_lote_confirmado` |

- **Dueño del dato**: `auto::puerta_de` amplía la clasificación (una
  `Fase::Approve` con `decisiones.yml` presente es `puerta: "eleccion"` o
  `"troceo"`); el campo nuevo es **`decisiones[]`**, aditivo, que
  generaliza `pendiente_de_ti[]` con `tipo`, `opciones[]`, `recomendada` y
  `version` (se mantiene `pendiente_de_ti[]` por compatibilidad del contrato
  v1; `contrato_v1_solo_crece_de_forma_aditiva` lo vigila).
- **Ejecución**: `panel::accion::Verbo` (hoy cerrado a `Approve | Finish`,
  `accion.rs:57-63`) gana `PedirCambios`, `Elegir`, `Trocear`, `RondaExtra`,
  y el cuerpo de `POST /api/v1/trabajos` admite `{"verbo", "tareas":[{id,
  version, respuestas?}]}`; el tope de lote por verbo vive en `presencia`
  (lote solo en `approve` y `elegir`; N=1 en el resto, como decidió la
  TASK-246 para `finish`).
- **Troceo aprobado**: lo materializa el hijo `approve --troceo` dentro de
  la transacción de estado (alta de las partes `TASK-NNNa…` con el mismo
  camino que `import`, el padre queda como paraguas). Sin ese paso, el
  agente tendría que dar de alta las partes después y la decisión no
  cubriría lo que se crea.

### 1.3 Editor de plan

Hoy: el plan vive en `tareas/TASK-NNN/planificacion/` de la rama de estado,
se escribe con `tc2 plan guardar TASK <destino> <fichero>` (`plan/guardar.rs`,
`NOMBRE_OP = "plan-guardar"`) y la versión es el `Plan-Blob`
(`presencia::version_del_plan`). El panel no lee ficheros de planificación.

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Solo lectura + «pedir cambios» con notas | La persona anota y el agente reescribe | Insuficiente: Carlos pide «un sitio para escribir el plan» |
| **B. Editor que guarda versión nueva por `plan guardar`** | `GET /api/v1/tareas/<id>/plan` (lectura, también en modo lectura); en Acción, editor Markdown con vista previa **como texto** (F1-15: texto no confiable, sin `v-html`); «Guardar mi versión» lanza `tc2 plan guardar` como hijo → nuevo `Plan-Blob` → la tarea vuelve a la Bandeja con la versión nueva | **Recomendada**: un solo escritor del plan; la aprobación sigue atada a lo que se ve |
| C. Edición en vivo compartida con el agente | Ambos escriben el mismo fichero | Descartada: dos escritores sin cerrojo sobre el mismo blob (C10b de F1-16: no se detecta) |

- Borradores sin guardar: en la carpeta propia del proyecto en la común
  (`huella::en_comun`, junto a `estado.lock`), nunca en el árbol ni en la
  rama de estado.
- «Guardar mi versión» **no** pide Hello: no es una decisión; la decisión es
  el `approve` posterior sobre ese blob. El commit lleva el trailer
  `Origen: panel` (seguimiento ya listado en la adenda TASK-246, TASK-259).
- «Pedir cambios» desde el editor usa la fila de la Bandeja (1.2).

### 1.4 Consola del agente embebida

Hoy: **tc2 nunca lanza Claude Code** (grep de `"claude"` en `src/`: solo
rutas de `inventario.rs`). El único precedente es la CI de revisión:
`claude -p --model … --output-format json --tools ""` con
`CLAUDE_CODE_OAUTH_TOKEN` (suscripción, `docs/ci/revision-ia.md:86-115`,
`.github/workflows/revision-ia.yml:528`). `transcripcion.rs` ya localiza y
lee las transcripciones `~/.claude/projects/*/<id>.jsonl` (TASK-172b).

Cómo se lanza el agente:

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Terminal real embebido (PTY + xterm.js) | ConPTY en Windows, `claude` interactivo | Descartada: ConPTY exige el crate `windows` o `portable-pty` (Carlos: sin dependencias; la TASK-245 ya renunció a Job Objects por eso), y WebSocket o SSE sobre un servidor que cierra cada conexión tras responder (`servidor.rs:327-337`) |
| **B. `claude -p` en modo flujo como hijo** | `claude -p --input-format stream-json --output-format stream-json --verbose --session-id <uuid>` (o `--resume <id>` para retomar), `cwd` = worktree de la tarea o raíz, lanzado con `std::process` y tuberías | **Recomendada**: solo `std`; el mismo binario y la misma suscripción que la persona ya usa; las líneas JSON se reenvían tal cual. Opciones comprobadas en la documentación de la CLI de Claude Code (Context7, `code.claude.com/docs/en/cli-reference`); su comportamiento en Windows **no** está medido: PoC mínima |
| C. Agent SDK o API de Anthropic | Programa propio | Descartada: API de pago (memoria «sin gasto extra») y una pila nueva |

Cómo se transmite la conversación:

- `panel::consola` (módulo nuevo, hermano de `trabajo.rs`): `Sesiones` en
  memoria con un hilo lector por hijo que acumula las líneas de stdout en
  un búfer con índice creciente.
- `POST /api/v1/consola` → 202 `{sesion}` (abre); `POST
  /api/v1/consola/<id>/entrada` `{texto}` → escribe un mensaje `user` en el
  stdin del hijo; `GET /api/v1/consola/<id>?desde=N` → líneas `N..` (sondeo
  corto cada 1 s mientras haya actividad); `POST /api/v1/consola/<id>/parar`.
- **Sondeo, no SSE**: encaja con el servidor síncrono tal cual (plazo de 10 s
  por petición, `MAX_CONEXIONES = 64`, cierre tras responder). SSE obligaría
  a una respuesta sin `Content-Length` y a quitar el plazo, que la TASK-246
  puso contra emisores lentos.
- **La verdad de la conversación es la transcripción `.jsonl` de Claude
  Code**, no el búfer: tras reiniciar el panel, la consola se reabre con
  `--resume <id>` y el histórico se pinta leyendo la transcripción con
  `transcripcion.rs` (ver §4).
- Todas las rutas de consola: solo en modo trabajo, con `Host` → `Origin`
  → método → token como cualquier `POST` (decisión 10 de la adenda
  TASK-246); el texto del agente se pinta como texto.

Cómo se limita lo que puede hacer (forma, no análisis de riesgos):

- **Entorno del hijo** construido como en `accion.rs`: vaciado y lista
  blanca; fuera `TC2_TOKEN_PERSONA`, `presencia::TOKENS_GH`, las de
  `SSH_QUITADAS` y **`ANTHROPIC_API_KEY`** (con ella Claude Code factura por
  API: es la garantía de «sin gasto extra»; si la suscripción no está
  iniciada, la consola no arranca y lo dice, no cae a la API).
- **Permisos**: `--permission-mode dontAsk` con la lista `allow` del
  `.claude/settings.json` del proyecto (lo no listado se niega sin
  preguntar); segunda fase, `--permission-prompt-tool` con un servidor MCP
  mínimo para preguntar en la consola. No se pasa nunca
  `bypassPermissions`.
- **Lo que no limita y no se finge**: el agente de la consola tiene los
  mismos poderes que el de la terminal de hoy. RR-04 no depende de la
  consola sino de la firma con Hello en el hijo de `tc2`; la consola no
  recibe ni el token del panel ni la cookie.

### 1.5 Nueva tarea por intención

Hoy: `tc2 new` (`alta.rs`, título, objetivo, criterios, tipo, dependencias)
y `tc2 import [--simular] <fichero>` (`importar/`); la regla 6 del
`CLAUDE.md` exige que los ficheros de `import` vivan fuera del repo.

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Formulario con los campos de `tc2 new` | La persona rellena todo | Descartada: es el terminal con otro aspecto; no es «por intención» |
| **B. Intención → borrador del agente → revisión → alta** | La persona escribe la intención; el panel abre una sesión de consola con un prompt fijo («redacta un fichero de `import`…») y una ruta de salida en `%LOCALAPPDATA%\taskcodetwo\<id-proyecto>\borradores\`; el panel lee el borrador, lo muestra con `tc2 import --simular` (títulos parecidos, dependencias) y «Dar de alta» lanza `tc2 import` como hijo | **Recomendada**: reutiliza `import` (una o varias tareas, troceos incluidos) y la consola |
| C. El agente da de alta directamente | `tc2 new` desde la sesión | Descartada: la persona no ve lo que se crea antes de crearse |

- Alta sin Hello (es reversible con `descartar` y no es puerta de RR-04);
  trailer `Origen: panel`.

### 1.6 Asignación en la vista de planificación

Hoy existe: `tc2 reasignar TASK <login>` y `liberar`
(`ciclo/liberar.rs`, reglas D3a/D6a de F1-2: el agente no quita una tarea a
nadie), `asignado_a {id, login}` (F1-9), el solape **solo** entre tareas ya
empezadas por diff real (`solape.rs:1-18`). **No existe**: `repartir` ni
`next --personas N` (F1-17 puntos 10 y 11; `siguiente.rs` sin `personas`,
comprobado), ni el campo `zonas` (`tarea/modelo.rs:124`: «Sin `zonas`
(F1-17)… se conservan como claves desconocidas»).

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Asignar tarea a tarea con `reasignar` | Un desplegable por tarea | Insuficiente: Carlos pide propuesta de cadenas y avisos antes de confirmar |
| **B. Propuesta calculada en Rust + confirmación en lote** | `repartir(dag, duraciones, zonas, personas)` (F1-17 p.10) en un módulo nuevo `reparto` (puro, sin E/S, junto a `grafo` y `estimacion`); la propuesta sale en el contrato (`reparto{personas[{login, cadena[], total}], camino_critico, esperas[], solapes[]}`) y en `tc2 next --personas N`; el responsable la ajusta en Acción > Asignar; «Confirmar» lanza un lote de `reasignar … --confirmar so` | **Recomendada**: un solo cálculo para CLI y panel; avisos de espera y solape antes de escribir |
| C. Reparto calculado en la página | JS | Descartada por la decisión 2 de F11-1 (la página no calcula) |

- **Esperas cruzadas**: `esperas[]` = aristas del DAG cuyo origen y destino
  tienen personas distintas (núcleo `grafo`, el de `roadmap --grafo`).
- **Solape antes de empezar**: solo es posible con `zonas` declaradas en el
  plan (F1-17 p.11). Sin zonas, «choca con todas» y el aviso lo dice; tras
  `start`, el aviso real sigue siendo el de `solape.rs` por diff.
- **Camino libre por persona** (Trabajo > Planificación): la cadena de cada
  uno y lo que espera de otros, desde `reparto` y `situacion.falta`.

### 1.7 Cuatro entradas de proyecto y la lanzadera

Hoy: `tc2 panel` exige un proyecto («arranque en un directorio sin proyecto
de tc2: error», F11-1 «Puerto y reutilización»); `panel.json` es por clon.
`tc2 init` es idempotente y «solo crea lo que falta», incluida `personas.yml`
con la persona del token (`init/mod.rs:9-21`); `tc2 actualizar --simular` y
`--plan <hash>` migran la 0.16 (`migrar.rs:1-30`). No existe crear el remoto
ni invitar: no están en la lista cerrada de operaciones del puerto
`Plataforma` (F1-6, tabla de identidades).

Dónde viven las entradas (tres de ellas ocurren **antes** de que haya un
proyecto):

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Órdenes nuevas de terminal | `tc2 nuevo`, `tc2 unirme` | Contradice «nada en el terminal» |
| **B. Lanzadera: `tc2 panel` sin proyecto abre «Inicio»** | Mismo servidor y mismas reglas (127.0.0.1, token, Host, Origin), con una vista Inicio: proyectos conocidos (registro en la carpeta de usuario, `%LOCALAPPDATA%\taskcodetwo\proyectos.json`, solo rutas e id), «Abrir carpeta», «Proyecto nuevo», «Unirme». Al elegir un proyecto, lanza su panel de trabajo y redirige | **Recomendada**: un único sitio de entrada; el panel de proyecto no cambia de modelo (sigue siendo por clon) |
| C. Un panel multi-proyecto | Un servidor sirve varios repos | Descartada: rompe «una persona y un clon por panel» y la clave de caché de F11-1 |

Arranque sin terminal: acceso directo del menú Inicio (lo crea el
instalador, `instalar/`) que ejecuta `tc2 panel --trabajo` en la carpeta de
usuario; el navegador lo abre `panel::navegador` con la URL y el token, que
en modo trabajo nunca se escribe en disco (decisión 9 de la adenda
TASK-246). Detección del tipo de carpeta en Rust (dueño `huella` +
`metricas::fuente::abrir`, que ya distingue `Rama20` y `Carpetas016`):
`vacía/sin git` → (a), `git sin tc2` → (b), `0.16` → (c), `tc2` → abrir.

Recorridos (cada paso = un hijo de `tc2`; ✋ = con Hello):

- **(a) Proyecto nuevo**: nombre, carpeta, plataforma → `tc2 proyecto crear`
  (nueva: `git init`, operación de plataforma `crear-repo` con el token de
  la persona leído en el hijo como en `presencia`, primer push) → `tc2 init`
  ✋ (crea rama de estado y `personas.yml` con la persona como
  responsable) → instalar la App del agente (el panel abre la URL de la App
  y sondea con `tc2 doctor`) → consola con «propón el roadmap» → borrador de
  `import` (1.5) → «Dar de alta» → Bandeja.
- **(b) Existente sin tc2**: «Abrir carpeta» → `tc2 init --simular`
  (plan como dato, se pinta) → `tc2 init` ✋ → consola «lee el repo y propón
  backlog» → borrador → `import`. El hito de decisiones (F1-18) se ofrece
  como tarjeta en la Bandeja (`tc2 hito`, no implementado).
- **(c) Legacy 0.16**: detectado por `Carpetas016` → `tc2 actualizar
  --simular` (se pinta el plan y su hash) → «Migrar» ✋ = `tc2 actualizar
  --plan <hash>` → el PR de la cadena lo abre el hijo con el token de la
  persona → informe ampliado y hito de decisiones (F1-18) en la Bandeja.
  Choca con la TASK-218 («ocultar la migración de la referencia y las
  guías»): la entrada (c) solo aparece cuando la detección da 0.16, sin
  texto de guía.
- **(d) Unirse por invitación**: en Inicio, «Unirme» lista las invitaciones
  pendientes de la plataforma (operación nueva `leer-invitaciones` con el
  token de la persona) → «Unirme» = aceptar invitación + `git clone` en la
  carpeta elegida + `tc2 init` (idempotente: en un proyecto ya iniciado
  solo hace lo local) + identidad + **alta de la clave Hello**:
  `ssh-keygen -t ecdsa-sk` del System32 (el gesto lo pide el SO) y subida
  de la `.pub` **por la web** (el panel abre la página de claves de firma):
  el panel no pide el scope `admin:ssh_signing_key`, que Carlos revocó a
  propósito el 2026-12-25 (adenda TASK-245, «El token no es la
  confirmación»); después `doctor` comprueba que la clave está y es `-sk`.

### 1.8 Invitación, papeles y baja

- **Papel**: campo nuevo `papel: responsable | miembro` en
  `.taskcode/personas.yml` (por defecto `miembro`; al menos un
  responsable). `EntradaCruda` tiene `#[serde(deny_unknown_fields)]`
  (`plataforma/personas.rs:75-88`): un tc2 sin el campo rechaza la lista
  entera. Por eso **debe entrar antes de la 2.0.0** (hoy solo hay
  `0.1.0-rc.1` instalados). Alternativa descartada: deducir el papel del
  permiso de la plataforma (admin) en cada lectura: exige red y token en
  lecturas que hoy son locales.
- **Orden nueva `tc2 personas`**: `invitar <login> ✋` (resuelve `id`,
  añade la entrada en una rama + PR, porque `personas.yml` está bajo
  CODEOWNERS y cambiarla exige PR aprobado, F1-6 decisión 3; y la operación
  de plataforma `invitar-colaborador`), `baja <login> ✋` (PR que la quita,
  `quitar-colaborador`, y `liberar` de sus tareas en curso con la causa
  `baja`, que hoy no existe: `liberar` exige días sin actividad o al dueño),
  `listar`. Solo un responsable: la exige el hijo leyendo `personas.yml` de
  la base, no el panel.
- Panel: Acción > Proyecto (personas, papeles, invitar, baja, puertas,
  configuración).

---

## 2. Qué se extiende y qué se crea

| Pieza | Se extiende (existe) | Se crea |
|---|---|---|
| Pestañas | `web/src/App.vue`, `Dashboard.vue`, `Planificacion.vue`, `i18n.js` | `familias/*.vue`, componentes de Acción con carga diferida |
| Contrato | `panel::datos::componer`, `pendiente_de_ti[]` | `decisiones[]`, `reparto`, `actividad[]`, `personas[]{login, papel}` (aditivos, cada uno con dueño) |
| Servidor | `servidor.rs` (`responder`, rutas, `MAX_CUERPO`), `trabajo.rs` | rutas `/api/v1/consola*`, `/api/v1/tareas/<id>/plan`, `/api/v1/inicio*` (lanzadera) |
| Acción | `panel::accion::Verbo`, `ejecutar`, `Lanzador` | variantes nuevas; `panel::consola` (hijo `claude`) |
| Confirmación | `presencia::Desafio` (lista `tarea=<id> version=<v>`), `MAX_LOTE`, `tomar_confirmacion` | `Desafio` con verbo abierto y hash de respuestas; `--confirmar so` en `approve --pedir-cambios`, `dependencias`, `reasignar`, `liberar`, `confiar`, `personas`, `init`, `actualizar --plan` (hoy varias exigen `TC2_TOKEN_PERSONA` «en su terminal», `docs/referencia.md:128,136`) |
| Clasificación de puertas | `auto::puerta_de` | puertas `eleccion`, `troceo`, `ronda-extra`, `hito` |
| Plan | `plan guardar`, `Plan-Blob`, `Aprobar::con_version` | `decisiones.yml` / `respuestas.yml` en `planificacion/`; `approve --elecciones`, `--troceo` |
| Reparto | `grafo` (DAG, ciclos), `estimacion` (medianas), `solape.rs`, `reasignar` | módulo `reparto` (`repartir`), campo `zonas` en el plan, `next --personas N` |
| Personas | `plataforma/personas.rs`, `init` | `papel`; orden `tc2 personas`; ops de plataforma `crear-repo`, `invitar-colaborador`, `quitar-colaborador`, `leer-invitaciones`, `aceptar-invitacion` |
| Proyecto | `init`, `migrar.rs` (`actualizar`), `huella`, `fuente::abrir` | lanzadera (`tc2 panel` sin proyecto), registro de proyectos de usuario, `tc2 proyecto crear` |
| Actividad | `transcripcion.rs`, `progreso::calculo`, `estado.json` de F1-17 | `actividad[]` (sesiones vivas y su fase), Trabajo > Actividad |

---

## 3. Límites que cruza

1. **Contrato JSON v1**: todo aditivo (`decisiones`, `reparto`,
   `actividad`, `personas`), sin subir `version`; cada campo con dueño en una
   adenda de F11-1.
2. **Garantía del modo lectura (F11-1)**: no cambia; consola, editor que
   guarda, lanzadera con acciones: solo en `--trabajo`. Lo que sí cambia es
   la frase «arranque en un directorio sin proyecto: error» → adenda
   (lanzadera).
3. **Contrato de salida (ADR F1-4)**: no admite resultados nuevos (ya lo
   sufrió la TASK-246, decisión 6): los verbos nuevos usan `ok/rechazada`
   con `motivo`.
4. **Formato de tarea (F1-9)**: ficheros nuevos de planificación
   (`decisiones.yml`, `respuestas.yml`) y campo `zonas` (F1-17 p.11 ya lo
   anunciaba) → adenda F1-9.
5. **`personas.yml`** (F1-6 decisión 3, `deny_unknown_fields`): `papel` es
   un cambio de esquema; antes de la 2.0.0 o con paso de la cadena de
   `actualizar` (F1-12).
6. **Lista cerrada de operaciones del puerto `Plataforma`** (F1-6 tabla de
   identidades; F1-13): cinco operaciones nuevas, todas solo con la
   identidad `persona`, y su correspondencia en GitLab → adenda F1-6/F1-13.
7. **RR-04 y `--confirmar so`**: de dos órdenes (`approve`, `finish`) a
   todas las de persona; las que hoy exigen `TC2_TOKEN_PERSONA` en un TTY
   ganan el camino Hello. Es el mayor cambio de superficie de la garantía:
   adenda propia de F11-1/F1-6.
8. **Contrato con Claude Code** (nuevo): opciones de la CLI
   (`--input-format stream-json`, `--resume`, `--permission-mode`) y la
   forma de su transcripción pasan a ser una dependencia externa versionada
   de tc2 → comprobación de versión en `doctor`.
9. **`CLAUDE.md` regla 6** (ficheros de `import` fuera del repo): los
   borradores van a la carpeta de usuario, no a `.git/taskcodetwo/`.
10. **TASK-218** (migración oculta): la entrada (c) la vuelve visible en el
    panel cuando se detecta 0.16.
11. **Instalador** (F1-14): acceso directo del menú Inicio.

### Lista de tareas en orden

Núcleo de una persona, **antes de la 092** (la 092 es el piloto final en
TaskCodeTwo con una persona: debe poder hacerse desde el panel):

| # | Tarea nueva (propuesta) | Depende de | Absorbe |
|---|---|---|---|
| 1 | Pestañas en tres familias; Acción diferida y ausente en lectura | — | — |
| 2 | `--confirmar so` general: `Desafio` con verbo, `approve --pedir-cambios`, `dependencias`, `reasignar`, `liberar`, `confiar`; `Verbo` y `POST /trabajos` ampliados; `finish` por `POST` N=1 | 1 | TASK-258, TASK-259 |
| 3 | Decisiones estructuradas: `decisiones.yml`, `approve --elecciones/--troceo`, `ronda-extra --confirmar so`, `auto::puerta_de` y `decisiones[]` (adenda F1-9) | 2 | TASK-261 (criterio 2) |
| 4 | Bandeja de decisiones en Acción, con contador y `dialogos_esperados` | 2, 3 | TASK-260 (lote y cara) |
| 5 | PoC mínima de la consola: `claude -p` stream-json desde `std::process` en Windows, suscripción sin `ANTHROPIC_API_KEY`, `--resume`, `dontAsk` | — | — |
| 6 | Consola del agente (`panel::consola`, rutas, UI) y Trabajo > Actividad del agente | 1, 5 | — |
| 7 | Editor de plan (`GET …/plan`, editor, «Guardar mi versión») | 1, 4 | — |
| 8 | Nueva tarea por intención (borrador en carpeta de usuario → `import`) | 6 | — |
| 9 | `zonas` en el plan, módulo `reparto`, `next --personas N`, campo `reparto` | — | — |
| 10 | Acción > Asignar (propuesta, avisos, lote de `reasignar` ✋) | 2, 9, 134 | parte de 134 |
| 11 | Lanzadera: `tc2 panel` sin proyecto, registro de proyectos, acceso directo | 1 | — |
| 12 | Entradas (b) y (c) desde la lanzadera (`init`, `actualizar` con ✋) | 2, 6, 8, 11 | — |
| 13 | Entrada (a): `tc2 proyecto crear`, op `crear-repo`, App | 12 | — |

Equipo, **tras la 2.0.0** (recomendado; el piloto con dos personas es el de
Topoplanet, que la 092 ya pasa a después de la 2.0.0):

| # | Tarea nueva | Depende de |
|---|---|---|
| 14 | `papel` en `personas.yml` (**el campo sí antes de la 2.0.0**, solo el esquema) | — |
| 15 | `tc2 personas invitar/baja/listar` y ops de plataforma; Acción > Proyecto | 2, 14 |
| 16 | Entrada (d) «Unirme» con alta de la clave Hello | 11, 15 |

Alternativa: todo antes de la 2.0.0 (retrasa la release por funciones que no
pueden pilotarse con una sola persona).

Cómo cambian las existentes:

- **TASK-133** (Dashboard): pasa a la familia Información; añade «sin
  ningún control que cambie nada» y el filtro por persona e hito dentro de
  la familia. Depende de la tarea 1. Los criterios de la TASK-213 siguen.
- **TASK-134** (Planificación): se parte en lectura (Trabajo >
  Planificación por persona: camino libre, esperas, sin asignar, `V-carga`)
  y la tarea 10 (Asignar). El criterio «avisa si espera a una tarea de otra
  persona» pasa a salir de `reparto.esperas[]`. Depende de la tarea 9.
- **TASK-135** (Proyección): a la familia Información; sin cambio de fondo.
- **TASK-136** (E2E): suma las tres familias, que en lectura no exista la
  familia Acción (DOM y 405), la Bandeja con los dobles de la TASK-245, la
  consola con un `claude` doble y las cuatro entradas con plataforma doble;
  depende también de 4, 6, 7, 8, 10, 12.
- **TASK-223**: sigue `descartada` (la sustituyeron 244-246); su sitio lo
  ocupa la tarea 4. No se reescribe: se cita en el ADR como antecedente.
- **TASK-092**: nuevo criterio «el piloto se hace desde el panel, sin
  terminal, salvo instalar tc2»; depende de 1-13 y 136.
- **TASK-072**: sin cambio de criterios; hereda el orden por la 092; el
  changelog recoge el puesto de trabajo y la nota de `papel`.

---

## 4. La decisión de diseño que más me preocupa

**Quién es el padre del agente de la consola y dónde vive la verdad de la
conversación.**

Todos los hijos que lanza hoy el panel son **cortos y de tc2**: un `approve`
o un `finish` con plazo (`PLAZO_BASE` 420 s), cuya verdad queda en la rama de
estado; si el panel muere, la bandeja se recalcula y no se pierde nada
(decisión 11 de la adenda TASK-246). La consola rompe las dos cosas: es un
proceso **largo** y **de otro programa**, con estado propio (la sesión) que no
está en la rama de estado. Si el panel la tiene como hijo con tuberías y en
memoria, cerrar la pestaña del terminal o reiniciar el panel mata la sesión a
mitad de una implementación, o la deja huérfana escribiendo en un worktree
sin nadie que la vea; y si el panel guarda la conversación, tc2 pasa a ser
dueño de un segundo registro que duplica la transcripción que ya escribe
Claude Code (Regla 4D, Duplicación).

Recomendación: el panel **no es dueño de la sesión, solo su ventana**. La
verdad es la transcripción `.jsonl` de Claude Code (que `transcripcion.rs`
ya sabe localizar y leer); el panel guarda solo `{sesion_id, tarea, cwd}` en
la carpeta propia de la común; al reabrir, retoma con `--resume <id>` y pinta
el histórico desde la transcripción. Un hijo vivo se corta solo por petición
de la persona («Parar») o al cerrar el panel con aviso previo, nunca por un
plazo fijo. Esto depende de dos cosas **no verificadas** que la PoC de la
tarea 5 debe medir antes de comprometer el diseño: que `--resume` en modo
`stream-json` continúe la misma sesión en Windows y que la transcripción
tenga todo lo que la consola enseña (mensajes, herramientas y permisos
negados). Si alguna falla, la alternativa es mantener la sesión viva como
proceso independiente del panel (lanzado desacoplado y conectado por un
fichero de entrada/salida en la carpeta propia), que es más complejo y es la
razón por la que la PoC va antes que la consola.
