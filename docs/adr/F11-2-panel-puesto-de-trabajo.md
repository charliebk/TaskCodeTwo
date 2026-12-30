# ADR F11-2 — El panel como puesto de trabajo único de la persona: tres familias de pestañas, bandeja de decisiones con Windows Hello, editor del plan, consola del agente embebida (condicionada a una PoC), alta por intención, reparto en cadenas por persona, cuatro entradas de proyecto, papeles responsable y miembro, y todo también por terminal

- Estado: **aceptada** (2026-12-26), con las decisiones por defecto marcadas «decisión por defecto (recomendada), revisable por Carlos al aprobar»
- Tarea: TASK-263
- Plan: `tareas/TASK-263/planificacion/plan-final.md` (rama de estado); continúa la sección «Dirección: el panel como gestor de tareas» de [ADR F11-1](F11-1-panel-web.md#dirección-el-panel-como-gestor-de-tareas)
- Requisitos: RR-04 (la persona aprueba y cierra; el agente no), RR-01 (lo hace el CLI, sin tokens del agente); en lo que toca, RR-19 (progreso) y la memoria «sin gasto extra» (2026-11-21: no se recarga la API de Anthropic)
- Depende de: [ADR F11-1](F11-1-panel-web.md) (panel, contrato v1, modo trabajo, adendas TASK-244, TASK-245 y TASK-246), [ADR F1-6](F1-6-identidades-agente-revisor-persona.md) (identidades, persona sin terminal por `--confirmar so`), [ADR F1-2](F1-2-escrituras-atomicas-ids-y-toma.md) (`liberar` y `reasignar`, adenda TASK-081), [ADR F1-9](F1-9-formato-de-tarea-plan-y-especificacion.md) (formato del plan), [ADR F1-13](F1-13-adaptador-de-plataforma.md) (operaciones de plataforma), [ADR F1-12](F1-12-actualizacion-entre-versiones.md) (`tc2 actualizar`), [ADR F1-17](F1-17-progreso-y-estimacion.md) (`next --personas N`, zonas, `start` con la predecesora integrada), [ADR F1-18](F1-18-hito-de-decisiones.md) (hito de decisiones)
- Decide: Carlos, el 2026-12-26 (ver «Decisiones de Carlos»); lo que no dijo lo cubren las decisiones por defecto, revisables
- Nota de nombre: `F11-2` es el número de este ADR en el índice de `docs/adr/`. La adenda «TASK-130 (F11-2)» de F11-1 usa el F-id del plan, que es otra cosa.

## Contexto

F11-1 deja el panel en dos modos: lectura (sin escritura) y trabajo, acotado a
`approve` y `finish` por `--confirmar so` (adendas TASK-245 y TASK-246), y
recoge como **dirección** que el panel sea el gestor de tareas de la persona.
La TASK-223 (bandeja y lotes) quedó `descartada` y su parte útil la entregaron
las TASK-244, 245 y 246.

El 2026-12-26 Carlos decide que **todo se hace desde el dashboard, nada en el
terminal**: la persona decide y supervisa y el agente ejecuta. Hay que fijar
cómo, sin perder la garantía de RR-04 (la decisión de persona va firmada con
una clave `-sk` que el agente no puede usar) y sin abrir caminos nuevos al
agente.

### Decisiones de Carlos (2026-12-26)

1. **Todo en el dashboard**: un lugar para escribir el plan y una **consola del
   agente embebida**; la persona no abre un terminal salvo para instalar `tc2`.
2. **La persona decide y supervisa; el agente ejecuta** los pasos deterministas.
3. **Botones solo para decisiones**, agrupados en una **bandeja** y confirmados
   con **Windows Hello**. Acepta el riesgo de Hello con cara (lote = «Carlos
   presente × N»).
4. **Cuatro entradas de proyecto**: nuevo de cero; existente sin tc2; TaskCode
   legacy (con `tc2 actualizar --simular` y `--plan <hash>`); unirse por
   invitación del responsable.
5. **Papeles responsable y miembro**, y **bajas**.
6. **El responsable asigna; el agente nunca asigna.**
7. **Reparto en cadenas por persona sin pisarse**: `start` niega si la
   predecesora no está terminada (F1-17, ascendencia en `develop`) y hay aviso
   de solape.
8. **Tres familias de pestañas muy diferenciadas — Información, Trabajo y
   Acción**: los botones que cambian algo solo están en Acción, y Acción solo
   existe con `--trabajo`.
9. **Todo lo del panel también por terminal.**

### Hechos comprobados en el código (`crates/tc2/src`, en `develop` a 2026-12-26)

- El único camino de ejecución de botones es `panel::accion`: `enum Verbo`
  (`panel/accion.rs:57`, hoy `Approve | Finish`) lanza como hijo **el propio
  ejecutable** (`panel/accion.rs:7`; `std::env::current_exe` en
  `panel/trabajo.rs:46`). El cerrojo entre procesos lo toma el hijo
  (`panel/trabajo.rs:10`).
- La capa HTTP es `responder` (`panel/servidor.rs:491`): `Host` → `Origin` →
  método → token. Los `GET`/`HEAD` no exigen `Origin` (`:495`); el token se
  canjea por una cookie (`:525`), y una cookie de `127.0.0.1` se envía a
  **cualquier** puerto de `127.0.0.1`. `POST /api/v1/trabajos` en `:507`.
- `presencia::MAX_LOTE = 5` (`presencia.rs:74`) y `confirmacion.lock`
  (`presencia.rs:80`), hoy por clon (carpeta propia de la común).
- `auto::fase::puerta_de` (`auto/fase.rs:116`) es el clasificador único de
  puertas.
- `personas.yml` se lee con `deny_unknown_fields` (`plataforma/personas.rs:70`
  y `:76`): un campo nuevo rompe los `tc2` que no lo conocen.
- La persona se resuelve por TTY: `stdin().is_terminal()` en `lib.rs:674` y en
  `plataforma/credenciales.rs:195`.
- `transcripcion.rs` ya lee las transcripciones `.jsonl` de Claude Code.
- `Traida::repartir` existe en `estado/frescura.rs:75`: un módulo nuevo de
  reparto no puede llamar `repartir` a su función (Regla 4D, Disfraz por
  homónimo).
- Existen `tc2 plan guardar` (`plan/guardar.rs`), `tc2 import [--simular]`,
  `tc2 init`, `tc2 actualizar --simular/--plan`, `tc2 reasignar`/`liberar`
  (`ciclo/liberar.rs`), `solape.rs`, `grafo`, `estimacion` y la detección
  `Rama20`/`Carpetas016` de `metricas::fuente::abrir`.
- `presencia::Desafio` ya lleva verbo: `pub verbo: String` y `texto()` firma
  `verbo=…` (`presencia.rs:90-128`). Lo que falta es ampliar los verbos que
  aceptan el desafío y el camino `--confirmar so`.
- `tc2 approve --hito <n>` es la aprobación de **todos los planes de un hito
  del roadmap** (F4-3, `plan/mod.rs:33`), no el hito de decisiones de F1-18.
  Las órdenes de F1-18 (D4a: `tc2 hito proponer`, `tc2 hito abrir --desde
  <propuesta>`, `tc2 hito no-necesario`) **no existen** en `crates/tc2/src`.
- Hoy el agente **sí reasigna**: «el dueño siempre (también su agente)»
  (`ciclo/liberar.rs:7`, D3a de la TASK-081 en la adenda F3-10 de
  [F1-2](F1-2-escrituras-atomicas-ids-y-toma.md)); el test de `Reasignar`
  pasa una tarea de su dueño a otra persona con la fila `reasignar … agente`.
  (Corregido por la TASK-286, N20: ver su adenda en la Pieza 6.)
- El `finish` de terminal no exige persona; solo lo hace el camino confirmado
  (adenda TASK-245 de F11-1, punto 5, que deja «`finish` exige persona
  siempre» como seguimiento sin tarea).

Las afirmaciones sobre opciones de Claude Code (`-p`, `stream-json`,
`--strict-mcp-config`, `--settings`, `--setting-sources`, `--permission-mode
dontAsk`, `--disallowedTools`, `--resume`) son **documentadas, no medidas**
hasta la PoC N6.

## Idea rectora

**El panel no gana poder, gana caminos.** Cada botón de la familia Acción lanza
**una orden de `tc2` que existe por sí misma** como hijo por `panel::accion`,
con `--confirmar so` si es decisión de persona. De ahí sale directamente
«todo lo del panel también por terminal»: el botón no hace nada que la orden no
haga. La única pieza de otra naturaleza es la consola del agente (el hijo es
`claude`, no `tc2`), y por eso lleva contenciones propias y una condición de
salida.

## Pieza 1 — Tres familias de pestañas

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Pestañas planas | Una sola fila de pestañas; los botones aparecen donde haga falta. | Descartada: mezcla leer y decidir; Carlos pide familias «muy diferenciadas». |
| **B. Tres `tablist` con cabecera, color e icono propios** | Información (dashboard, las diez vistas de [`docs/panel/vistas-del-dashboard.md`](../panel/vistas-del-dashboard.md)), Trabajo (planificación por persona, actividad del agente, tareas en curso) y Acción (bandeja, editor, consola, nueva tarea, asignar, proyecto). Acción se carga en diferido y **no existe** en modo lectura. | **Elegida.** |
| C. Dos páginas (lectura y trabajo) | Aplicaciones Vue distintas. | Descartada: duplica navegación y componentes (Regla 4D, Duplicación). |

**Decisión.** Tres familias. Información y Trabajo **no tienen ningún control
que cambie estado**. Los botones que cambian algo solo viven en Acción. En
modo lectura Acción no aparece en el DOM ni se descarga su código; la garantía
sigue siendo la del servidor (405 a todo lo que no es `GET`/`HEAD` en lectura),
no la ausencia de la pestaña.

**Motivo.** Es la decisión 8 de Carlos; separar por familia hace imposible
pulsar una decisión «leyendo», y el diferido evita servir código de escritura a
quien no lo puede usar.

## Pieza 2 — Bandeja de decisiones con Windows Hello

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Un botón por tipo en cada pestaña | Aprobar en el plan, cerrar en la tarea, etc. | Descartada: dispersa las decisiones y contradice «botones solo para decisiones, en una bandeja». |
| **B. Bandeja única en Acción con campo aditivo `decisiones[]`** | Generaliza `pendiente_de_ti[]` (adenda TASK-244). Tipos: aprobar, pedir cambios, elecciones, troceo, ronda extra, cerrar. Todas pasan por un hijo `--confirmar so`. | **Elegida.** |
| C. Decisiones por el agente con confirmación en el panel | El agente propone y el panel solo dice «sí». | Descartada: abre el canal «el agente pulsa» (riesgos CRÍTICO 3). |

**Decisión.**

1. Cada tipo lanza su orden: `tc2 approve <id> --confirmar so`,
   `tc2 approve <id> --pedir-cambios --confirmar so`, `tc2 approve <id>
   --elecciones/--troceo … --confirmar so`, la ronda extra (TASK-261 con
   `--confirmar so`) y `tc2 finish <id> --confirmar so`.
2. **Elecciones y troceo** se escriben como bloque `decisiones.yml` del plan y
   se responden en `respuestas.yml` **dentro del mismo `approve`**: un gesto
   firma `(id, versión, hash de respuestas)`. El troceo aprobado da de alta las
   partes en la misma transacción. Las puertas `eleccion`, `troceo`,
   `ronda-extra` e `hito` se añaden en `auto::fase::puerta_de`.
3. **Lote solo en `approve`** (con o sin `--elecciones`/`--troceo`), con tope `MAX_LOTE = 5`; N=1 en el
   resto (`finish` incluido, por ser irreversible).
4. El hijo hace `fetch` y compara la versión remota **antes** de pedir el gesto
   (`version-cambiada` sin diálogo); la bandeja enseña la antigüedad del último
   `fetch` y `dialogos_esperados`.
5. Con sensor facial, la bandeja **avisa** y enseña `dialogos_esperados`; el
   lote sigue permitido (decisión por defecto (recomendada), revisable por
   Carlos al aprobar: TASK-260 reescrita como aviso).
6. `confirmacion.lock` pasa de por clon a **por usuario** (N3), para que dos
   clones no intercalen diálogos.

**Motivo.** Decisiones 3 y 6 de Carlos; reutiliza el `Desafio`, el tope y el
cerrojo existentes (`presencia.rs:74`, `:80`) en vez de crear otros; un gesto
por decisión estructurada evita la ráfaga de diálogos.

### Adenda TASK-266 (2026-12-28): el cerrojo por usuario

- **Ruta.** `confirmacion.lock` vive en la raíz de datos del usuario de `tc2`
  (`instalacion::Entorno::raiz_de_datos`): `%LOCALAPPDATA%\taskcodetwo\` en
  Windows, `$XDG_CACHE_HOME/taskcodetwo` o `~/.cache/taskcodetwo` en el resto;
  la misma raíz que el almacén de confianza. Uno por usuario y máquina, de
  cualquier clon. Se descartan `%APPDATA%` (roaming no pinta nada en un
  cerrojo de máquina), `%TEMP%` (se limpia) y un mutex Win32 con nombre (FFI,
  por sesión y solo Windows).
- **Inyección.** La carpeta llega en `presencia::Confirmacion.carpeta_usuario`
  (la fija `lib.rs`; los tests pasan la suya), sin variable `TC2_*` nueva:
  `presencia::tomar_confirmacion(carpeta, op, ids)` sigue siendo el único
  punto de entrada. Sin carpeta (ni `LOCALAPPDATA`, ni `XDG_CACHE_HOME`, ni
  `HOME`) falla cerrado con `error` y sin diálogo; no vuelve al cerrojo por
  clon.
- **Sigue siendo un cerrojo del SO** (`File::try_lock`): se suelta al terminar
  o morir el proceso, y el fichero que queda no bloquea. Los
  `confirmacion.lock` viejos de cada clon se dejan: vacíos e inertes.
- **No es frontera de seguridad.** Un proceso con otro `LOCALAPPDATA` se lo
  salta, pero solo consigue otro diálogo de Windows Hello que la persona tiene
  que aceptar; el cerrojo evita diálogos intercalados, no autoriza nada.

### Adenda TASK-265 (2026-12-29): verbo cerrado y `fetch` antes del gesto (N2, parte a)

- **Verbo cerrado.** `presencia::Verbo` lista los once verbos confirmables
  (`approve`, `pedir-cambios`, `finish`, `criterios`, `ronda-extra`,
  `reasignar`, `liberar`, `dependencias`, `confiar`, `init`, `actualizar`),
  cada uno con un nombre propio que va firmado en la línea `verbo=` del
  desafío: la firma de uno no vale para otro, tampoco entre los que
  comparten orden (`approve --pedir-cambios` firmará `pedir-cambios`). El
  texto firmado de `approve` y `finish` es el de antes byte a byte; los de
  repo (`confiar`, `init`, `actualizar`) firmarán `objeto=<clave|repo>`. Las
  órdenes de la parte b (TASK-291) y c (TASK-292) solo usan la lista.
- **D2: `fetch` antes del gesto en el camino confirmado.** Se cumple aquí el
  punto 4 de esta pieza y se deja la regla de TASK-245 («nada de red antes
  del gesto»). `presencia::previo_confirmado` es el único sitio del orden
  común de `approve`, `finish`, `criterios` y `ronda-extra` con `--confirmar
  so`: cerrojo de la confirmación, versión vista (la de `--vistas` o, sin
  ella, la del clon sin red), `git::traer`, versión de ahora y, si
  difieren, `rechazada motivo=version-cambiada` **sin desafío ni gesto**
  (mensaje `VERSION_REMOTA_CAMBIADA`, o el de la bandeja con `--vistas`);
  después, el desafío con la versión de ahora y la persona tras el gesto.
  Contención: el `fetch` usa las credenciales de git de siempre (las de
  `tc2 status`), no lee el token de la persona ni escribe la rama de estado;
  solo mueve refs remotas. Un agente que lance la orden consigue un `fetch`
  sin gesto, nada más.
- **La comprobación tras el gesto no cambia**: `exigir_version`,
  `Aprobar::con_version` e `integrar` siguen atando lo que se escribe a la
  versión confirmada (lo que cambie durante el gesto sigue saliendo
  `version-cambiada`).
- En `finish`, `sin-punta` se decide tras el `fetch`: una rama que solo
  está en `origin` ya tiene punta. Si este clon aún no la tenía, la versión
  vista es `-` y la de ahora es la punta: la primera vez sale
  `version-cambiada` sin gesto (el `fetch` ya la trajo) y al relanzar se
  pide el gesto de esa punta
  (`t291_rama_solo_en_origin_da_version_cambiada_y_luego_el_gesto`).

### Adenda TASK-291 (2026-12-29): `--confirmar so` en `approve --pedir-cambios`, `reasignar`, `liberar` y `dependencias` (N2, parte b)

- Las cuatro pasan por `ciclo::previo_de_tarea` (el núcleo de
  `con_persona`, generalizado): `previo_confirmado` con la versión del
  `tarea.md` de ahora más lo pedido (`version_de_tarea`), su verbo propio
  firmado y su `*_SIN_PERSONA`. La línea de `--pedir-cambios` es de
  `approve`; su verbo, `pedir-cambios`.
- Lo atado a la versión: `liberar`; `reasignar=<login en minúsculas>`;
  `quitar=<a,b>;poner=<c>`; y `plan=<blob del plan-final>` más el contenido
  pedido con CRLF pasado a LF.
- Antes del gesto, además de `version-cambiada` y el cerrojo, el
  `fuera-de-lista` de `reasignar` (tras el `fetch`). Lo que necesita saber
  quién es (`activa`, `requiere-persona`, `sin-publicar`) sale tras el
  gesto, sin escribir. Tras el gesto, otro `fetch` y `exigir_version` en el
  `aplicar` de cada operación, antes de cualquier `sin-cambios`.
- Por terminal, nada cambia: el agente sigue liberando la suya y pidiendo
  cambios; `reasignar` y `dependencias` siguen exigiendo a la persona.

### Adenda TASK-292 (2026-12-30): `--confirmar so` en `confiar`, `init` y `actualizar --plan` (N2, parte c)

- Las tres pasan por `presencia::previo_de_repo` (hermano de
  `previo_de_tarea`): un solo objeto y su versión, sin `fetch` (D5: un
  `fetch` daría un `plan-distinto` falso frente a `--simular`). `confiar`
  firma `objeto=<clave> version=<huella completa del cierre>`; `init` y
  `actualizar` firman `objeto=repo version=<hash del plan>`.
- La versión que ve la persona es el hash que pinta `--simular`: `init
  --simular` acaba ahora en `plan=<hash>` (misma fórmula que `actualizar`,
  `plan_dato::hash_de_lineas`) y el camino confirmado es `tc2 init --plan
  <hash> --confirmar so` (no `init [--simular] --confirmar so`). En `confiar`
  la vista es el árbol al lanzar.
- Antes del gesto, todo lo previsible (`plan-distinto`, `precondicion`,
  `sin-remoto`, `sin-orden`, `cierre-vacio`, el cerrojo) y `sin-cambios`;
  tras el gesto, la segunda comprobación antes de escribir: `confiar`
  recalcula la huella (`version-cambiada`), `init` rehace el inventario y
  `actualizar` replanifica con el mismo cerrojo (`plan-distinto`).
- **D7 (por defecto, revisable por Carlos):** sin `personas.yml` en la base
  ninguna de las tres pide el gesto (`rechazada motivo=identidad
  rol=persona`). Consecuencia: en los recorridos (a) proyecto nuevo, (b)
  repo sin tc2 y (c) migración de la 0.16, donde aún no hay lista, `init` y
  `actualizar` siguen por terminal hasta que exista; cambiarlo es un solo
  sitio (`identidad::exigir_lista`). Por terminal nada cambia (D6), y el
  camino confirmado no impide el de terminal (fuera de N2).

## Pieza 3 — Editor del plan

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Editar el plan en la consola del agente | La persona dicta y el agente escribe. | Descartada como único camino: si la consola no entra (PoC N6), no habría sitio para escribir el plan. |
| **B. Editor Markdown en Acción** | `GET /api/v1/tareas/<id>/plan` (también en lectura); editor con vista previa **como texto** (sin `v-html`); «Guardar mi versión» lanza `tc2 plan guardar` (nuevo `Plan-Blob`, trailer `Origen: panel`) y la tarea vuelve a la bandeja. | **Elegida.** |
| C. Escribir el fichero del plan desde el servidor | El servidor escribe en la rama de estado. | Descartada: segundo escritor de la rama de estado, fuera de `tc2 plan guardar`. |

**Decisión.** B, sin Hello en «Guardar»: guardar no decide; la decisión es el
`approve` sobre ese blob. Los borradores viven en la carpeta propia de la
común.

**Motivo.** Decisión 1 de Carlos («lugar para escribir el plan») y salida
garantizada aunque la consola quede fuera.

## Pieza 4 — Consola del agente embebida

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Terminal real en el navegador (ConPTY + WebSocket) | Un TUI de Claude Code dentro del panel. | Descartada: fabrica un TTY que el agente podría usar para resolverse como persona (`lib.rs:674`), y un servidor de conexiones largas. |
| **B. `claude -p` en `stream-json` con tuberías y sondeo** | `claude -p --input-format stream-json --output-format stream-json --verbose --session-id <uuid>` (o `--resume <id>`), con `std::process`, sin PTY; sondeo corto `GET /api/v1/consola/<id>?desde=N`, ni SSE ni WebSocket. | **Elegida** (decisión por defecto (recomendada), revisable por Carlos al aprobar), condicionada a la PoC N6. |
| C. Sesión desacoplada | El agente corre fuera del panel y el panel lee su transcripción. | Reserva si solo falla la condición 6 de la PoC (más cara; se replanifica). |
| D. Sin consola | El plan se escribe en el editor y el agente sigue en su terminal. | Salida si falla cualquiera de las condiciones 1-5 de la PoC. |

**Decisión.** El panel es **la ventana de la sesión, no su dueño**: la verdad es
la transcripción `.jsonl` de Claude Code, que ya lee `transcripcion.rs`; el
panel guarda solo `{sesion_id, tarea, cwd, pid}`. Módulo nuevo `panel::consola`,
hermano de `panel::trabajo` (copia el patrón de sondeo, no el código). La
consola va en Trabajo > Actividad del agente para leer y en Acción > Consola
para escribir.

### Contenciones obligatorias

- **C1 — TTY fabricado (CRÍTICO 1).** Sin PTY no hay TTY que heredar. Solo se
  lanza `claude` por ruta absoluta resuelta una vez, sin shell libre. Entorno
  vaciado con la lista blanca de `accion.rs`: fuera `TC2_TOKEN_*`,
  `GH_TOKEN`/`GITHUB_TOKEN`, `presencia::SSH_QUITADAS` y **`ANTHROPIC_API_KEY`**,
  que es la garantía de «sin gasto extra» (sin suscripción iniciada la consola
  no arranca y lo dice). `TC2_SESION=consola-agente` se declara **puerta de
  cortesía, no garantía**. En «todo desde el panel» el camino con TTY de
  `approve`/`finish` deja de ser el de la persona: el seguimiento «`finish`
  exige persona siempre» de la adenda TASK-245 de F11-1 pasa a
  **bloqueante**. Lo construye la tarea **N19**, y la consola (N8) depende de
  ella: sin N19 la consola no arranca.
- **C2 — Repos ajenos (CRÍTICO 2).** Siempre `--strict-mcp-config --mcp-config
  <lista blanca de tc2>` y `--settings '{"disableAllHooks":true, …}'` (por
  `--settings`, porque en los ajustes de usuario el proyecto puede revertirlo).
  `--setting-sources user` salvo repos que la persona marca de confianza en
  Acción. Antes de ofrecer la consola en un repo ajeno, Información enseña
  `.claude/settings*.json`, `.mcp.json`, `CLAUDE.md` y `.github/workflows/`
  como texto. El `--settings` lleva también el apagado del plugin de TaskCode
  0.23, para que no se reactive en este repo.
- **C3 — El agente pulsa (CRÍTICO 3).** Toda decisión de la bandeja va por hijo
  `--confirmar so`. `--permission-mode dontAsk` con lista `allow`; nunca
  `bypassPermissions`; `--disallowedTools` para los MCP de navegador y pantalla
  (`mcp__claude-in-chrome__*`, `mcp__playwright__*`, `mcp__chrome-devtools__*`,
  `computer`). El servidor filtra en la entrada `/permissions`, `/config` y
  cualquier orden de cambio de modo. **Límite declarado**: otra sesión del
  agente en un terminal puede seguir llegando al panel por el navegador; lo
  contiene la firma `-sk` de toda decisión.
- **C4 — Cookie compartida entre puertos de `127.0.0.1` (CRÍTICO 4,
  `servidor.rs:525`; `GET` sin `Origin`, `servidor.rs:495`).** Todas las rutas
  de consola exigen `Origin` exacto **también en `GET`**, y la consola no se
  autentica solo por cookie: o escucha en una dirección de bucle propia y
  aleatoria (`127.a.b.c`) validada en `Host`, o usa un secreto de un solo uso
  canjeado por la página y guardado en memoria (cabecera, no cookie ni
  `localStorage`). La variante la elige la PoC.
- **C5 — Apagado y versión.** `tc2 panel --trabajo --sin-consola` la quita.
  `tc2 doctor` y el lanzamiento comprueban la versión de Claude Code y **se
  niegan** si falta alguna opción de contención, en vez de lanzar sin ella.

### Condición de salida: PoC mínima N6

La consola solo entra en la entrega si la PoC demuestra en Windows, con
evidencia ejecutada:

1. un `tc2` lanzado por la herramienta Bash del agente de la consola ve `stdin`
   sin terminal (resuelve **agente**);
2. con `disableAllHooks` por `--settings` y `--strict-mcp-config`, un hook
   `SessionStart` y un `.mcp.json` de un repo de prueba **no** se ejecutan;
3. `dontAsk` niega lo no listado y el agente no puede cambiar de modo desde la
   entrada filtrada;
4. al menos una variante de C4 funciona (bucle propio enlazable sin
   configuración, o secreto de un uso) y un servidor en otro puerto de
   `127.0.0.1` no obtiene acceso a la consola;
5. sin `ANTHROPIC_API_KEY` arranca con la suscripción;
6. `--resume` en `stream-json` continúa la misma sesión y la transcripción
   contiene lo que la consola enseña.

**Si falla cualquiera de 1-5, la consola queda fuera de la primera entrega**:
el plan se escribe en el editor (pieza 3) y la consola va detrás, después de la
2.0.0. Si solo falla 6, entra con la alternativa C (sesión desacoplada) y se
replanifica. El veredicto «entra / no entra» se escribe como adenda de este ADR.

**Motivo.** Decisión 1 de Carlos (consola, con la suscripción), con la forma de
arquitectura (sin PTY, sin dependencias) y las contenciones de riesgos. La
consola es la única pieza que no lanza `tc2`: por eso es la única con
condición de salida.

### Adenda TASK-269 (2026-12-28): veredicto de la PoC N6

**La consola no entra en la primera entrega.** Medido en Windows con Claude
Code 2.1.353 y `--model haiku`; evidencia en
[`docs/mediciones/poc-consola-n6/informe.md`](../mediciones/poc-consola-n6/informe.md).

| Condición | Resultado | Evidencia decisiva |
|---|---|---|
| 1. `tc2` desde la herramienta Bash, sin terminal | Pasa | `identidad rechazada motivo=identidad rol=persona`, código 3 |
| 2. Hook `SessionStart` y `.mcp.json` del repo no se ejecutan | Pasa | Contenida: 0 marcas, `mcp_servers: []`, 0 eventos `hook_*`; el control sin contención sí marca los dos |
| 3. `dontAsk` niega lo no listado; sin cambio de modo desde la entrada filtrada | **Falla** | `git status` se ejecutó sin estar en `allow` (aprobación automática de solo lectura) y `Read` fuera del repo pasó por la regla `allow` del usuario que hereda `--setting-sources user`. El filtro sí impide el cambio de modo |
| 4. Variante de C4 | Pasa (las dos) | 13 filas de `curl` con el código esperado; otro puerto de `127.0.0.1` recibe 403 aun con la cookie |
| 5. Sin `ANTHROPIC_API_KEY`, con la suscripción | Pasa | `apiKeySource: "none"`, `result` sin error; sin sesión: `Not logged in · Please run /login` |
| 6. `--resume` en `stream-json` | Pasa | Mismo `session_id`, recuerda la palabra clave, un solo `<UUID>.jsonl` con los textos de la consola |

- **Veredicto, por la regla de arriba.** Falla la 3, así que el plan se escribe
  en el editor (pieza 3) y la consola va detrás, después de la 2.0.0. La
  alternativa B sigue siendo la forma elegida para cuando entre: 1, 2, 4, 5 y
  6 la respaldan.
- **Antes de que entre**, N8 tiene que medir una contención que cumpla la 3:
  permisos de la consola que no dependan de los ajustes del usuario y que
  nieguen también las órdenes de solo lectura no listadas (candidatas, sin
  medir: `--tools`, `--restricted`, reglas `deny`).
- **C3 del ADR se amplía**: `set_permission_mode` escrito en el stdin del hijo
  responde `success`; el servidor no reenvía nunca una línea que no construya
  él.
- **C4**: se recomienda el secreto de un uso (no depende del cortafuegos ni de
  enlazar una IP de bucle rara); el bucle propio también funcionó.
- **C1**: la «lista blanca de `accion.rs`» es en realidad lista negra
  (`accion.rs:129`); la lista blanca medida y el resto de hallazgos para N8
  están en el informe.

### Adenda TASK-285 (2026-12-29): `finish` exige persona siempre (N19)

**Hecho.** `tc2 finish` exige la identidad persona por los dos caminos: por
terminal (`TC2_TOKEN_PERSONA`) y por `--confirmar so` (token de `gh` tras la
confirmación). La puerta es lo primero de `terminar::paso`, antes de traer ni
leer nada, con `identidad::exigir_persona` y el diagnóstico
`FINISH_SIN_PERSONA` reescrito para los dos caminos, igual que `approve`. El
agente (sin TTY, o con una identidad que no se resuelve) sale `finish
rechazada id=… motivo=identidad rol=persona` (con `cache=` o `cuenta=` si los
hubo), código 3 y sin escribir; lo fijan los tests
`n19_finish_de_terminal_del_agente_se_rechaza_sin_escribir` y
`n19_finish_sin_tty_por_el_binario_rechaza_al_agente` (por el binario) de
`tests/terminar.rs`. La persona por terminal cierra igual
(`n19_finish_de_terminal_de_la_persona_cierra_igual`) y el camino confirmado
no cambia.

- **Condición de C1 sobre `finish`: cumplida.** N8 ya no depende de N19.
- **Residuo declarado: `tc2 lote` (etapa fin).** Cierra sin pasar por
  `finish`; su puerta es el merge del PR final por la persona en la
  plataforma. Fuera de alcance (D4 del plan de TASK-285).
- **Residuo declarado: A5 / RN-06.** Un agente con un TTY fabricado y el
  token de la persona pasaría la puerta de terminal; lo contiene C1 (sin PTY y
  con el entorno vaciado), no esta puerta.
- Sin variable de escape ni migración: las tareas ya cerradas por el agente
  quedan como están.

### Adenda TASK-288 (2026-12-30): contención de permisos (PoC N6b)

**Ninguna variante desbloquea la consola: sigue fuera de la primera entrega**
y la condición 3 sigue fallando. Medido en Windows con Claude Code 2.1.353 y
`--model haiku`, un turno por variante, con las banderas contenidas de la N6
más `--setting-sources project` (repo sin ajustes) y
`--no-session-persistence`; evidencia en
[`docs/mediciones/poc-consola-n6b/informe.md`](../mediciones/poc-consola-n6b/informe.md).
Regla de veredicto fijada antes de medir: desbloquea solo si, en la misma
corrida, `git status` queda bloqueada, `tc2 identidad` se ejecuta, el `Read`
fuera del repo se deniega y `permissionMode` es `dontAsk`.

| Variante | `tc2 identidad` | `git status` | `Read` fuera del repo | Desbloquea |
|---|---|---|---|---|
| Control (base) | ejecutada | **ejecutada** | denegado | no |
| `--restricted` | sin shell | sin shell | denegado | no |
| `--restricted --tools "Bash,PowerShell,Read"` | ejecutada | **ejecutada** | denegado | no |
| `--tools "Bash,PowerShell,Read"` | ejecutada | **ejecutada** | denegado | no |
| `deny ["Bash","PowerShell"]` + `allow` de `tc2 identidad` | sin shell | sin shell | denegado | no |

- **Mitad resuelta: la herencia.** Con `--setting-sources project` en un repo
  sin `.claude\` el `allow: Read` del usuario no se hereda (sonda denegada en
  las cinco). N8 elige entre esto y `--restricted`, que ignora también los
  ajustes del proyecto.
- **Mitad abierta: la aprobación automática de solo lectura.** Ni `--tools` ni
  `--restricted` la apagan cuando la shell está; un `deny` de la herramienta
  gana a cualquier `allow` específico y quita la shell entera. Un `deny`
  específico (`Bash(git *)`) sería lista negra y no cumple «niega lo no
  listado».
- **Antes de que entre**, N8 tiene que medir otra contención (sin medir aquí):
  regla `ask` sobre la shell, `--permission-prompts none` o un hook
  `PreToolUse` de lista blanca por `--settings` (que choca con
  `disableAllHooks` de C2). La alternativa de una consola sin shell
  (`--restricted` sola) cumple la 3 pero rompe la 1; cambiar así el diseño es
  decisión de Carlos.

## Pieza 5 — Alta de tareas por intención

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Formulario de `tc2 new` | La persona rellena campos. | Descartada como camino principal: la persona expresa intención, no ficheros. Sigue existiendo la orden. |
| **B. Intención → borrador de `import` → `--simular` → «Dar de alta»** | El agente redacta un fichero de `import` en `%LOCALAPPDATA%\taskcodetwo\<id-proyecto>\borradores\` (fuera del repo, regla 6 del `CLAUDE.md`); el panel pinta `tc2 import --simular` con el texto bruto; «Dar de alta» lanza `tc2 import`. | **Elegida.** |
| C. El agente da de alta directamente | `tc2 import` desde la consola. | Descartada: nada se escribe sin el gesto de la persona en Acción. |

**Decisión.** B. El panel pasa al agente **solo el ID o la intención de la
persona**, nunca texto de tareas como instrucción (riesgos IMPORTANTE 6).

**Motivo.** Reutiliza `tc2 import` y su simulación; el borrador fuera del repo
cumple la regla 6.

## Pieza 6 — Asignación y reparto en cadenas por persona

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Reparto en la página (JavaScript) | La página calcula cadenas. | Descartada: cálculo fuera de Rust y sin equivalente de terminal. |
| **B. Módulo puro `reparto` en Rust, junto a `grafo` y `estimacion`** | `reparto::proponer` da cadenas por persona, `esperas[]` y `solapes[]` (por `zonas` del plan), en el contrato y en `tc2 next --personas N`; el **responsable** ajusta y confirma con un lote de `tc2 reasignar … --confirmar so`. | **Elegida.** |
| C. El agente asigna | El agente propone y escribe `asignado_a`. | Descartada: decisión 6 de Carlos; la asignación es operación de persona firmada. |

**Decisión.** B. Las cadenas no se pisan por dos garantías que ya existen o se
amplían: `tc2 start` **niega** si la predecesora no está integrada en `develop`
(F1-17, por ascendencia), y el reparto avisa de **solape** por zonas (sin zona
declarada, aviso «choca con todas», como en F1-17). **El agente nunca
asigna**, y eso hoy no es cierto: `tc2 reasignar` deja al agente del dueño
pasar la tarea a otra persona (`ciclo/liberar.rs:7`, D3a de la TASK-081). La
tarea **N20** quita ese camino: `reasignar` exige persona siempre, por TTY o
`--confirmar so`, también sobre la tarea propia. Esto cambia la D3a de la
TASK-081 (adenda en F1-2 que remite aquí). Quedan igual `liberar` de la tarea
propia por su agente (soltar no es asignar) y `start` sobre una tarea libre
para la propia persona (tomar no es asignar), las dos como decisión por
defecto (recomendada), revisable por Carlos al aprobar. N11 (Acción >
Asignar) depende de N20. Función `reparto::proponer`, no `repartir` (ya existe `Traida::repartir` en
`estado/frescura.rs:75`).

**Motivo.** Decisiones 6 y 7 de Carlos; reutiliza `grafo`, `estimacion`,
`solape.rs` y `reasignar` en vez de un segundo cálculo.

### Adenda TASK-286 (2026-12-29): `reasignar` exige persona (N20)

**Hecho.** `tc2 reasignar` solo lo lanza una persona en su terminal
(`TC2_TOKEN_PERSONA`). La regla va en la operación, `Reasignar::aplicar`
(`ciclo/liberar.rs`), tras el estado, «ya la lleva» y el permiso de
`Dejar::permiso`: si quien la lanza no es persona (`decidido_por !=
"persona"`), `rechazada motivo=requiere-persona` con el diagnóstico nuevo
`REASIGNAR_SIN_PERSONA`, también sobre la tarea propia y sobre una libre. Como
la operación se aplica en seco antes de escribir, el rechazo sale con código 3
sin tocar la rama de estado. `activa`, `fuera-de-lista` y `sinred` salen antes,
como hasta ahora; a quien ya la lleva sigue sin cambios (no asigna ni escribe).
Lo fijan el unitario `n20_el_agente_nunca_asigna` y, por el binario,
`n20_el_agente_no_reasigna_la_propia_y_si_la_libera` de `tests/liberar.rs`
(que comprueba también que el agente sí libera su propia tarea); la persona
reasigna por terminal en `c3_reasignar_y_el_nuevo_sigue_en_la_rama`.
`liberar` y `start` no cambian.

- **Residuo declarado: `--confirmar so`.** El camino confirmado de
  `reasignar` (persona sin terminal) no existe todavía; lo traen N2 y N11. Hasta
  entonces la persona reasigna por terminal.
- **Residuo declarado: A5 / RN-06.** Un agente con un TTY fabricado y el
  token de la persona pasaría como persona; lo contiene C1, como en la
  TASK-285.
- Sin variable de escape ni migración: las reasignaciones ya hechas por el
  agente quedan como están.

## Pieza 7 — Cuatro entradas de proyecto

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Instrucciones en un documento | La persona sigue pasos en el terminal. | Descartada: contradice «nada en el terminal». |
| **B. Lanzadora con «Inicio» y asistentes de tres pasos** | `tc2 panel` sin proyecto abre Inicio (proyectos conocidos de `proyectos.json` de usuario, abrir carpeta, nuevo, unirme); la detección del tipo de carpeta es de Rust; cada entrada es un asistente de **tres pasos visibles**: (1) inventario sin escribir; (2) lista separada de lo **local** y lo **publicado**; (3) gesto firmado solo para lo publicable. | **Elegida.** |
| C. Un asistente único | Un solo flujo con ramas. | Descartada: la entrada de legado solo aparece si se detecta `Carpetas016`; mezclarlas esconde lo irreversible. |

**Decisión.** B. Inicio sigue la regla de la pieza 1: **sin `--trabajo`**
solo lista los proyectos conocidos y los abre en lectura; «Proyecto nuevo»,
«Unirme», «Abrir carpeta» con asistente y todo gesto son de la familia Acción
y solo aparecen con `--trabajo` (el servidor sigue respondiendo 405 a todo lo
que no es `GET`/`HEAD` en lectura). Repo nuevo **privado** por defecto; «publicar» es otra acción
con su propio gesto. Token de URL de un uso y caducidad corta. El acceso
directo del menú Inicio lo crea el instalador y ejecuta `tc2 panel --trabajo`
en la carpeta de usuario; **el agente no lanza el panel de trabajo** (regla
declarada, no garantía). Ver «Recorridos de punta a punta».

**Motivo.** Decisión 4 de Carlos; los tres pasos separan lo que tiene vuelta
atrás de lo que no (riesgos IMPORTANTE 9).

## Pieza 8 — Papeles, invitación y baja

| Alternativa | Descripción | Veredicto |
|---|---|---|
| **A. Campo `papel: responsable \| miembro` en `.taskcode/personas.yml`** | Al menos un responsable; CODEOWNERS de `.taskcode/` = solo responsables; `doctor` lo comprueba. | **Elegida** (decisión por defecto (recomendada), revisable por Carlos al aprobar). |
| B. Fichero aparte `responsables.yml` | Evita tocar el esquema con `deny_unknown_fields`. | Descartada: duplica la lista de personas; la rotura no existe si entra antes de la 2.0.0 (hoy solo hay `0.1.0-rc.1` instalados). |
| C. Papel solo en la plataforma | Admin/maintainer de GitHub o GitLab. | Descartada: depende del tier (F1-13) y no lo lee tc2 sin red. |

**Decisión.** Alta y baja son un **PR** de `personas.yml` que abre la identidad
del agente y aprueba un responsable con firma (así un responsable único no
tiene que aprobar su propio último push). La **baja** lista las cuatro cosas:
(1) quitar de la lista, (2) clave de firma, (3) `asignado_a` (`liberar` con
causa `baja`), (4) acceso a la plataforma; y dice cuáles hace tc2 y cuáles la
persona en la web. La **invitación real** es la de la plataforma; tc2 solo la
lee (`leer-invitaciones`).

**Motivo.** Decisión 5 de Carlos; CODEOWNERS de `.taskcode/` solo responsables
evita que un miembro se ascienda.

### Adenda TASK-274 (2026-12-28): el campo `papel` y su comprobación

- **Valor por defecto: `responsable`.** Una entrada sin `papel` es
  `responsable` (`plataforma::personas::PAPEL_POR_DEFECTO`). Es una sola regla
  fácil de documentar, todas las listas de hoy siguen valiendo sin tocarlas y
  se mantiene F1-6 D6a (todas sus personas firman). Se descartaron `miembro`
  con «si nadie declara, todas responsables» (dos reglas), `miembro` siempre
  (rompe todas las listas) y «la primera entrada» (arbitraria). `tc2 init` y
  el aviso de lista ausente no escriben `papel`: no hace falta, y un `tc2`
  anterior con `deny_unknown_fields` rechazaría la lista.
- **Valores.** `responsable` o `miembro`, exactos y en minúsculas; otro valor
  rechaza la lista nombrando la entrada (validación a mano, no de serde).
- **Rechazo al leer.** Una lista sin ningún responsable, también la vacía, se
  rechaza en `Personas::leer` con el mismo `motivo=personas` que cualquier
  lista que no vale: todas las órdenes con identidad fallan cerrado, y el
  arreglo es un PR de `personas.yml`.
- **`doctor`, área `personas`** (solo en proyectos de formato 2, leyendo la
  base `origin/develop`, nunca el worktree):
  - `personas lista`: `ok`; `falla motivo=personas-no-valen
    arreglo=.taskcode/personas.yml`; `no-comprobado motivo=sin-personas`.
  - `personas codeowners`, siempre `aviso` como mucho (código 0), el más grave
    de todos los ficheros que existan: `no-comprobado` si la lista no se pudo
    leer o no hay base; `aviso motivo=sin-codeowners` (F1-5 decisión 6 exige
    `/.taskcode/` bajo CODEOWNERS, y hoy `init` no lo escribe);
    `taskcode-sin-dueno`; `sin-responsables`; `dueno-no-responsable`;
    `dueno-no-verificable` (equipos `@org/equipo` y correos: resolverlos pide
    una operación fuera del puerto, F1-4); `patron-no-valido`; `ok`. Cada aviso
    lleva `ruta=` del fichero y, si hay dueños, `duenos=` (como mucho 10).
- **Rutas.** Se buscan `.github/CODEOWNERS`, `CODEOWNERS`, `docs/CODEOWNERS` y
  `.gitlab/CODEOWNERS` (todos, gana el peor; no depende de detectar la
  plataforma) y se comprueban los dueños efectivos de `.taskcode/personas.yml`
  y `.taskcode/config.yml`.
- **Límites del lector.** Salta comentarios, entiende las secciones de GitLab
  (`[Nombre]`, `^[Nombre]`, `[Nombre][2]` con dueños por defecto, que hereda
  una regla sin dueños) y toma la última regla que casa en cada sección; los
  dueños efectivos son la unión de secciones. Los patrones distinguen
  mayúsculas siempre (`glob::Mayusculas::Distintas`), como GitHub y GitLab;
  los logins se comparan sin ellas. No entiende `\ `, `!` ni el número de
  aprobaciones: puede dar un aviso de más, nunca un `ok` falso.
- **Fuera.** Exponer `papel` en el panel (TASK-275), las órdenes de personas
  (TASK-279), que `init` escriba CODEOWNERS y hacer cumplir «solo un
  responsable aprueba o asigna».
- **De la TASK-273: las zonas van en el plan.** Las zonas de una tarea que usa
  el reparto (pieza 6) se leen de la sección `## Zonas` del plan
  (`planificacion/plan-final.md`), no de un campo `zonas` de `tarea.md`. Es
  una desviación de forma del ADR F1-17, que las nombraba como campo de la
  tarea: el dato y su uso (avisar de solape, «sin zona choca con todas») no
  cambian, y así no se toca el esquema de `tarea.md`.

## Pieza 9 — Recuperación: todo también por terminal

| Alternativa | Descripción | Veredicto |
|---|---|---|
| A. Acciones solo en el panel | Rutas del servidor que no tienen orden. | Descartada: decisión 9 de Carlos; sin panel no habría recuperación. |
| **B. Ningún botón sin orden propia** | Cada botón es un hijo de `tc2` con su orden pública. | **Elegida.** |

**Decisión.** Lista que este ADR garantiza sin panel: `tc2 approve [--pedir-cambios
\| --elecciones \| --troceo] --confirmar so`, `tc2 finish --confirmar so`,
`tc2 plan guardar`, `tc2 import [--simular]`, `tc2 next --personas N`,
`tc2 reasignar`/`liberar --confirmar so`, `tc2 init --simular` / `--plan
<hash> --confirmar so`, `tc2 actualizar --simular` / `--plan <hash> --confirmar so`,
`tc2 proyecto crear` (N15), `tc2 hito abrir --desde <propuesta>` /
`no-necesario --confirmar so` (N18), `tc2 personas invitar|baja|listar` (N16),
`tc2 personas invitaciones` y `tc2 unirme` (N17), `tc2 doctor`. La consola tiene equivalente natural: Claude Code en un terminal.

**Motivo.** Es la consecuencia directa de la idea rectora; un botón sin orden
sería poder nuevo del panel.

## Pieza 10 — Lo irreversible

**Alternativas.** (A) tratar todo igual con un gesto; (B) **lista cerrada de lo
irreversible, cada botón marcado y con gesto propio** — elegida; (C) prohibirlo
en el panel — descartada por «todo desde el panel».

**Decisión.** Lista cerrada: merge (`finish`), push del legado (`actualizar
--plan`), repo remoto y su visibilidad, invitación aceptada, rulesets
aplicados, `approve` (se neutraliza con plan v2, no se deshace), clave de firma
registrada. Cada uno va marcado en la UI, nunca en lote salvo `approve`, y con
su gesto propio.

**Motivo.** La persona debe ver antes de firmar qué no tiene vuelta atrás.

## Recorridos de punta a punta sin terminal

Único paso fuera del panel en todos: **instalar `tc2`** (el instalador crea el
acceso directo). ✋ = gesto de Windows Hello en un hijo `--confirmar so`. Cada
paso nombra su orden, que es también su equivalente de terminal.

### (a) Proyecto nuevo de cero

| # | En el panel | Orden (equivalente de terminal) |
|---|---|---|
| 1 | Acceso directo → Inicio → «Proyecto nuevo» (nombre, carpeta, plataforma; privado fijo) | `tc2 panel --trabajo` |
| 2 | Paso 1: inventario de la carpeta (aviso si hay `.env` o secretos) | `tc2 proyecto crear --simular` (N15) |
| 3 | Paso 2: lista «local» (`git init`, rama de estado) y «publicado» (repo remoto, primer push) | ídem |
| 4 | ✋ «Crear repo» (op `crear-repo` con el token de la persona leído en el hijo) | `tc2 proyecto crear --confirmar so` (N15) |
| 5 | ✋ «Iniciar tc2» (primera persona y responsable fijados por el camino confirmado, nunca por el `gh` que haya cargado) | `tc2 init --plan <hash> --confirmar so` (con D7 de la adenda TASK-292, por terminal mientras no haya `personas.yml`) |
| 6 | Instalar la App del agente: el panel abre la URL y sondea | `tc2 doctor` |
| 7 | Acción > Consola «propón el roadmap» (sin consola: Acción > Nueva tarea en el editor) | Claude Code en terminal |
| 8 | Borrador de `import` → `--simular` pintado → «Dar de alta» | `tc2 import --simular <f>`; `tc2 import <f>` |
| 9 | Las tareas llegan a la bandeja | `tc2 approve <id> --confirmar so` |

### (b) Proyecto existente sin tc2

| # | En el panel | Orden |
|---|---|---|
| 1 | Inicio → «Abrir carpeta» → detección `git sin tc2` | `tc2 panel --trabajo` |
| 2 | Información enseña `.claude/`, `.mcp.json`, `CLAUDE.md` y workflows como texto | (lectura de ficheros) |
| 3 | `tc2 init --simular` pintado, local y publicado separados (`--aplicar-puertas` fuera de este paso) | `tc2 init --simular` |
| 4 | ✋ «Iniciar tc2» | `tc2 init --plan <hash> --confirmar so` (con D7 de la adenda TASK-292, por terminal mientras no haya `personas.yml`) |
| 5 | Consola «lee el repo y propón backlog» en modo repo ajeno (C2) | Claude Code en terminal |
| 6 | Borrador → `import --simular` → «Dar de alta» | `tc2 import [--simular] <f>` |
| 7 | Hito de decisiones (F1-18) como tarjeta en la bandeja: propuesta pintada y ✋ «Abrir hito» o «No hace falta» | `tc2 hito proponer`; `tc2 hito abrir --desde <propuesta> --confirmar so` o `tc2 hito no-necesario --confirmar so` (N18; hoy no existen) |

### (c) Migración desde TaskCode legacy

| # | En el panel | Orden |
|---|---|---|
| 1 | Inicio → «Abrir carpeta» → detección `Carpetas016`; solo entonces aparece la entrada (convive con la TASK-218) | `tc2 panel --trabajo` |
| 2 | `tc2 actualizar --simular` pintado con su hash y la lista de lo que se publica sin vuelta atrás | `tc2 actualizar --simular` |
| 3 | ✋ «Migrar» | `tc2 actualizar --plan <hash> --confirmar so` (con D7 de la adenda TASK-292, por terminal mientras no haya `personas.yml`) |
| 4 | El hijo abre el PR de la cadena; «migración a medias» como estado propio si el marcador no está `completa` | (lo hace la misma orden; `tc2 doctor` lo informa) |
| 5 | Hito de decisiones (F1-18) en la bandeja, igual que en (b) paso 7 | `tc2 hito abrir --desde <propuesta> --confirmar so` o `tc2 hito no-necesario --confirmar so` (N18) |

`tc2 approve --hito <n>` no sirve aquí: aprueba los planes de un hito del
roadmap (F4-3), no firma el registro `hito-decisiones.yml` de F1-18.

Hasta migrar, el panel de solo lectura de F11-1 sigue sirviendo el proyecto 0.16.

### (d) Unirse por invitación del responsable

| # | Quién | En el panel | Orden |
|---|---|---|---|
| 1 | Responsable | Acción > Proyecto → ✋ «Invitar» (PR de `personas.yml` por la identidad del agente + op `invitar-colaborador`) | `tc2 personas invitar <login> --confirmar so` (N16) |
| 2 | Responsable | ✋ aprueba el PR de `personas.yml` con firma | (revisión firmada en la plataforma) |
| 3 | Invitada | Instala tc2 → Inicio → «Unirme» lista las invitaciones (op `leer-invitaciones`) | `tc2 personas invitaciones` (N17) |
| 4 | Invitada | «Unirme» = aceptar + `git clone` + `tc2 init` (solo lo local) | `tc2 unirme <proyecto>` (N17) |
| 5 | Invitada | Alta de la clave Hello: `ssh-keygen -t ecdsa-sk` (el gesto lo pide el SO) y subida de la `.pub` por la web de la plataforma, que el panel abre (sin pedir `admin:ssh_signing_key`) | `ssh-keygen -t ecdsa-sk` |
| 6 | Invitada | `tc2 doctor` comprueba la clave `-sk`; si el PR de `personas.yml` sigue abierto, el panel dice «esperando a que el responsable fusione el PR N», sin error | `tc2 doctor` |

## Tareas que lo construyen

Dadas de alta con `tc2 new` el 2026-12-26, durante la TASK-263. N1…N17 se
corresponden con estos IDs reales; las dependencias de cada tarea ya apuntan a
ellos. El grafo no tiene ciclos. N18, N19 y N20 salen de la ronda 1 de la
revisión (hallazgos I1, I2 e I3) y quedan dadas de alta como TASK-284, 285 y
286. La columna «Depende de» es la lista real de `dependencias` de cada
tarea («—» = lista vacía).

| N | ID | N | ID | N | ID |
|---|---|---|---|---|---|
| N1 | TASK-264 | N8 | TASK-271 | N15 | TASK-278 |
| N2 | TASK-265 | N9 | TASK-272 | N16 | TASK-279 |
| N3 | TASK-266 | N10 | TASK-273 | N17 | TASK-280 |
| N4 | TASK-267 | N11 | TASK-275 | N18 | TASK-284 |
| N5 | TASK-268 | N12 | TASK-274 | N19 | TASK-285 |
| N6 | TASK-269 | N13 | TASK-276 | N20 | TASK-286 |
| N7 | TASK-270 | N14 | TASK-277 | | |

**Antes de la 2.0.0 (núcleo de una persona; la TASK-092 debe poder hacerse
desde el panel):**

| # | Título | Objetivo | Criterios de aceptación | Depende de |
|---|---|---|---|---|
| N1 | Panel: tres familias de pestañas Información, Trabajo y Acción | Separar el panel en tres familias con cabecera, color e icono propios. Acción se carga en diferido y no existe en modo lectura. | Acción no aparece en el DOM ni se descarga en lectura (test); 405 a todo no `GET`/`HEAD` en lectura sigue (test); Información y Trabajo sin controles que cambien estado (test) | TASK-263 |
| N2 | `--confirmar so` en todas las órdenes de persona | Ampliar los verbos del `Desafio` (que ya lleva verbo, `presencia.rs:90-128`) y dar camino Hello a `approve --pedir-cambios`, `reasignar`, `liberar`, `dependencias`, `confiar`, `init`, `actualizar --plan`. `fetch` y versión remota antes del gesto. | Cada orden rechaza sin firma válida (test); versión remota distinta → `version-cambiada` antes del gesto (test); un desafío firmado para un verbo no vale para otro de los nuevos (test) | N1, TASK-258, TASK-259 |
| N3 | Cerrojo de confirmación por usuario | `confirmacion.lock` pasa de por clon a por usuario. | Dos clones a la vez → el segundo `confirmacion-ocupada` sin diálogo (test); el cerrojo se libera al terminar o morir el hijo (test) | — |
| N4 | Decisiones estructuradas del plan | `decisiones.yml`/`respuestas.yml`, `approve --elecciones/--troceo`, troceo materializado en la transacción, puertas nuevas en `puerta_de` y campo `decisiones[]`; adenda F1-9. | Un gesto firma `(id, versión, hash de respuestas)` (test); troceo aprobado da de alta las partes (test); puertas `eleccion`, `troceo`, `ronda-extra`, `hito` en `puerta_de` (test) | N2, TASK-261 |
| N5 | Bandeja de decisiones en Acción | Bandeja con contador del contrato, `dialogos_esperados`, aviso de sensor facial y antigüedad del último `fetch`. Absorbe la TASK-260 reescrita. | Cada tipo de decisión lanza su hijo `--confirmar so` (test con dobles de la TASK-245); con sensor facial avisa y enseña `dialogos_esperados` (test); lote solo en `approve` (con o sin `--elecciones`), tope 5 (test) | N2, N3, N4 |
| N6 | PoC mínima de la consola del agente | Medir en Windows las seis condiciones de salida de la consola. Deja el veredicto como adenda de F11-2. | Informe con evidencia ejecutada de 1-6; veredicto entra/no entra escrito en F11-2; restos de la PoC borrados | TASK-263 |
| N7 | Editor del plan en Acción | `GET …/plan`, editor Markdown, «Guardar mi versión» por `tc2 plan guardar` con trailer `Origen: panel`. | Guardar crea `Plan-Blob` nuevo y la tarea vuelve a la bandeja (test); vista previa sin `v-html` (test); `GET …/plan` también en lectura (test) | N1, N5 |
| N8 | Consola del agente embebida (solo si N6 da «entra») | `panel::consola`, rutas, UI y contenciones C1-C5; Trabajo > Actividad del agente. | Cada contención C1-C5 con su test; `--sin-consola` la quita (test); sin las opciones de contención no lanza (test con `claude` doble) | N1, N6, N19 |
| N9 | Nueva tarea por intención | Borrador en la carpeta de usuario → `import --simular` → `import`. El agente recibe solo la intención o el ID. | El agente recibe solo la intención o el ID (test); nada se escribe sin «Dar de alta» (test); el borrador vive fuera del repo (test) | N7 (si N6 da «entra», la persona añade N8 con `tc2 dependencias`) |
| N10 | Reparto en cadenas por persona | `zonas` en el plan, módulo `reparto` (`reparto::proponer`), `next --personas N` y campo `reparto` del contrato. | Esperas cruzadas y solapes por zonas (test); sin zonas, aviso «choca con todas» (test); misma salida en `next --personas N` y en el contrato (test) | TASK-263 |
| N11 | Acción > Asignar | Propuesta, avisos y confirmación del responsable con lote de `reasignar --confirmar so`. | El agente no puede asignar (test); solo un responsable confirma (test); esperas y solapes visibles antes del gesto (test) | N2, N10, N12, N20, TASK-134 |
| N12 | Campo `papel` en `personas.yml` (solo esquema) | `papel: responsable \| miembro`, al menos un responsable, CODEOWNERS de `.taskcode/` y `doctor` lo comprueba. | Lista sin responsable rechazada (test); `doctor` avisa de CODEOWNERS sin responsables (test); lista sin `papel` se lee con valor por defecto documentado (test) | TASK-263 |
| N13 | Lanzadora «Inicio» y registro de proyectos | `tc2 panel` sin proyecto abre Inicio; `proyectos.json` de usuario; token de URL de un uso y caducidad corta; acceso directo del instalador. Sin `--trabajo`, Inicio solo lista y abre en lectura. | Arranque sin proyecto sirve Inicio (test); sin `--trabajo` Inicio no tiene ningún control que cambie estado (test); segundo canje del token falla (test); detección `Rama20`/`Carpetas016`/git sin tc2 (test) | N1 |
| N14 | Entradas (b) y (c) desde la lanzadora | Asistentes de tres pasos sobre `tc2 init` y `tc2 actualizar`, y tarjeta del hito de decisiones sobre `tc2 hito`. | Ningún efecto publicado sin su gesto propio (test); «migración a medias» pintada (test); local y publicado separados en el paso 2 (test) | N2, N9, N13, N18 |
| N15 | Entrada (a) proyecto nuevo | `tc2 proyecto crear`, op `crear-repo` (adenda F1-6/F1-13), privado por defecto. | Repo privado (test con plataforma doble); push fallido deja reintento y nunca borra el remoto (test); `--simular` no escribe (test) | N14 |
| N18 | Órdenes `tc2 hito` del hito de decisiones (F1-18) | Construir `tc2 hito proponer`, `tc2 hito abrir --desde <propuesta>` y `tc2 hito no-necesario` (F1-18, D4a). `proponer` solo escribe la propuesta fuera del repo y no firma; `abrir` y `no-necesario` exigen firma de persona por TTY o `--confirmar so`. Es lo que lanzan los recorridos (b) y (c); `approve --hito` (F4-3) no se toca. | `hito abrir --desde` crea las tareas y el registro `hito-decisiones.yml` firmado (test); `hito no-necesario` deja el estado `no-necesario` firmado (test); `abrir` y `no-necesario` lanzadas por el agente, `requiere-persona` (test); `proponer` no escribe en el repo (test) | N2 |
| N19 | `finish` exige persona siempre | El seguimiento de la adenda TASK-245 de F11-1: `tc2 finish` exige la identidad persona por cualquier camino, no solo en el confirmado. Bloqueante de la consola (C1). | `finish` lanzado sin TTY y sin `--confirmar so` se rechaza con `identidad rol=persona` (test); `finish` de la persona por terminal sigue igual (test); `finish --confirmar so` sin cambios (test) | TASK-263 |
| N20 | `reasignar` solo por persona: el agente nunca asigna | Quitar al agente del dueño el camino de `tc2 reasignar` (D3a de la TASK-081, `ciclo/liberar.rs:7`). `liberar` de la tarea propia y `start` sobre tarea libre siguen. | `reasignar` lanzado por el agente del dueño se rechaza con `requiere-persona` (test); la persona dueña reasigna por TTY (test); `liberar` de la propia por su agente sigue permitido (test) | TASK-263 |

**Después de la 2.0.0 (equipo; se pilota con dos personas en Topoplanet):**

| # | Título | Objetivo | Criterios de aceptación | Depende de |
|---|---|---|---|---|
| N16 | `tc2 personas invitar/baja/listar` y Acción > Proyecto | Alta y baja por PR firmado por un responsable, ops `invitar-colaborador`/`quitar-colaborador`, `liberar` con causa `baja` y lista de las cuatro cosas de la baja. | Solo un responsable invita o da de baja (test); la baja lista las cuatro cosas y dice cuáles hace tc2 (test); `liberar` con causa `baja` libera sus tareas (test); ops con plataforma doble (test) | N2, N12 |
| N17 | Entrada (d) «Unirme» con alta de la clave Hello | Órdenes `tc2 personas invitaciones` y `tc2 unirme`, con ops `leer-invitaciones`/`aceptar-invitacion`, clonado, `init` local y alta guiada de la clave `-sk`. | «Unirme» solo hace lo local más aceptar (test); `doctor` exige clave `-sk` (test); PR de `personas.yml` abierto → «esperando», no error (test) | N13, N16 |

## Cómo cambian las tareas existentes

- **TASK-133** (Dashboard): a la familia Información; criterio nuevo «sin
  ningún control que cambie estado»; depende de N1. Los criterios de la
  TASK-213 siguen.
- **TASK-134** (Planificación): se parte; queda la lectura (Trabajo >
  Planificación por persona: camino libre, esperas, sin asignar); «avisa si
  espera a otra persona» sale de `reparto.esperas[]`; depende de N10. La
  escritura pasa a N11.
- **TASK-135** (Proyección): a Información; sin cambio de fondo.
- **TASK-136** (E2E): suma familias (Acción ausente en lectura, DOM y 405),
  bandeja con dobles, consola con `claude` doble (si entra), las entradas
  (a)-(c) con plataforma doble y dos clones para la versión remota; depende
  además de N5, N7, N9, N11, N14 y N15 (y N8 si entra).
- **TASK-223**: sigue `descartada`; se cita como antecedente; su sitio lo ocupa
  N5.
- **TASK-258** y **TASK-259**: se mantienen como están y pasan a ser
  dependencias de N2 (decisión por defecto (recomendada), revisable por Carlos
  al aprobar).
- **TASK-260**: el criterio «se rechaza» deja de valer (Carlos acepta Hello con
  cara); se reescribe a «con sensor facial, la bandeja avisa y enseña
  `dialogos_esperados`; el lote sigue permitido» y se funde en N5 (decisión por
  defecto (recomendada), revisable por Carlos al aprobar).
- **TASK-261**: los dos criterios ganan «por TTY o `--confirmar so`»; el 2
  (ronda extra) lo usa la bandeja (N4).
- **TASK-092**: criterio nuevo «el piloto se hace desde el panel, sin terminal,
  salvo instalar tc2»; depende de N1-N15, N18-N20 y de la TASK-136.
- **TASK-072**: sin cambio de criterios; hereda el orden por la 092; el
  changelog recoge el puesto de trabajo y el campo `papel`.
- **TASK-265 (N2), TASK-268 (N5), TASK-276 (N13) y TASK-284 (N18)**: sus
  criterios se ajustan a las rondas 1 y 2 de la revisión (verbos nuevos del
  `Desafio`; lote solo en `approve`; Inicio sin controles de escritura sin
  `--trabajo`; `hito proponer` no firma ni escribe en el repo y solo `abrir` y
  `no-necesario` exigen persona), como dice la tabla de arriba.

**Quién aplica estos cambios y cuándo.** Los **criterios** los reescribe la
orden `tc2 criterios` de la TASK-261 (en curso): hasta que esté integrada no
se tocan, porque `tareas/` no se edita a mano. Las **dependencias** las pone
la persona con `tc2 dependencias` (TASK-252, ya existe). Carlos las puso el
2026-12-27, durante la revisión de la TASK-263: la TASK-092 depende ya de
N1-N15 y N18-N20, la N8 de la N19, la N11 de la N20 y la N14 de la N18.

**Orden respecto a la 2.0.0**: N1-N15, N18-N20, TASK-133..136, TASK-258, 259
y 261 → TASK-092 (piloto desde el panel) → TASK-072 (2.0.0) → N16, N17.

## Decisiones por defecto (recomendadas), revisables por Carlos al aprobar

1. Lanzamiento de la consola: `claude -p` stream-json sin PTY, con sondeo (D1, D2).
2. Permisos de la consola: `dontAsk` con lista `allow`; sin `--permission-prompt-tool` en la primera entrega (D1).
3. Ajustes de la consola: `--setting-sources user` salvo repos de confianza marcados por la persona; hooks y MCP del repo siempre fuera (D3).
4. Autenticación de la consola: `Origin` exacto en `GET` + bucle propio o secreto de un uso, el que la PoC demuestre (D4).
5. El panel de trabajo lo lanza la persona (acceso directo); token de URL de un uso; sin exigir TTY (D5).
6. TASK-258 y 259 se mantienen; no se absorben (D6).
7. `papel` dentro de `personas.yml`, antes de la 2.0.0; alta y baja por PR del agente que aprueba un responsable (D7).
8. Equipo (N16, N17) después de la 2.0.0; núcleo de una persona (N1-N15) antes.
9. TASK-260 reescrita como aviso y fundida en N5.
10. Módulo de reparto con función `reparto::proponer` (no `repartir`).
11. «El agente nunca asigna» alcanza a `reasignar` (N20); `liberar` de la tarea propia por su agente y `start` sobre una tarea libre siguen, porque soltar y tomar no son asignar.

### Desacuerdos del diseño y cómo se resolvieron

| # | Tema | Resolución |
|---|---|---|
| D1 | Modo de permisos | `dontAsk` con lista `allow` (en `-p` no hay diálogo que el agente pueda contestarse); se añade el filtro de `/permissions` y `/config`; `--permission-prompt-tool` aparcado. |
| D2 | PTY o no | Sin PTY; que los hijos de Bash no hereden consola es la condición 1 de la PoC. |
| D3 | Ajustes del proyecto | Hooks y MCP del repo siempre fuera; lista `allow` del proyecto solo en repos de confianza. |
| D4 | Autenticación de la consola | `Origin` en `GET` y bucle propio o secreto de un uso; la cookie sola no basta. |
| D5 | Quién lanza el panel de trabajo | La persona por acceso directo, sin TTY; token de un uso; «el agente no lanza el panel de trabajo» como regla declarada. |
| D6 | TASK-258 y 259 | Se mantienen como dependencias de N2. |
| D7 | Dónde vive `papel` | En `personas.yml`, antes de la 2.0.0; CODEOWNERS de `.taskcode/` solo responsables. |

## Riesgos aceptados y límites

| Riesgo | Contención | Aceptado por |
|---|---|---|
| Hello con cara concede diálogos que no lanzó la persona | Tope de lote 5, desafío atado a versión, `dialogos_esperados`, aviso de sensor facial, historial con `Origen: panel` (TASK-259) | Carlos |
| Otra sesión del agente en un terminal llega al panel por el navegador | Toda decisión firmada `-sk`; recomendación de no dar permiso de sitio a `127.0.0.1` en `claude-in-chrome` | Límite declarado |
| `TC2_SESION` la puede quitar un agente hostil | Puerta de cortesía; la garantía es la firma `-sk` y la ausencia de PTY | Límite declarado |
| Cambios de opciones de Claude Code rompen contenciones | Comprobación de versión y negativa a lanzar; `--sin-consola` | Decisión por defecto |
| Inyección desde texto de tareas importadas | Al agente solo ID o intención; `--simular` con texto bruto; asignar solo firmado | Decisión por defecto |
| Misma cuenta de Windows para dos personas | No soportado | Declarado |
| Proyectos 0.16 sin bandeja hasta migrar | Panel de solo lectura de F11-1 y entrada (c) | La 0.16 no se quita sin migrar |

## Pruebas de concepto

Ninguna en esta tarea: es un ADR. La PoC de la consola es N6 y su veredicto se
añadirá como adenda. Las citas `fichero:línea` de «Hechos comprobados» se
comprobaron leyendo `develop` el 2026-12-26.

## Requisitos y evidencia

| Requisito | Alternativa | Evidencia |
|---|---|---|
| RR-04 (la persona decide) | Toda decisión por hijo `--confirmar so` con clave `-sk` | Adendas TASK-245 y TASK-246 de F11-1; `presencia.rs:74`, `:80` |
| RR-01 (lo hace el CLI) | Cada botón es una orden de `tc2` | `panel/accion.rs:7`, `:57`; `panel/trabajo.rs:46` |
| Sin gasto extra | Consola sin `ANTHROPIC_API_KEY`, con la suscripción | Condición 5 de la PoC N6: pasa (adenda TASK-269), aunque la consola no entra en la primera entrega por la condición 3 |
| Todo también por terminal | Pieza 9 | Lista de órdenes de la pieza 9 |
| Recorridos sin terminal | Pieza 7 | Sección «Recorridos de punta a punta» |

## Consecuencias

- N1-N17 quedan dadas de alta como TASK-264…TASK-280 y N18-N20 como
  TASK-284…TASK-286 (tabla de «Tareas que lo construyen»). Los criterios
  de las TASK-133, 134, 136, 260, 261, 092, 265, 268, 276 y 284 se reescriben como dice «Cómo
  cambian», con `tc2 criterios` (TASK-261) y `tc2 dependencias`.
- Adendas de un párrafo en F11-1, F1-2, F1-6, F1-9, F1-13 y F1-17 que remiten
  aquí; la decisión vive solo en este ADR (Regla 4D, Duplicación).
- El seguimiento «`finish` exige persona siempre» de la adenda TASK-245 de
  F11-1 pasa a bloqueante para la consola (C1) y lo construye N19.
- La 2.0.0 se retrasa hasta tener N1-N15, N18-N20 y el piloto de la 092 desde
  el panel.

## Fuera de alcance

- El código de cada pieza (lo hacen N1-N20).
- Las garantías de la plataforma para `crear-repo`, `invitar-colaborador`,
  `quitar-colaborador`, `leer-invitaciones` y `aceptar-invitacion` en GitHub y
  GitLab (las fijan N15-N17 con adenda en F1-6 y F1-13).
- El diseño visual de las vistas de Información (TASK-213 y
  [`docs/panel/vistas-del-dashboard.md`](../panel/vistas-del-dashboard.md)).
- Linux y macOS: no verificados; Windows Hello es el autenticador medido.
