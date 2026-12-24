# Brainstorm de riesgos — TASK-256, ronda 1

Rol: `brainstorm-riesgos`. Pregunta: ¿por dónde se rompe esto?
Base leída: develop `27e146ee`. Solo lectura; no se ha compilado ni ejecutado `cargo`.
Fricciones de origen: 37 a 41 de `hallazgos-210.md`.

## Modos de fallo, ordenados por gravedad

### CRÍTICO 1 — Quitar `en-diseno` de los estados de `start` rompe todo el ciclo normal

- Dónde: `crates/tc2/src/toma/operacion.rs:48`, `EMPEZABLES = [PLANIFICADA, EN_DISENO]`.
- Por qué: `approve` **no cambia el estado**. Exige `en-diseno` (`plan/aprobar.rs:230`) y solo
  escribe `plan_aprobado: true` (`aprobar.rs:262`). Una tarea aprobada sigue en `en-diseno`, y
  `auto` pasa de ahí a `start` (`auto/fase.rs:96-97`).
- Escenario: el «arreglo» obvio de la fricción 38 («start no debe empezar una en-diseno») quita
  `EN_DISENO` de `EMPEZABLES`. A partir de ahí, cada `tc2 start` posterior a un `approve` sale
  `estado-no-valido` y ninguna tarea vuelve a empezar.
- Lo que hay que comprobar: la condición tiene que ser `plan_aprobado`, en combinación con la
  política del carril, y no el `estado`.

### CRÍTICO 2 — Exigir el plan aprobado sin mirar el carril contradice la política y bloquea `auto`

- Política vigente (ADR F1-10, tabla `tabla-politica`, `docs/adr/F1-10-carriles-y-modo-automatico.md:430-435`):
  `errata`, `fix`, `release` y `hotfix` llevan «Plan aprobado: **no**». Solo `funcionalidad` y
  `riesgo-alto` lo exigen, además de `politica_carriles.<c>.plan_aprobado: true`.
- `auto` lo implementa así: `EN_DISENO if o.exige_plan && !o.plan_aprobado => Puerta(Approve)` y,
  en otro caso, `EN_DISENO => Orden(Start)` (`auto/fase.rs:96-97`, con
  `exige_plan = carriles.is_ok_and(|c| c.politica.plan)` en `auto/mod.rs:269`).
- Escenario A, un fix en `auto`: hay un fix `en-diseno` con el plan redactado y sin aprobar, en un
  proyecto sin `politica_carriles` (el `.taskcode/config.yml` de este repo no la tiene). `auto` decide
  `Orden(Start)`, `start` lo rechaza y `auto` se queda en `detener` con un motivo de `start`. No
  aparece ninguna puerta `approve` que lo desatasque. Lo mismo pasa con `hotfix` (la rama actual,
  `hotfix/task-924-...`, es de este tipo) y con `errata`.
- Escenario B, otros repos: ToolsaWeb y los pilotos (TASK-092) usan `fix` sin aprobar si la
  persona no quiere firmar. Con un candado incondicional, todos pasan a necesitar `approve`, y eso
  es una regla de negocio nueva que nadie ha decidido.
- Dato: el criterio 1 dice «sin plan aprobado (en-diseno o replanificada)», sin matiz de carril.
  La fricción 38 salió de TASK-236, que era **`riesgo-alto`** (su `tarea.md`, filas 136-137: `plan` y
  después `start` sin `approve`). Un candado que mire el carril la corrige igual.
- Divergencia posible: `auto` calcula el carril efectivo con los ficheros de la rama
  (`carril::minimo` sobre `ficheros_de_rama`, `auto/mod.rs:227-257`). Un fix replanificado cuya rama
  ya toca `.github/` sube a `riesgo-alto` (`carril.rs:428-432`). Si `start` decide solo con el
  carril declarado, `auto` pide `approve` y `start` a mano deja pasar, o al revés. Las dos tienen
  que salir de la misma función.

### IMPORTANTE 3 — Un candado que falle abierto o cerrado con el carril sin resolver

- `auto` falla **abierto**: si `fase::congelado` o `carril::politica` dan error, `exige_plan` queda
  en `false`.
- Hay datos reales sin carril. En este repo hay 14 tareas `planificada` con `carril: null` (entre
  ellas TASK-092, TASK-069b y TASK-072), y las de la 0.22 migradas (TASK-066a, TASK-185a...)
  también llevan `carril: null`. ToolsaWeb tiene una tarea migrada en `en-diseno` (TASK-097, citada
  en `docs/adr/F1-11-extensiones-declaradas.md:478`).
- Si el candado falla cerrado con `carril: null` o sin fila `plan` (modo `manual`, cuando
  `modo_de_fila` no encuentra fila), esas tareas no se pueden empezar. Si falla abierto, la
  fricción 38 sigue viva en cuanto falte el congelado.
- Hay que decidir y probar explícitamente qué pasa con `carril: null` en `en-diseno` y con una tarea
  sin fila `plan`.

### IMPORTANTE 4 — `planificada` sin plan: el agujero que queda o los tests que se rompen

- Hoy `start` acepta `planificada` sin plan alguno. La guía (`docs/guia.md:31-53`) va de `new` a
  `plan`, `approve` y `start`, pero nada impide hacer `new` y luego `start` directamente.
- Si el candado cubre solo `en-diseno`, el camino `planificada → start` salta el diseño entero en
  `funcionalidad` y `riesgo-alto`, y es peor que la fricción 38.
- Si cubre también `planificada`, se rompen muchos tests que usan `start` desde `planificada` como
  atajo de fixture: `tests/revision.rs:163`, `tests/terminar.rs:153`, `tests/solape.rs:394`,
  `ciclo/mod.rs:1125` y casi todos los de `toma/operacion.rs`, que además comparan el `tarea.md`
  byte a byte (`operacion.rs:353-379`, con una tarea `en-diseno` y `plan_aprobado: false`).
- Hay un caso legítimo que no se puede romper: una tarea **liberada** después del `approve` vuelve a
  `planificada` con `plan_aprobado: true` (`ciclo/liberar.rs:22-23`). Tiene que poder empezarse.

### IMPORTANTE 5 — Reanudar una tarea ya empezada sin aprobar

- `start` sobre una tarea propia `en-curso` o `en-revision` devuelve `Ok(vec![])` **antes** de mirar
  nada (`operacion.rs:204-206`). `auto` lo usa para recrear el worktree (`fase.rs:100`).
- Si el candado se pone antes de esa salida, las tareas que la fricción 38 ya dejó `en-curso` sin
  aprobar (en otros repos, con tc2 anteriores) no pueden recrear su worktree y se quedan sin salida.
- El candado va después de `EMPEZADA` y antes de `pausada` y `dependencias`.
- Hay que fijar el orden de los motivos: una tarea pausada y sin aprobar, ¿da `pausada` o el
  motivo nuevo? Hay tests que esperan `pausada` (`operacion.rs:537-548`).

### IMPORTANTE 6 — Un aviso de workflows por texto: falsos positivos y falsos negativos medidos

- En `plan`, y en un `start` nuevo, la rama aún no tiene ficheros: lo único que se puede mirar es
  el texto.
- Ya existe la señal `puertas-seguridad:palabra:workflow`. Se ha cruzado con
  `git log --format=%s -- .github/workflows` (por el ID del asunto):
  - La llevan 7 tareas: TASK-180b, 198, 205, 237, 238, 255 y 256. Tocaron workflows 237, 238 y 255.
    **180b, 198 y 205 no** (3 falsos positivos de 6), y TASK-256 (esta tarea) lo daría también
    aunque solo toca Rust.
  - Tocaron workflows sin la señal TASK-236 (la de la fricción 38), 202b, 196a y 193b.
- Buscar el literal `.github/workflows` en `tarea.md` también da falso positivo aquí: el criterio 2
  de TASK-256 lo cita.
- El permiso depende de la credencial, no de la tarea:
  - Las Apps de tc2 no tienen `workflows` a propósito (`plataforma/app_github.rs:462-466`).
  - El agente puede ir con `TC2_TOKEN_AGENTE`, un PAT que puede tener el scope `workflow`
    (`plataforma/credenciales.rs:43,53`), y en GitLab no existe este permiso.
  - Si el aviso no mira el proveedor y el tipo de credencial, es ruido. Un aviso que suena casi
    siempre se deja de leer, y en `auto` lo lee solo el agente.
- Lo determinista es el push. Hoy git deja `[remote rejected] ... (refusing to allow a GitHub App to
  create or update workflow ...)`, y `intento_push` lo clasifica como `Fallo(resumen,
  "remoto-rechaza")` (`git/remoto.rs:300-302`). Ahí se puede reconocer el texto y dar el diagnóstico
  concreto («la rama la sube la persona»), sin ningún falso positivo. Con el aviso de `plan` o
  `start` como **única** defensa, la fricción 37 se repite en cuanto el texto no cite «workflow».
- En un `start` de reanudación sí hay ficheros (`git::ficheros_de_rama`, ya usado por `auto`), y ahí
  el aviso puede ser exacto.

### IMPORTANTE 7 — El aviso de la Regla 4D que diverge de `approve`, o que bloquea

- `approve` usa `reutilizacion_rellena`, que es privada (`plan/aprobar.rs:124-126`), sobre
  `Cuerpo::seccion_rellena`. Esa función compara el título **exacto** (`tarea/cuerpo.rs:182-198`)
  con `Reutilizacion (Regla 4D)`, en ASCII (`plan/plantillas.rs:361`), y excluye el hueco del
  esqueleto.
- Si `plan guardar` implementa su propia comprobación, por ejemplo con `contains("## Reutilizacion")`
  o normalizando tildes, aparecen dos resultados:
  - Un plan con la sección pero con el hueco no da aviso y `approve` lo rechaza: la fricción 40
    sigue igual.
  - Un plan con `## Reutilización` (con tilde) no da aviso si se normaliza, y `approve` lo rechaza.
- Trampa real: **la guía dice «Reutilización (Regla 4D)» con tilde** (`docs/guia.md:38` y
  `guia.en.md:38`), mientras que el código y `plugin/agents/brainstorm-unificador.md:140` lo
  escriben sin tilde. Quien siga la guía al pie de la letra escribe un título que `approve` no
  reconoce. El aviso nuevo tiene que nombrar el título exacto, como ya hace `PLAN_SIN_REUTILIZACION`.
- Bloquear en vez de avisar: no hay un `Resultado` de aviso (`contrato.rs:17-39`). Si se emite como
  `Rechazada` (código 3), se rompe el flujo de redactar y publicar varias veces el borrador del plan,
  y `auto` lo trata como un fallo. Tiene que salir con `ok` o `sin-cambios`, más una clave y un texto
  de aviso.
- Casos frontera:
  - Volver a publicar el mismo contenido da `sin-cambios` (`guardar.rs:131-133`), y el aviso tiene
    que salir igual.
  - Las salidas `brainstorm/salida-*` no deben avisar.
  - En carriles sin `approve` obligatorio (por ejemplo `fix`), el aviso solo es útil si la persona
    va a aprobar. No es grave, pero es ruido.

### IMPORTANTE 8 — La guía ya está en el tope de líneas

- `docs/guia.md` y `docs/guia.en.md` tienen **100 líneas cada una**, y el test
  `guias_caben_en_el_tope_y_estan_enlazadas` fija `TOPE = 100` (`tests/referencia.rs:171,417-431`).
  Cualquier línea nueva del camino de la ronda 2 deja el test en rojo.
- Toda línea `tc2 ...` dentro de un bloque de código de la guía se ejecuta de verdad en una fixture.
  Tiene que no dar `uso`, y con `--opcion-que-no-existe-062b` sí tiene que dar `uso`
  (`tests/referencia.rs:228-301`). Si se mete la secuencia `revisoras` / `hallazgos abiertos` /
  `validar` / `veredicto` como bloque, cada línea pasa por el parser real. Una que no controle la
  opción inventada entra en `sin_control` y pone el test en rojo.
- El test `guias_dicen_lo_que_exige_a_la_persona` mide tramos entre posiciones
  (`identidad < plan < approve < start`, `## 5` ... `finish`). Si el texto se mete en medio, alguna
  cadena puede quedar fuera de su tramo.

### IMPORTANTE 9 — Textos del catálogo: huecos, idiomas y claves que se comparan exactas

- Un hueco es `{nombre}` en minúsculas ASCII (`i18n/mod.rs:181-185`). Si queda un `{n}`, `{ronda}` o
  `{id}` literal sin valor, **revienta en debug** (`debug_assert!`, `i18n/mod.rs:157-166`).
  Ejemplo fácil: escribir `--ronda {n}` en vez de `--ronda <n>`.
- `catalogo_completo` (`i18n/mod.rs:336-368`) exige texto `es` y `en` distintos y los mismos huecos.
  Una entrada que sea solo una orden (por ejemplo
  `$env:TC2_TOKEN_PERSONA = (gh auth token); tc2 identidad`) sale igual en los dos idiomas y falla,
  salvo que se añada a `IGUALES`.
- `catalogo_sin_ordenes_de_taskctl`: no se puede citar `taskctl`.
- El valor de `arreglo` se compara exacto:
  - `tests/revision.rs:1049-1052` espera
    `arreglo=tc2 hallazgos ronda --tarea TASK-001 --local --salida <carpeta>`.
  - Meter los cuatro pasos en `arreglo` rompe ese test y la línea del informe. Los valores se
    codifican con `%` (los espacios salen `%20`, `contrato.rs:345-358`), y un `arreglo` con `=`,
    `;` o `$env:` deja de poder copiarse.
  - Los pasos completos van en el **diagnóstico** (texto humano), no en claves.
- El test `skill_auto_delega_la_revision_local` (`auto/mod.rs:538-563`) exige subcadenas literales
  en la viñeta `delegar=local` de `plugin/skills/auto/SKILL.md`. Si al documentar ahí
  `revisoras --detalle` se reescribe esa viñeta, el test puede caer.
- Duplicación (Regla 4D): el mismo camino quedaría escrito en tres sitios, el diagnóstico
  `RONDA_REPETIDA` (`i18n/catalogo/revision.rs:56-58`), la guía y la skill `auto`, y se
  desincronizarán. Si se toca un `USO_*` o un `QUE_*`, hay que regenerar `docs/referencia.md` y
  `referencia.en.md` (`tests/referencia.rs:26-46`, con `TC2_ESCRIBIR_REFERENCIA=1`). Los
  diagnósticos no salen en la referencia.

### IMPORTANTE 10 — El diagnóstico de identidad: el token, el agente y la plataforma

- La receta del token en el texto:
  - Mostrar `$env:TC2_TOKEN_PERSONA = (gh auth token)` en un diagnóstico que **lee el agente**
    invita al agente a ejecutarlo en su propia shell, y en esta máquina `gh` está autenticado como
    la persona. El TTY que exigen `identidad` y `approve` lo frena, pero el token puede acabar
    impreso en la transcripción si el agente lo prueba o lo «comprueba».
  - El texto tiene que decir «en TU terminal, no en la del agente», y nunca debe interpolar el
    valor de ninguna variable del entorno ni de `PATH`.
  - Mitigación medible: un test que ponga un token falso (como `ghp_supersecreto`, que ya usa
    `credenciales.rs:352`) y compruebe que no aparece ni en stdout ni en stderr.
- `gh auth token` solo sirve en GitHub, pero hay `Proveedor::GitLab` y tests `plataforma_gitlab.rs`.
  Una receta que solo vale para GitHub se equivoca en GitLab. Además, PowerShell, Git Bash y `cmd`
  tienen sintaxis distintas.
- La caché de identidad es **por clon** (`<git-common-dir>/taskcodetwo/identidad.yml`,
  `identidad.rs:217-229`). En la fricción 39 (un clon recién hecho), si la persona lanza
  `tc2 identidad` en *su* repo de siempre, la caché se guarda allí y el clon nuevo sigue rechazando.
  El texto tiene que decir «en la carpeta de este clon».
- Hay al menos 8 sitios que producen `motivo=identidad`: `identidad.rs:144,283,434,691`,
  `plan/mod.rs`, `plataforma/conexion.rs:94,247,281`, `espejo.rs:117` y `tablero.rs`.
  - Añadir la receta a todos es engañoso en `cuenta=bot`, `cuenta=web-flow` y `fuera-de-lista`: el
    token ya está puesto y es el que no vale.
  - Añadir una **clave** nueva rompe las comparaciones de línea exacta, por ejemplo
    `"approve rechazada id=TASK-001 motivo=identidad rol=persona cache=falta"` en
    `plan/mod.rs:478-481` (72 apariciones de `motivo=identidad` en 23 ficheros).
  - `doctor/plataforma.rs:224` decide por la clave `falta`.
  - El sitio correcto es `SIN_IDENTIDAD_GUARDADA` (`i18n/catalogo/identidad.rs:65-68`), que ya dice
    «lanza `tc2 identidad` en un terminal con TC2_TOKEN_PERSONA».
- Para «tc2 no está en el PATH de esa terminal», tc2 no puede saber nada del terminal de otra
  persona. Si se imprime `current_exe()` como ayuda, sale la ruta con el usuario de Windows
  (`C:\Users\<usuario>\...`), que el agente puede copiar al `## Resultado` o a un PR. Es un riesgo
  menor, pero mejor citar la instalación (`docs/distribucion/instalar.md`) que una ruta absoluta.

### MENOR 11 — `start` sigue diciendo `sin-cambios` cuando sí escribe

- En `toma/mod.rs:312-329`, `Destino::crear` toma el `resultado` de crear o reanudar la rama. Con el
  worktree ya existente (una tarea replanificada) sale `sin-cambios`, aunque la transacción haya
  escrito `en-curso` (la clave `estado=<commit>` lo delata). Eso es lo que vio la fricción 38.
- En carriles sin `approve` obligatorio, el candado no lo tapa y el mensaje engañoso sigue ahí. No
  está en los criterios: si no se corrige, hay que documentarlo en el `## Resultado`.

### MENOR 12 — El candado de `start` no es una puerta de seguridad

- `start` corre en el cliente. Una persona con un tc2 anterior, o el agente con un binario viejo,
  empieza sin aprobar igual. La puerta real es el check `carril` en CI, que verifica la firma del
  plan (`docs/adr/F1-6-identidades-agente-revisor-persona.md:686-687`).
- El plan y el CHANGELOG no deben venderlo como control: es ergonomía.

## Estados intermedios y fallos parciales

- **El candado va en `Tomar::aplicar`, no solo en el sondeo.** `start` hace un sondeo en seco sobre
  lo leído (`toma/mod.rs:127-131`) y después la transacción, que **vuelve a aplicar** `Tomar` con el
  estado fresco en cada intento (`toma/mod.rs:177-178`). Si el candado está solo en `paso()`, hay
  una carrera: entre la lectura y el push, otra sesión hace `approve --pedir-cambios`, `replanificar`
  o `plan` (que reabre la ronda), y la toma se publica sin plan aprobado. Dentro de `aplicar` el
  rechazo no escribe nada, así que el criterio «sin cambiarla de estado» se cumple por construcción.
- **Las dependencias de `aplicar`.** `Tomar` hoy solo lee la rama de estado. Para decidir por carril
  necesita `.taskcode/config.yml` (`politica_carriles`, `rutas_carril`), que vive en la base, y
  quizá los ficheros de la rama. Si se leen fuera de la transacción, en cada reintento son los de la
  primera lectura. Es aceptable (`auto` hace lo mismo), pero tiene que estar escrito.
- **Un rechazo después de `git::traer`.** El fetch ya se ha hecho y no deja nada a medias. El
  worktree y la rama de una tarea replanificada siguen allí, como estaban; no hay que limpiar nada.
- **El push denegado por workflows.** `tc2 guardar` no empuja (`git/guardar.rs` no tiene `push`):
  empuja `review`. Cuando falla, los commits quedan en local, sin PR, y repetir `review` falla igual.
  - Si la persona empuja la rama a mano y después el agente sigue, sus commits nuevos que no tocan
    workflows deberían pasar. **No verificado:** qué hace GitHub con un merge de `develop` en la
    rama (`actualizar-rama`) que trae cambios de workflows, o con un rebase que reescribe esos
    commits. Si los rechaza, el aviso «la sube la persona» vale para cada push, no solo para el
    primero.
- **El aviso de `plan guardar`.** Si se calcula sobre el fichero local antes de la transacción y la
  publicación acaba en `sinred` o `agotada`, no se debe dar por publicado.

## Compatibilidad hacia atrás

- **Los datos de este repo hoy** (escaneo de `tareas/*/tarea.md`):
  - 237 `terminada` con `carril: null`.
  - 14 `planificada` con `carril: null` y `plan_aprobado: false`.
  - 1 `en-curso` (TASK-214, `funcionalidad`, aprobada).
  - 1 `en-diseno` (TASK-256, `fix`, sin aprobar).
  - Las 15 `fix` terminadas tienen todas `plan_aprobado: true`: aquí la persona aprueba los fix por
    costumbre, así que un candado incondicional **parecería** inocuo en este repo y no lo es en otros
    (ver CRÍTICO 2).
- **Tareas ya `en-curso` sin aprobar, creadas por el fallo**, en otros repos: el candado no las
  arregla. Tienen que poder reanudarse (IMPORTANTE 5). Para salir del limbo, el camino es
  `replanificar` → `approve` → `start`. Si no se documenta, quedan con `approve` en
  `estado-no-valido`, igual que en la fricción 38.
- **Tareas migradas** (formato 1 de la 0.16 o `carril: null` de la 0.22) en `en-diseno`: hay que
  decidir el comportamiento (IMPORTANTE 3). TaskCode 0.16 sigue en uso en otros proyectos
  (CivilBoots); su formato no debe dejar de leerse.
- **Un motivo nuevo de rechazo:** no puede ser `plan-aprobado`, que ya existe con el sentido
  **contrario**, «ya aprobado» (`plan/guardar.rs:111-116`, `aprobar.rs:535-538`,
  `ciclo/dependencias.rs:9`). Reutilizarlo confundiría al panel, a `auto` y a las skills que
  interpretan motivos.
- **Claves nuevas en las líneas de informe** (avisos): quien las lee por posición o compara la línea
  entera (tests, skills) puede romperse. Hay que añadir y no reordenar.
- **Nada de campos nuevos en el frontmatter.** Si el aviso de workflows guarda algo en `tarea.md`
  (por ejemplo «toca workflows»), queda en la rama de estado para siempre. tc2 conserva las claves
  desconocidas (`operacion.rs:349-352`), pero la 0.16 que convive en la máquina no está probada con
  ellas.

## Vuelta atrás

- Todo es del CLI y de textos: un `git revert` del merge lo deshace. El candado no escribe estado,
  los avisos tampoco, y no hay migración de datos.
- Lo que queda si se revierte:
  - Las tareas que el candado dejó sin empezar siguen en `en-diseno` y se empiezan con el tc2
    anterior.
  - La referencia (`docs/referencia*.md`) y las guías vuelven con el revert, porque son ficheros
    versionados. Hay que regenerar la referencia si el revert es parcial.
- Lo que **no** se deshace con un revert:
  - Una instalación de tc2 en las máquinas de la persona y de los pilotos (TASK-092) con el candado
    incondicional. Bloquea los fix y hotfix en `auto` hasta que se reinstala.
  - Si el diagnóstico de identidad llegó a imprimir un token en alguna transcripción o PR, ese token
    hay que **rotarlo**; el revert no lo borra.
- Si el candado sale mal en el piloto, hay una vía de escape sin revert: aprobar el plan (`approve`)
  siempre está permitido en cualquier carril con la tarea `en-diseno` (adenda F4-2,
  `docs/adr/F1-10-carriles-y-modo-automatico.md:734-735`). El coste es una firma de más, no un
  bloqueo. Esa vía no existe para `planificada` sin plan, ni para una tarea sin fila `plan`.

## El riesgo que más me preocupa

**Que el candado de `start` se implemente tal como dice el criterio 1 («rechaza sin plan aprobado»),
sin condicionarlo a la política del carril.**

Contradice el ADR F1-10: `fix`, `errata` y `hotfix` no exigen plan aprobado. Además deja `tc2 auto`
atascado. `fase.rs:97` decide `start` para un `en-diseno` que no exige plan, `start` lo rechaza y el
bucle se para sin ofrecer la puerta `approve`.

En este repo no se nota, porque la persona aprueba también los fix. Saltaría en los otros repos y en
el piloto final (TASK-092), justo cuando cuesta más.

La fricción real (TASK-236) era `riesgo-alto`, así que basta con «rechaza si
`politica(carril).plan && !plan_aprobado`», calculado con **la misma función que `auto`** para que
los dos no diverjan. Si la persona quiere el candado incondicional, eso es cambiar la política de
carriles y es una decisión suya, que tiene que constar en «Lo que necesita decisión de una persona».
