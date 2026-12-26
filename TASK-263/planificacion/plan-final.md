# Plan — TASK-263: ADR: el panel como puesto de trabajo unico de la persona

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se senalan, no se promedian. Las dos salidas estaban completas; los roles **si** discrepan en seis puntos, ver la seccion de desacuerdos.)

## Enfoque propuesto

Duracion estimada: 140 min

La tarea entrega **solo documentacion**; no se toca codigo ni se ejecuta `cargo`.

### Que se crea

1. `docs/adr/F11-2-panel-puesto-de-trabajo.md` (nuevo) y su fila en `docs/adr/README.md`.
2. Adendas cortas, enlazadas desde el ADR nuevo, en los ADR cuyos limites cruza (arquitectura, §3): F11-1 (lanzadora sin proyecto, consola, rutas nuevas), F1-6 (`--confirmar so` en todas las ordenes de persona, `papel`, cinco operaciones de plataforma), F1-9 (`decisiones.yml`, `respuestas.yml`, `zonas`), F1-13 (las cinco operaciones en GitLab). Cada adenda es un parrafo que remite a F11-2; la decision vive en un solo sitio (Regla 4D, Duplicacion).
3. Las altas de tareas y el cambio de criterios de las existentes **no** las hace esta tarea con `tc2` (no hay orden para reescribir criterios hasta la TASK-261): el ADR trae la lista lista para `tc2 import` y la reescritura como texto; el alta la hace el agente tras el `finish`, en un fichero fuera del repo (regla 6 del `CLAUDE.md`).

### Idea rectora (arquitectura §1.0, se adopta)

El panel no gana poder, gana caminos: cada boton de la familia Accion lanza **una orden de `tc2` que existe por si misma** como hijo (`panel::accion`, `crates/tc2/src/panel/accion.rs:57`, `std::env::current_exe` en `crates/tc2/src/panel/trabajo.rs:46`), con `--confirmar so` si es decision de persona. Consecuencia directa: todo lo del panel se puede hacer tambien por terminal (recuperacion). Lo unico de otra naturaleza es la consola del agente (hijo `claude`, no `tc2`).

### Estructura del ADR (una seccion por pieza: alternativas, decision, motivo)

| # | Pieza | Decision | Origen |
|---|---|---|---|
| 1 | Tres familias de pestanas | Tres `tablist` con cabecera, color e icono propios (Informacion, Trabajo, Accion); Accion cargada en diferido y **ausente** en modo lectura; la garantia sigue siendo el 405 del servidor | Carlos (familias); arquitectura §1.1 (forma) |
| 2 | Bandeja de decisiones con Hello | Campo aditivo `decisiones[]` (generaliza `pendiente_de_ti[]`); aprobar, pedir cambios, elecciones, troceo, ronda extra y cerrar pasan **todos** por un hijo `--confirmar so`; elecciones y troceo como bloque `decisiones.yml` respondido **dentro del mismo `approve`** (un gesto); lote solo en `approve`/`elegir` (tope 5), N=1 en el resto; el hijo hace `fetch` y compara la version remota antes de pedir el gesto | Carlos (bandeja, Hello); arquitectura §1.2 alt. B; riesgos CRITICO 3 e IMPORTANTE 10 |
| 3 | Editor del plan | `GET /api/v1/tareas/<id>/plan` (tambien en lectura); en Accion, editor Markdown con vista previa como texto; «Guardar mi version» lanza `tc2 plan guardar` (nuevo `Plan-Blob`, vuelve a la bandeja), sin Hello porque no decide: la decision es el `approve` sobre ese blob; borradores en la carpeta propia de la comun | arquitectura §1.3 alt. B |
| 4 | Consola del agente embebida | Ver «Consola: contenciones y condicion de salida» abajo | Carlos (consola, suscripcion); arquitectura §1.4 (forma); riesgos CRITICOS 1-4 (contenciones) |
| 5 | Alta de tareas por intencion | Intencion → borrador de fichero de `import` redactado por el agente en `%LOCALAPPDATA%\taskcodetwo\<id-proyecto>\borradores\` → `tc2 import --simular` pintado → «Dar de alta» lanza `tc2 import`; el panel pasa al agente el ID o la intencion de la persona, nunca texto de tareas como instruccion | arquitectura §1.5 alt. B; riesgos IMPORTANTE 6 |
| 6 | Asignacion y reparto | Calculo en Rust (modulo puro `reparto`, junto a `grafo` y `estimacion`), propuesta de cadenas por persona, `esperas[]` y `solapes[]` en el contrato y en `tc2 next --personas N`; el **responsable** ajusta y confirma con un lote de `reasignar … --confirmar so`; el agente nunca asigna (la asignacion es operacion de persona firmada) | Carlos (responsable asigna, cadenas sin pisarse); arquitectura §1.6 alt. B; riesgos MENOR 11 |
| 7 | Cuatro entradas de proyecto | Lanzadora: `tc2 panel` sin proyecto abre «Inicio» (proyectos conocidos, abrir carpeta, nuevo, unirme); deteccion del tipo de carpeta en Rust; cada entrada es un asistente de **tres pasos visibles** (inventario sin escribir; lista separada de lo local y lo publicado; gesto firmado solo para lo publicable); repo nuevo **privado** por defecto; «publicar» es otra accion con su propio gesto | Carlos (cuatro entradas); arquitectura §1.7; riesgos IMPORTANTE 9 |
| 8 | Papeles, invitacion y baja | `papel: responsable | miembro` en `.taskcode/personas.yml`; CODEOWNERS de `.taskcode/` = solo responsables; alta y baja son PR que abre la identidad del agente y aprueba un responsable con firma; la baja lista las cuatro cosas (lista, clave de firma, `asignado_a`, acceso a la plataforma) y dice cuales hace tc2 y cuales la persona en la web; la invitacion real es la de la plataforma, tc2 solo la lee | Carlos (papeles, bajas); arquitectura §1.8; riesgos IMPORTANTE 8 |
| 9 | Recuperacion por terminal | Lista de ordenes que el ADR garantiza sin panel (riesgos, «Vuelta atras»); ningun boton sin orden propia | riesgos; regla de la peticion |
| 10 | Lo irreversible | Lista cerrada: merge (`finish`), push del legado, repo remoto y su visibilidad, invitacion aceptada, rulesets aplicados, `approve` (se neutraliza con plan v2), clave de firma registrada; cada boton marcado y con gesto propio | riesgos, «Vuelta atras» |

### Consola: contenciones y condicion de salida

Lanzamiento (arquitectura §1.4 alt. B): `claude -p --input-format stream-json --output-format stream-json --verbose --session-id <uuid>` (o `--resume <id>`), con `std::process` y tuberias, sin PTY; sondeo corto (`GET /api/v1/consola/<id>?desde=N`), no SSE ni WebSocket. El panel es la ventana de la sesion, no su dueno: la verdad es la transcripcion `.jsonl` de Claude Code, que ya lee `crates/tc2/src/transcripcion.rs`; el panel guarda solo `{sesion_id, tarea, cwd, pid}`.

Contenciones obligatorias (todas de riesgos salvo donde se dice):

- **C1 (CRITICO 1, TTY fabricado):** sin PTY no hay TTY que heredar (arquitectura); solo se lanza `claude` por ruta absoluta resuelta una vez, sin shell libre; entorno vaciado con la lista blanca de `accion.rs` (fuera `TC2_TOKEN_*`, `GH_TOKEN`/`GITHUB_TOKEN`, `presencia::SSH_QUITADAS` y `ANTHROPIC_API_KEY`, que es la garantia de «sin gasto extra»: sin suscripcion iniciada la consola no arranca y lo dice); `TC2_SESION=consola-agente` como puerta de cortesia (se declara asi, no como garantia); el ADR declara que en «todo desde el panel» el camino con TTY de `approve`/`finish` deja de ser el de la persona y hace bloqueante el seguimiento «`finish` exige persona siempre» de la adenda TASK-245.
- **C2 (CRITICO 2, repos ajenos):** siempre `--strict-mcp-config --mcp-config <lista blanca de tc2>` y `--settings '{"disableAllHooks":true, …}'` (por `--settings`, porque en los ajustes de usuario el proyecto puede revertirlo); `--setting-sources user` salvo repos que la persona marca como de confianza en Accion; antes de ofrecer la consola en un repo ajeno, Informacion ensena `.claude/settings*.json`, `.mcp.json`, `CLAUDE.md` y `.github/workflows/` como texto. El `--settings` lleva tambien el apagado del plugin de TaskCode 0.23 para que no se reactive en este repo (riesgos, compatibilidad 3).
- **C3 (CRITICO 3, el agente pulsa):** toda decision de la bandeja va por hijo `--confirmar so`; permisos `--permission-mode dontAsk` con lista `allow` (arquitectura; ver desacuerdo D1), `--disallowedTools` para los MCP de navegador y pantalla (`mcp__claude-in-chrome__*`, `mcp__playwright__*`, `mcp__chrome-devtools__*`, `computer`); nunca `bypassPermissions`; el servidor filtra en la entrada `/permissions`, `/config` y cualquier orden de cambio de modo. Limite declarado: otra sesion del agente en un terminal puede seguir llegando al panel.
- **C4 (CRITICO 4, cookie compartida entre puertos de `127.0.0.1`, `crates/tc2/src/panel/servidor.rs:525-529`; `GET` sin `Origin` pasa, `servidor.rs:495-499`):** todas las rutas de consola exigen `Origin` exacto **tambien en `GET`**, y la consola no se autentica solo por cookie: o escucha en una direccion de bucle propia y aleatoria (`127.a.b.c`) validada en `Host`, o usa un secreto de un solo uso canjeado por la pagina y guardado en memoria (cabecera, no cookie ni `localStorage`).
- **C5:** la consola se puede desactivar al arrancar (`tc2 panel --trabajo --sin-consola`); `tc2 doctor` y el lanzamiento comprueban la version de Claude Code y se niegan si falta alguna opcion de contencion, en vez de lanzar sin ella.

**Condicion de salida verificable (PoC minima, primera tarea de la consola):** la consola solo entra en la entrega si la PoC demuestra en Windows, con evidencia ejecutada: (1) un `tc2` lanzado por la herramienta Bash del agente de la consola ve `stdin` sin terminal (resuelve agente); (2) con `disableAllHooks` por `--settings` y `--strict-mcp-config`, un hook `SessionStart` y un `.mcp.json` de un repo de prueba no se ejecutan; (3) `dontAsk` niega lo no listado y el agente no puede cambiar de modo desde la entrada filtrada; (4) al menos una de las dos variantes de C4 funciona (bucle propio enlazable sin configuracion, o secreto de un uso) y un servidor en otro puerto de `127.0.0.1` no obtiene acceso a la consola; (5) sin `ANTHROPIC_API_KEY` arranca con la suscripcion; (6) `--resume` en `stream-json` continua la misma sesion y la transcripcion contiene lo que la consola ensena. **Si falla cualquiera de 1-5, la consola queda fuera de la primera entrega: el plan se escribe en el editor (pieza 3) y la consola va detras, despues de la 2.0.0.** Si solo falla 6, entra con la alternativa de sesion desacoplada que describe arquitectura §4 (mas cara; se replanifica).

### Recorridos de punta a punta sin terminal

Unico paso fuera del panel en todos: instalar `tc2` (instalador, que crea el acceso directo del menu Inicio que ejecuta `tc2 panel --trabajo` en la carpeta de usuario). Con ✋ = gesto de Windows Hello en un hijo `--confirmar so`. Cada paso es un hijo de `tc2` y tiene su orden equivalente para terminal.

- **(a) Proyecto nuevo.** Acceso directo → Inicio → «Proyecto nuevo» (nombre, carpeta, plataforma; privado fijo) → paso 1: inventario de la carpeta (aviso si hay `.env` o secretos) → paso 2: lista «local» (`git init`, rama de estado) y «publicado» (repo remoto, primer push) → ✋ `tc2 proyecto crear` (op `crear-repo` con el token de la persona leido en el hijo) → ✋ `tc2 init --confirmar so` (primera persona y responsable fijados por el camino confirmado, nunca por el `gh` que haya cargado) → instalar la App del agente (el panel abre la URL y sondea con `tc2 doctor`) → Accion > Consola «propon el roadmap» (o, sin consola, Accion > Nueva tarea en el editor) → borrador de `import` → `--simular` pintado → «Dar de alta» → bandeja.
- **(b) Proyecto existente sin tc2.** Inicio → «Abrir carpeta» → deteccion `git sin tc2` → Informacion ensena `.claude/`, `.mcp.json`, `CLAUDE.md`, workflows → `tc2 init --simular` pintado (local y publicado separados; `--aplicar-puertas` fuera de este paso) → ✋ `tc2 init --confirmar so` → consola «lee el repo y propon backlog» en modo repo ajeno (C2) → borrador → `import --simular` → «Dar de alta» → hito de decisiones (F1-18) como tarjeta en la bandeja.
- **(c) Migracion desde TaskCode.** Inicio → «Abrir carpeta» → deteccion `Carpetas016` (la entrada solo aparece entonces; convive con la TASK-218) → `tc2 actualizar --simular` pintado con su hash y la lista de lo que se publica sin vuelta atras → ✋ «Migrar» = `tc2 actualizar --plan <hash> --confirmar so` → PR de la cadena abierto por el hijo → «migracion a medias» como estado propio si el marcador no esta `completa` → hito de decisiones en la bandeja. El panel de solo lectura del proyecto 0.16 sigue sirviendo hasta migrar.
- **(d) Unirse por invitacion del responsable.** El responsable, en Accion > Proyecto: ✋ `tc2 personas invitar <login> --confirmar so` (PR de `personas.yml` por la identidad del agente que aprueba el responsable con firma + op `invitar-colaborador`). La persona invitada: instala tc2 → Inicio → «Unirme» lista las invitaciones de la plataforma (op `leer-invitaciones`) → «Unirme» = aceptar + `git clone` + `tc2 init` (solo lo local) → alta de la clave Hello: `ssh-keygen -t ecdsa-sk` (el gesto lo pide el SO) y subida de la `.pub` por la web de la plataforma, que el panel abre (sin pedir `admin:ssh_signing_key`) → `tc2 doctor` comprueba clave `-sk` → si el PR de `personas.yml` sigue abierto, el panel dice «esperando a que el responsable fusione el PR N», no da error.

### Lista ordenada de tareas a dar de alta

Nombres provisionales N1…N17; el `## Resultado` de la 263 recoge los IDs reales al darlas de alta.

**Antes de la 2.0.0 (nucleo de una persona; la TASK-092 debe poder hacerse desde el panel):**

| # | Titulo | Objetivo | Criterios (resumen) | Depende de |
|---|---|---|---|---|
| N1 | Panel: tres familias de pestanas | Informacion, Trabajo y Accion diferenciadas; Accion diferida y ausente en lectura | Accion no aparece ni se descarga en lectura (test); 405 a todo no `GET`/`HEAD` en lectura sigue (test) | TASK-263 |
| N2 | `--confirmar so` en todas las ordenes de persona | `Desafio` con verbo; `approve --pedir-cambios`, `reasignar`, `liberar`, `dependencias`, `confiar`, `init`, `actualizar --plan` con camino Hello; `fetch` y version remota antes del gesto | cada orden rechaza sin firma valida (test); version remota distinta → `version-cambiada` antes del gesto (test) | N1, TASK-258, TASK-259 |
| N3 | Cerrojo de confirmacion por usuario | `confirmacion.lock` (`crates/tc2/src/presencia.rs:80`) pasa de por clon a por usuario | dos clones a la vez → el segundo `confirmacion-ocupada` sin dialogo (test) | — |
| N4 | Decisiones estructuradas del plan | `decisiones.yml`/`respuestas.yml`, `approve --elecciones/--troceo`, troceo materializado en la transaccion, puertas nuevas en `auto::puerta_de` y campo `decisiones[]`; adenda F1-9 | un gesto firma `(id, version, hash de respuestas)` (test); troceo aprobado da de alta las partes (test) | N2, TASK-261 |
| N5 | Bandeja de decisiones | Accion > Bandeja con contador del contrato, `dialogos_esperados` y aviso de sensor facial; antiguedad del ultimo `fetch` | cada tipo de decision lanza su hijo `--confirmar so` (test con dobles de la TASK-245) | N2, N3, N4 |
| N6 | PoC minima de la consola del agente | Medir las seis condiciones de salida de la consola | informe con evidencia ejecutada de 1-6; veredicto entra/no entra escrito en F11-2 | — |
| N7 | Editor del plan | `GET …/plan`, editor, «Guardar mi version» por `plan guardar`, trailer `Origen: panel` | guardar crea `Plan-Blob` nuevo y la tarea vuelve a la bandeja (test); vista previa sin `v-html` (test) | N1, N5 |
| N8 | Consola del agente embebida (solo si N6 da «entra») | `panel::consola`, rutas, UI, contenciones C1-C5, Trabajo > Actividad del agente | cada contencion con su test; `--sin-consola` la quita (test) | N1, N6 |
| N9 | Nueva tarea por intencion | Borrador en carpeta de usuario → `import --simular` → `import` | el agente recibe solo la intencion o el ID (test); nada se escribe sin «Dar de alta» (test) | N7 (y N8 si entra) |
| N10 | Reparto en cadenas por persona | `zonas` en el plan, modulo `reparto`, `next --personas N`, campo `reparto` del contrato | esperas cruzadas y solapes por zonas (test); sin zonas, aviso «choca con todas» (test) | — |
| N11 | Accion > Asignar | Propuesta, avisos, confirmacion del responsable con lote de `reasignar --confirmar so` | el agente no puede asignar (test); solo responsable (test) | N2, N10, TASK-134 |
| N12 | `papel` en `personas.yml` (solo esquema) | Campo `papel`, al menos un responsable, CODEOWNERS de `.taskcode/` y `doctor` lo comprueba | lista sin responsable rechazada (test); `doctor` avisa de CODEOWNERS sin responsables (test) | — |
| N13 | Lanzadora y registro de proyectos | `tc2 panel` sin proyecto abre Inicio; `proyectos.json` de usuario; token de URL de un uso y caducidad corta; acceso directo del instalador | arranque sin proyecto sirve Inicio (test); segundo canje del token falla (test) | N1 |
| N14 | Entradas (b) y (c) desde la lanzadora | Asistentes de tres pasos sobre `init` y `actualizar` | ningun efecto publicado sin su gesto propio (test); «migracion a medias» pintada (test) | N2, N9, N13 |
| N15 | Entrada (a) proyecto nuevo | `tc2 proyecto crear`, op `crear-repo` (adenda F1-6/F1-13), privado por defecto | repo privado (test con plataforma doble); push fallido deja reintento, nunca borra el remoto (test) | N14 |

**Despues de la 2.0.0 (equipo; se pilota con dos personas en Topoplanet):**

| # | Titulo | Objetivo | Depende de |
|---|---|---|---|
| N16 | `tc2 personas invitar/baja/listar` y Accion > Proyecto | PR firmado por responsable, ops `invitar-colaborador`/`quitar-colaborador`, `liberar` con causa `baja`, lista de las cuatro cosas de la baja | N2, N12 |
| N17 | Entrada (d) «Unirme» con alta de la clave Hello | Ops `leer-invitaciones`/`aceptar-invitacion`, clonado, `init` local, alta guiada de la `-sk` | N13, N16 |

### Como cambian las existentes

- **TASK-133** (Dashboard): a la familia Informacion; criterio nuevo «sin ningun control que cambie estado»; depende de N1. Los criterios de la TASK-213 siguen.
- **TASK-134** (Planificacion): se parte; queda la lectura (Trabajo > Planificacion por persona: camino libre, esperas, sin asignar); «avisa si espera a otra persona» sale de `reparto.esperas[]`; depende de N10. La escritura pasa a N11.
- **TASK-135** (Proyeccion): a Informacion; sin cambio de fondo.
- **TASK-136** (E2E): suma familias (Accion ausente en lectura, DOM y 405), bandeja con dobles, consola con `claude` doble (si entra), las entradas (a)-(c) con plataforma doble y dos clones para la version remota; depende ademas de N5, N7, N9, N11, N14, N15 (y N8 si entra).
- **TASK-223**: sigue `descartada`; se cita en el ADR como antecedente; su sitio lo ocupa N5.
- **TASK-258** y **TASK-259**: se mantienen como estan (ya planificadas, con estimacion) y pasan a ser dependencias de N2, en vez de absorberse (ver desacuerdo D6).
- **TASK-260**: el riesgo de Hello con cara lo acepta Carlos; el criterio «se rechaza» deja de valer. Se reescribe a «con sensor facial, la bandeja avisa y ensena `dialogos_esperados`; el lote sigue permitido» y se funde en N5 (decision por defecto, revisable).
- **TASK-261**: los dos criterios ganan «por TTY o `--confirmar so`»; el 2 (ronda extra) lo usa la bandeja (N4).
- **TASK-092**: criterio nuevo «el piloto se hace desde el panel, sin terminal, salvo instalar tc2»; depende de N1-N15 y de la 136.
- **TASK-072**: sin cambio de criterios; hereda el orden por la 092; el changelog recoge el puesto de trabajo y el campo `papel`.

### Decisiones por defecto (recomendadas), revisables por Carlos al aprobar

Cada una se marca asi en el ADR: «decision por defecto (recomendada), revisable por Carlos al aprobar».

1. Lanzamiento de la consola: `claude -p` stream-json sin PTY, con sondeo (D1, D2).
2. Permisos de la consola: `dontAsk` con lista `allow`; sin `--permission-prompt-tool` en la primera entrega (D1).
3. Ajustes de la consola: `--setting-sources user` salvo repos de confianza marcados por la persona; hooks y MCP del repo siempre fuera (D3).
4. Autenticacion de la consola: `Origin` exacto en `GET` + bucle propio o secreto de un uso, el que la PoC demuestre (D4).
5. El panel de trabajo lo lanza la persona (acceso directo); token de URL de un uso; sin exigir TTY (D5).
6. TASK-258 y 259 se mantienen; no se absorben (D6).
7. `papel` dentro de `personas.yml`, antes de la 2.0.0; alta/baja por PR del agente que aprueba un responsable (D7).
8. Equipo (N16, N17) despues de la 2.0.0; nucleo de una persona (N1-N15) antes.
9. TASK-260 reescrita como aviso y fundida en N5.
10. Modulo de reparto con funcion `reparto::proponer` (no `repartir`, nombre ya usado por `Traida::repartir` en `estado/frescura.rs`; Regla 4D, Disfraz por homonimo).

## Reutilizacion (Regla 4D)

Se reutiliza (y el ADR lo cita como dueno; nada se duplica):

- `crates/tc2/src/panel/accion.rs:57` (`enum Verbo`, hoy `Approve | Finish`) y `accion.rs:7` (hijo = el propio ejecutable): unico camino de ejecucion de botones; las piezas nuevas anaden variantes, no un segundo lanzador. Usos: `panel/trabajo.rs:46`.
- `crates/tc2/src/panel/trabajo.rs:10` (cerrojo entre procesos lo toma el hijo) y `POST /api/v1/trabajos` en `panel/servidor.rs:507`: el trabajo largo y su sondeo; la consola copia el patron de sondeo en un modulo hermano, no el codigo.
- `crates/tc2/src/panel/servidor.rs:491-529` (`responder`: `Host`, `Origin`, metodo, token, canje del token por cookie): capa HTTP unica; la consola anade la exigencia de `Origin` en `GET` solo en sus rutas.
- `crates/tc2/src/presencia.rs:74` (`MAX_LOTE = 5`) y `:80` (`confirmacion.lock`): tope de lote y cerrojo; N3 cambia el sitio del cerrojo, no crea otro.
- `crates/tc2/src/auto/fase.rs:116` (`puerta_de`): clasificador unico de puertas; las puertas `eleccion`, `troceo`, `ronda-extra`, `hito` se anaden ahi.
- `crates/tc2/src/plataforma/personas.rs:70,76` (`deny_unknown_fields` en `ListaCruda`/`EntradaCruda`): dueno del esquema de personas; `papel` se anade ahi.
- `crates/tc2/src/lib.rs:674` y `crates/tc2/src/plataforma/credenciales.rs:195` (`stdin().is_terminal()`): la resolucion de persona por TTY; la PoC N6 mide que el agente de la consola no la alcanza.
- `crates/tc2/src/transcripcion.rs`: lectura de las transcripciones de Claude Code; fuente de verdad de la conversacion de la consola (no se crea un segundo registro).
- `tc2 plan guardar` (`plan/guardar.rs`), `tc2 import [--simular]` (`importar/`), `tc2 init` (`init/mod.rs`), `tc2 actualizar --simular/--plan` (`migrar/`), `tc2 reasignar`/`liberar` (`ciclo/liberar.rs`), `solape.rs`, `grafo`, `estimacion`, `huella`, `metricas::fuente::abrir` (deteccion `Rama20`/`Carpetas016`): cada boton y cada entrada los lanza como hijo.

Se crea nuevo, y por que no sirve lo que hay:

- `docs/adr/F11-2-panel-puesto-de-trabajo.md`: F11-1 decide el panel de lectura y la accion acotada a `approve`/`finish`; ampliarlo con diez piezas lo haria ilegible. F11-2 es su continuacion; las adendas a F11-1, F1-6, F1-9 y F1-13 son una remision de un parrafo, no copia.
- En las tareas que salen (no en esta): `panel::consola` (ningun hijo actual es largo ni de otro programa), modulo `reparto` (no existe calculo de cadenas; `grafo` da el DAG, no el reparto), `tc2 proyecto crear` y `tc2 personas` (no hay orden ni operacion de plataforma para crear repo, invitar o dar de baja; la lista de operaciones del puerto `Plataforma` es cerrada por F1-6), lanzadora (`tc2 panel` exige proyecto).

## Desacuerdos entre roles, y como se resuelven

- **D1 — Modo de permisos de la consola.** Arquitectura propone `--permission-mode dontAsk` con la lista `allow` y, en segunda fase, `--permission-prompt-tool`. Riesgos propone `--permission-mode default` y filtrar en el servidor los cambios de modo. **Gana arquitectura**, con el filtro de riesgos anadido: en `-p` stream-json no hay TUI ni dialogo de permisos que el agente pueda contestarse por el navegador (el escenario B de CRITICO 3 supone un TUI), y `dontAsk` niega sin preguntar, que es mas estricto que `default`. El filtro de `/permissions` y `/config` en el servidor se mantiene porque es barato. La segunda fase de arquitectura (`--permission-prompt-tool`) se aparca: reabriria el canal «contestar su propio aviso» que riesgos senala.
- **D2 — PTY o no.** Riesgos razona el CRITICO 1 sobre ConPTY (lo natural para un TUI); arquitectura descarta el PTY (sin dependencias, servidor que cierra cada conexion). **Gana arquitectura**: sin PTY desaparece el TTY fabricado por el producto. Riesgos sigue teniendo razon en que no esta verificado que los hijos de la herramienta Bash no hereden consola: por eso es la condicion 1 de la PoC.
- **D3 — Ajustes del proyecto en la consola.** Arquitectura usa la lista `allow` del `.claude/settings.json` del proyecto; riesgos lanza con `--setting-sources user` (no se cargan los del proyecto) y `disableAllHooks` por `--settings`. **Gana riesgos en hooks y MCP** (CRITICO 2: en `-p` no hay dialogo de confianza), **y arquitectura en la lista `allow`** solo para repos que la persona marca de confianza; en el resto, una lista `allow` minima fija de tc2. El apagado del plugin 0.23 va en el `--settings` para que no se reactive (riesgos, compatibilidad 3).
- **D4 — Autenticacion de la consola.** Arquitectura la trata como cualquier `POST` (`Host` → `Origin` → metodo → token por cookie). Riesgos muestra que la cookie se envia a cualquier servidor de `127.0.0.1` y que los `GET` sin `Origin` pasan (comprobado en `servidor.rs:495-499` y `:525-529`). **Gana riesgos**: es el riesgo que mas le preocupa y es el canal de escritura al agente; la variante concreta (bucle propio o secreto de un uso) la elige la PoC.
- **D5 — Quien lanza el panel de trabajo.** Riesgos propone que el panel de trabajo se niegue a arrancar sin TTY real o sin gesto; arquitectura lo arranca desde un acceso directo del menu Inicio (sin TTY). **Gana arquitectura**, porque exigir TTY contradice «nada en el terminal»; de riesgos se adopta el token de URL de un solo uso y caducidad corta, y la regla escrita «el agente no lanza el panel de trabajo», declarada como regla y no como garantia.
- **D6 — TASK-258 y TASK-259.** Arquitectura las absorbe en su tarea 2. **Se mantienen** (decision del unificador): ya estan planificadas con estimacion y criterios; absorberlas obligaria a reescribir esos criterios dentro de otra tarea (Regla 4D, Duplicacion) y engorda N2. Pasan a ser dependencias de N2.
- **D7 — Donde vive `papel`.** Arquitectura: campo en `personas.yml`, antes de la 2.0.0. Riesgos: rompe los `tc2` instalados por `deny_unknown_fields`; propone otro fichero `responsables.yml` o version minima. **Gana arquitectura**: hoy solo hay `0.1.0-rc.1` instalados, asi que entrar antes de la 2.0.0 evita la rotura, y un segundo fichero duplicaria la lista de personas. De riesgos se adopta la proteccion contra la escalada (CODEOWNERS de `.taskcode/` solo responsables) y la salida al caso «un solo responsable no aprueba su ultimo push»: el PR lo abre la identidad del agente y lo aprueba el responsable.

Coincidencias que no son alarma: ambos roles parten de que el boton lanza un hijo de `tc2` con `--confirmar so` y de que la consola es la pieza nueva y peligrosa; lo hacen desde preguntas distintas (forma frente a fallo) y discrepan en las siete cosas de arriba, asi que no hay senal de contexto compartido o trabajo no hecho.

## Riesgos aceptados y que los contiene

| Riesgo | Gravedad (riesgos) | Contencion | Aceptado por |
|---|---|---|---|
| Hello con cara concede dialogos que no lanzo la persona | CRITICO 3 (A) | tope de lote 5, desafio atado a version, `dialogos_esperados`, aviso de sensor facial, historial de aprobaciones con `Origen: panel` (TASK-259) | Carlos (riesgo aceptado) |
| Otra sesion del agente en un terminal llega al panel por el navegador | CRITICO 3 (limite) | toda decision firmada `-sk`; recomendacion de no dar permiso de sitio a `127.0.0.1` en `claude-in-chrome` | declarado en el ADR como limite |
| `TC2_SESION` la puede quitar un agente hostil | CRITICO 1 | se declara puerta de cortesia; la garantia es la firma `-sk` y la ausencia de PTY | declarado, sin Disfraz |
| Cambios de opciones de Claude Code rompen contenciones | Vuelta atras | comprobacion de version y negativa a lanzar; `--sin-consola` | decision por defecto |
| Inyeccion desde texto de tareas importadas | IMPORTANTE 6 | al agente solo ID o intencion; `--simular` con texto bruto; asignar solo firmado | decision por defecto |
| Misma cuenta de Windows para dos personas | IMPORTANTE 10 | se declara no soportado | declarado |
| Proyectos 0.16 sin bandeja hasta migrar | Compatibilidad 2 | panel de solo lectura de F11-1 sigue; entrada (c) | memoria: la 0.16 no se quita sin migrar |

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo): **ninguno de codigo**; la tarea es un ADR y no cambia `crates/`. La verificacion es documental y la reproduce el revisor:

- Criterio 1 (ADR con alternativas, decision y motivo por pieza): comprobar que cada una de las diez piezas tiene las tres partes, y que toda cita `fichero:linea` del ADR existe en `develop` (muestreo de al menos diez con `Read`/`Grep`; ya comprobadas en este plan: `accion.rs:57`, `servidor.rs:491-529`, `presencia.rs:74,80`, `fase.rs:116`, `personas.rs:70,76`, `lib.rs:674`, `credenciales.rs:195`, `trabajo.rs:46`). Las afirmaciones sobre Claude Code se marcan «documentada, no medida» hasta N6.
- Criterio 2 (recorridos sin terminal): para cada una de las cuatro entradas, cada paso nombra su orden de `tc2` y su equivalente de terminal; ningun paso exige terminal salvo instalar.
- Criterio 3 (lista de tareas y cambios): cada tarea N tiene titulo, objetivo, criterios, dependencias y lado de la 2.0.0; el grafo no tiene ciclos (comprobacion a mano sobre la tabla); cada existente (133, 134, 135, 136, 223, 258-261, 092, 072) tiene su cambio o «sin cambio» explicito.
- `tc2 doctor` limpio y enlaces del `README.md` de `docs/adr/` resueltos; sin CI de Rust que tocar (ciclo corto: solo la CI que toca, la de documentacion si existe).

## Lo que necesita decision de una persona

Checkpoint humano obligatorio: este plan no vale hasta que Carlos lo apruebe con `tc2 approve`. Al aprobar puede revisar las diez decisiones por defecto de arriba; las que mas pesan:

1. Si el equipo (N16, N17: invitar, bajas, «Unirme») va **despues** de la 2.0.0, como se recomienda, o antes (retrasa la release por funciones que no se pueden pilotar con una persona).
2. Si acepta que la consola **pueda quedar fuera** de la primera entrega si la PoC N6 no demuestra las contenciones 1-5 (el plan se escribiria en el editor).
3. Si TASK-260 se reescribe como aviso (por su decision de aceptar Hello con cara) o se descarta.
4. Si `papel` va en `personas.yml` (recomendado) o en un fichero aparte.

Nada de lo anterior bloquea escribir el ADR: se escribe con lo recomendado y se marca revisable.

## Troceo

No se trocea aunque pase de 60 min: el entregable es **un solo documento** (con adendas de un parrafo que solo remiten a el) cuyas piezas se condicionan entre si (la bandeja depende del `--confirmar so` general, la consola de la autenticacion, las entradas de la lanzadora y de los papeles); partirlo en varios ADR obligaria a repetir el contexto y las contenciones en cada uno (Regla 4D, Duplicacion) y a revisar las fronteras entre ellos. El troceo real esta en las 17 tareas que el ADR da de alta. Estimacion: 140 min (ADR ~90, recorridos ~20, lista de tareas y cambios ~20, adendas y comprobacion de citas ~10).
