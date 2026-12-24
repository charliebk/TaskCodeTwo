# Plan — TASK-256: Fricciones del ciclo halladas en las TASK-236 a 238

(Lo consolida el unificador a partir de 2 roles: arquitectura y riesgos. Ronda 1. No faltó ninguna salida. Los desacuerdos se señalan, no se promedian. Rutas y líneas de `develop` 27e146ee. El unificador ha leído él mismo las citas en las que se apoya cada decisión: `toma/operacion.rs:44-48,164-274`, `toma/mod.rs:103-178`, `auto/mod.rs:215-273`, `auto/fase.rs:95-97,142-151`, `panel/mod.rs:128-147`, `lote/planificar.rs:24-55`, `carril.rs:335-444`, `git/remoto.rs:152-179,272-316,407-430`, `revision/mod.rs:227-231,391-425`, `plan/aprobar.rs:121-126`, `plan/mod.rs:410-443`, `lib.rs:340-350,437-475`, `i18n/catalogo/identidad.rs:65-102`, `i18n/catalogo/revision.rs:56-59`, `i18n/catalogo/plan.rs:113-116` y `docs/guia.md` entera.)

Fricciones: 37 → C2 (workflows), 38 → C1 (start sin aprobar), 39 → C3 (identidad), 40 → C4 (Regla 4D en `plan guardar`), 41 → C5 (ronda 2 local).

### Hechos que condicionan el diseño (comprobados por el unificador)

- `approve` no cambia el estado: una tarea aprobada sigue en `en-diseno` y `start` la empieza desde ahí. `EMPEZABLES = [PLANIFICADA, EN_DISENO]` (`toma/operacion.rs:48`) **no se toca** (riesgos, CRÍTICO 1).
- `auto` decide `Start` en `en-diseno` sin `approve` cuando el carril no exige plan (`auto/fase.rs:96-97`). La política de F1-10 dice que `errata`, `fix`, `release` y `hotfix` no lo exigen (`carril.rs:363-366`, `plan: false` en la fila de `hotfix`; riesgos, CRÍTICO 2).
- Hoy hay **tres cálculos distintos** de «el carril exige plan»: `auto/mod.rs:256-269` (carril congelado + mínimo por ficheros → `efectivo` → `politica`; un `Err` cuenta como `false`), `panel/mod.rs:130-137` (`t.carril`; `null` cuenta como `false`; sin mínimo) y `lote/planificar.rs:42-55` (`t.carril` o el declarado por tipo; el `Err` de `politica` es motivo de exclusión). El motivo `plan-sin-firmar` ya existe en `lote/planificar.rs:54` con el mismo sentido que necesita `start` («exige plan y no tiene `approve` firmado»; ADR F1-16, `docs/adr/F1-16-lotes-desatendidos.md:618`).
- El rechazo de push por falta del permiso `workflows` llega como `[remote rejected] (refusing to allow a GitHub App to create or update workflow ...)`. `intento_push` lo clasifica como `Fallo(resumen, Some("remoto-rechaza"))` (`git/remoto.rs:300-301`). `push_paso` lo convierte en `informe_publicacion` con `que_hacer_al_publicar(Denegada, "remoto-rechaza")` → `QUE_HACER_DENEGADA` (`remoto.rs:152-159,428`), y `review` lo devuelve tal cual (`revision/mod.rs:228-231`). El motivo `remoto-rechaza` lo fijan el ADR F1-4 (`docs/adr/F1-4-...md:563`) y tres tests (`tests/git_casos_limite.rs:116,132,157`).
- `docs/guia.md` tiene 100 líneas. `docs/guia.md:38` escribe «Reutilización (Regla 4D)» con tilde, pero el código exige `## Reutilizacion (Regla 4D)` en ASCII (`plan/aprobar.rs:124-126` sobre `p::REUTILIZACION`; riesgos, IMPORTANTE 7).

## Enfoque propuesto

Duracion estimada: 150 min (de la rama abierta al cierre. Señales: cinco cambios pequeños sin módulo nuevo. C1 cambia un contrato y toca `toma`, `auto` y `panel` con su tabla de tests (≈ 40 min). C2 y C4 comparten el canal de avisos de `plan guardar` (≈ 30 min). El diagnóstico del push (≈ 15 min). C3 y C5 son catálogo, guías y sus tests (≈ 25 min). La verificación, con target propio y sin solapar con otra en marcha (≈ 15 min). La revisión por pares local con una ronda de corrección (≈ 25 min). La estimación de la tarea, [98, 152], cuadra.)

Pasa de 60 min y no se trocea (tc2 no tiene `trocear`): se hace en **cinco fases internas ordenadas**, cada una con sus tests en verde antes de pasar a la siguiente.

### Fase 1 — Extracciones sin cambio de conducta

1. **`carril::politica_efectiva(declarado: Carril, minimo: Option<Carril>, tipo: &str, (base, rama): (&str, &str), config: &Config) -> Result<(Carril, Politica), &'static str>`**, junto a `politica` (`carril.rs:335`). Hace `efectivo(declarado, minimo.unwrap_or(declarado))` y después `politica(...)`. Se extrae de `auto/mod.rs:256-262`, que pasa a llamarla para construir `Carriles`.
2. **`carril::exige_plan(declarado: Option<Carril>, minimo: Option<Carril>, tipo, (base, rama), config) -> bool`** = `declarado.is_some_and(|d| politica_efectiva(d, minimo, ...).is_ok_and(|(_, p)| p.plan))`. Sin carril o con `Err` da `false`: falla abierto, como `auto` y `panel` hoy. Lo usan `panel/mod.rs:130-137`, que sustituye su cálculo inline sin cambiar de conducta, y `start` (fase 2). `auto` sigue con `politica_efectiva`, porque necesita también el efectivo y la política: es la misma función debajo, no una copia.
3. **`ciclo::liberar::replanificada(cuerpo: &Cuerpo) -> bool`**, junto a `REPLANIFICAR` (`ciclo/liberar.rs:46`): alguna fila de `## Transiciones` con `fase == REPLANIFICAR`. Es el mismo recorrido que `toma/operacion.rs:190` (`cuerpo.transiciones().iter().any(|f| f.fase == NOMBRE)`).
4. `plan/aprobar.rs:124` `reutilizacion_rellena` pasa a `pub(crate)`.
5. `regla4d/alcance.rs:37` `rutas_del_plan` se reutiliza tal cual (ya es `pub`). **No** se extrae `citadas(plan, criterios)` (desacuerdo 3).

### Fase 2 — C1: `start` rechaza sin plan aprobado (fricción 38)

1. **Condición** (decisión del orquestador C1; ver desacuerdo 1):
   `t.estado == EN_DISENO && !t.plan_aprobado && (replanificada(&cuerpo) || carril::exige_plan(carril_congelado, None, &t.tipo, (t.base_en(&rama), &rama), &config))`.
   - `carril_congelado` = `t.carril.as_deref().and_then(Carril::desde)`. Con `carril: null` (tareas migradas de la 0.16 o la 0.22 que nunca pasaron por `tc2 plan`) no exige: falla abierto, como `auto` (`fase::congelado` da `Err("sin-carril")` y `exige_plan` queda en `false`) y como `panel` (desacuerdo 2).
   - `minimo = None`: `start` no lee los ficheros de la rama. En `en-diseno` solo puede haber rama con commits si la tarea se replanificó (una liberada vuelve a `planificada`, `ciclo/liberar.rs:22-23`), y ese caso ya lo cubre `replanificada`. Así no se paga un `git diff` más en cada `start`.
   - `planificada` no entra en el candado (desacuerdo 2 y riesgo aceptado 2).
2. **Dónde**: en `Tomar::aplicar`, **después** de la salida temprana `mia && EMPEZADA` (`toma/operacion.rs:204-206`), así una tarea ya empezada sin aprobar sigue pudiendo recrear su worktree (riesgos, IMPORTANTE 5), y después de la pausa (`:211-217`): una pausada sin aprobar sigue dando `pausada`, que es el orden que esperan los tests de `operacion.rs:537-548`. Va antes de las dependencias. Dentro de `aplicar` el rechazo corre en el sondeo (`toma/mod.rs:127-131`) y en cada intento de la transacción (`:177-178`), así que no hay carrera con un `approve --pedir-cambios` o un `replanificar` concurrente, y no se escribe nada (riesgos, «Estados intermedios»).
3. **`Tomar` gana `config: Config` y `con_config(Config) -> Self`** (`#[must_use]`), con el mismo patrón que `con_commits` (`operacion.rs:109`). `Tomar::con` la inicia con `Config::suelo()`, igual que `desde_anotacion` (`:280`), porque la configuración no viaja en la anotación. En `toma/mod.rs::paso` se lee `config::de_base_o_suelo(g, &principal, NOMBRE)?`, como `auto/mod.rs:215`, y se pasa al sondeo y a la operación de la transacción.
4. **Motivo `plan-sin-firmar`**, el de `lote/planificar.rs:54` (desacuerdo 4). Nunca `plan-aprobado`, que ya significa lo contrario (riesgos). `Fallo::de_tarea("plan-sin-firmar", Mensaje::nuevo(&txt::PLAN_SIN_FIRMAR).con("id", ...), &self.id)`.
5. `rechazo_de_toma` (`toma/mod.rs:103-115`) gana `Some("plan-sin-firmar") => i.con("arreglo", "tc2 approve")`, igual que `pausada` → `tc2 reanudar` (`:111`).
6. Texto `PLAN_SIN_FIRMAR` en `i18n/catalogo/toma.rs`, junto a `PAUSADA`. es: «la tarea {id} está en diseño sin plan aprobado (su carril lo exige o se replanificó): la persona lo aprueba con tc2 approve {id} en su terminal y después se lanza start». en: el equivalente.
7. **`auto` y `panel` con la misma regla**: `Observado::exige_plan` (`auto/mod.rs:269` y `panel/mod.rs:143`) pasa a ser `exige_plan_del_carril || replanificada(&cuerpo)`. Sin esto, `auto` ordenaría un `Start` que `start` rechaza en un fix replanificado y se quedaría en `detener` sin ofrecer la puerta `approve` (riesgos, CRÍTICO 2, y arquitectura, «coste 2»). Con esto `auto/fase.rs:96` devuelve `Puerta(Approve)`. `fase.rs` no cambia.
8. `lote/planificar.rs` no cambia: ya llama a `carril::politica` una sola vez, sin `efectivo`, y su manera de tratar `carril: null` (el declarado por tipo) es deliberada (F1-16). Un fix replanificado dentro de un lote lo para `start` con `plan-sin-firmar`, que falla cerrado (riesgo aceptado 4).

### Fase 3 — C4 y el aviso previo de C2 en `plan guardar` (fricciones 40 y 37)

1. `plan guardar` gana un canal de avisos con el patrón de `dependencias` (`lib.rs:340-346`): `plan::orden(&resto, e, &mut avisos)` y el brazo de `lib.rs:350` pasa por `con_aviso`. Código 0, stdout sin cambios salvo la clave `avisos`, y texto a stderr.
2. En `paso_guardar` (`plan/mod.rs:410-426`), solo con `destino == PLAN_FINAL` y resultado `Ok | SinCambios`: volver a publicar el mismo contenido también avisa, y las salidas `brainstorm/salida-*` nunca avisan (riesgos, IMPORTANTE 7). El cálculo se hace **después** de la transacción, así un `sinred` o un `agotada` no avisan como si se hubiera publicado.
   - **C4**: `!aprobar::reutilizacion_rellena(contenido)` → `avisos` gana `plan-sin-reutilizacion-4d` (el mismo código que el rechazo de `approve`, `aprobar.rs:256`) y el texto (punto 4). Es la misma función que `approve`: un plan con el hueco del esqueleto o con el título con tilde avisa, y uno que `approve` acepta no avisa.
   - **C2, aviso previo (opcional y barato, decisión del orquestador C2)**: `rutas_del_plan(contenido)` filtradas por la nueva `carril::es_de_workflows(ruta)`: tras la normalización de `minimo` (`carril.rs:416-420`, que se extrae a un `fn partes(ruta) -> Vec<&str>` privado que usan las dos), primer componente `.github` y segundo `workflows`, sin distinguir mayúsculas. Solo si `!app_github::permisos(Rol::Agente)` trae `workflows` (`plataforma/app_github.rs:45-62`, la fuente única). Si hay alguna → `avisos` gana `workflows-los-sube-la-persona` y el texto `AVISO_WORKFLOWS` con las rutas. Solo se miran las rutas **citadas entre comillas invertidas en el plan**, no los criterios ni el `tarea.md`: el criterio 2 de esta misma tarea cita ese literal y daría un falso positivo (riesgos, IMPORTANTE 6).
3. Texto `AVISO_WORKFLOWS` en `i18n/catalogo/plan.rs`. es: «el plan cita {rutas}: si el agente sube la rama con la App de tc2 en GitHub, que no tiene permiso workflows, la rama de esta tarea la sube la persona (git push en su terminal) antes de review». Es condicional porque tc2 no sabe con qué credencial empujará el agente (riesgos: PAT con scope `workflow`, GitLab).
4. `PLAN_SIN_REUTILIZACION` (`plan.rs:113-116`) se parte con un hueco `{despues}` en vez de escribir un segundo texto casi igual (arquitectura). `approve` le pasa `DESPUES_DE_APROBAR` («publícalo con tc2 plan guardar y vuelve a aprobar», el final de hoy, sin cambiar el texto que sale) y `plan guardar` le pasa `DESPUES_DE_GUARDAR` («vuelve a publicarlo con tc2 plan guardar antes de que la persona lance approve»). El texto ya nombra el título exacto `## Reutilizacion (Regla 4D)`.
5. **La trampa de la guía**: `docs/guia.md:38` y `docs/guia.en.md:38` pasan de «Reutilización (Regla 4D)» a `` `## Reutilizacion (Regla 4D)` `` (título exacto, sin tilde, en la misma línea).

### Fase 4 — C2: el diagnóstico en el rechazo del push (fricción 37, defensa principal)

1. En `git/remoto.rs`, `fn es_sin_permiso_workflows(resumen: &str) -> bool`: en minúsculas, `refusing to allow` **y** `workflow`. Es el texto de GitHub para las Apps y para los tokens OAuth sin scope `workflow`.
2. `que_hacer_al_publicar` (`remoto.rs:152`) gana el resumen del último intento (`p.ultimo`, que ya tiene `informe_publicacion`, `:176`) y un brazo: `Denegada` con `es_sin_permiso_workflows(ultimo)` → `QUE_HACER_SIN_WORKFLOWS`. Su único llamador es `informe_publicacion` (`:177`, comprobado con grep), así que el cambio de firma no se propaga.
3. **El motivo sigue siendo `remoto-rechaza`**: contrato de F1-4 y tres tests de línea exacta. Solo cambia el diagnóstico (desacuerdo 3).
4. Texto `QUE_HACER_SIN_WORKFLOWS` en el catálogo de git. es: «la credencial con la que sube el agente no tiene permiso workflows y la rama cambia ficheros de .github/workflows: la rama la sube la persona con git push en su terminal y después se relanza review». Así lo verá también `review` (`revision/mod.rs:228-231`) y cualquier otra orden que empuje la rama.

### Fase 5 — C3 y C5: catálogo y guías (fricciones 39 y 41)

**C3** (decisión del orquestador C3; desacuerdo 5):
1. Un solo texto nuevo, `COMO_LANZAR_IDENTIDAD`, en `i18n/catalogo/identidad.rs`. es: «lánzala tú en tu terminal, no en la del agente: en la carpeta de este clon (la identidad se guarda por clon), con tu token de GitHub o GitLab en la variable TC2_TOKEN_PERSONA, ejecuta `tc2 identidad` (tc2 tiene que estar en el PATH de ese terminal)». en: el equivalente, distinto del es. Sin `gh auth token`, sin sintaxis de una shell concreta y sin interpolar ningún valor del entorno, ni del `PATH`, ni de `current_exe()`.
2. Se incrusta con `con_mensaje("como", ...)`, el mecanismo de `{estado}` (`identidad.rs:285`), en:
   - `SIN_IDENTIDAD_GUARDADA` (`catalogo/identidad.rs:65-68`): el final «lanza `tc2 identidad` en un terminal con TC2_TOKEN_PERSONA» pasa a `{como}`. Es el rechazo de la fricción 39: el agente lanza `plan` sin terminal y sin caché. Las claves (`motivo=identidad cache=...`) no cambian.
   - `NECESITA_TERMINAL` (`:99-102`, `identidad.rs:432-436`): «`tc2 identidad` necesita terminal: {como}».
3. No se tocan `FALTA_IDENTIDAD`/`SOLO_TERMINAL` (la persona ya está en su terminal), ni `sin_persona` de `approve`/`finish`/`confiar` (`identidad.rs:689-700`: allí no se lanza `identidad`, sino la orden), ni las cuentas `bot`, `web-flow` o `fuera-de-lista`, donde el token ya está puesto y es el que no vale. No hay clave nueva en la línea: 72 apariciones de `motivo=identidad` en 23 ficheros se comparan exactas (riesgos, IMPORTANTE 10).
4. `docs/guia.md:21` (y `.en`) gana en la misma línea «en la carpeta de cada clon: la caché es por clon». No se añaden líneas.

**C5** (decisión del orquestador C5; desacuerdo 6):
1. **Fuente única de los pasos: el diagnóstico `RONDA_REPETIDA`** (`i18n/catalogo/revision.rs:56-59`, es y en). Se reescribe con los pasos numerados en el orden de `veredicto_local_con` (`crates/tc2/tests/comun/mod.rs:292-355`, el camino probado):
   (1) `tc2 hallazgos ronda --tarea {id} --local --salida <carpeta>`;
   (2) `tc2 revisoras --tarea {id} --detalle <carpeta>/detalle.json` (con las rutas del cambio, como en la ronda 1);
   (3) `tc2 hallazgos abiertos --ronda <carpeta>/ronda.json --detalle <carpeta>/detalle.json --salida <carpeta>/abiertos`;
   (4) `tc2 hallazgos validar ... --abiertos <carpeta>/abiertos/abiertos-<i>.json`, uno por revisora;
   (5) `tc2 hallazgos veredicto ... --ronda <carpeta>/ronda.json`;
   (6) `tc2 review {id} --informe <dir>`.
   Las opciones exactas de cada paso se copian del soporte de tests al implementar y las fija el test C5.3. Solo hay huecos `{id}`, `{ronda}`, `{anterior}` y `{sha}`. Lo variable va como `<carpeta>` y `<i>`, nunca como `{n}` (riesgos, IMPORTANTE 9: `debug_assert!` de `i18n/mod.rs:157-166`).
2. La clave `arreglo` **no cambia** (`revision/mod.rs:419-422`; `tests/revision.rs:1049-1052` la compara exacta). Los pasos van en el diagnóstico, no en claves.
3. **Guías**: `docs/guia.md:87-89` y `.en` (párrafo «Sin puertas»), en las líneas que ya existen y fuera de bloques de código (los bloques se ejecutan, `tests/referencia.rs:228-301`): «en la ronda 2 o siguientes, `review --informe` pide antes `tc2 revisoras --detalle`, `tc2 hallazgos abiertos`, `tc2 hallazgos validar --abiertos` y `tc2 hallazgos veredicto --ronda`; si falta alguno, su rechazo `ronda-repetida` da las órdenes completas». La guía nombra los cuatro pasos (lo exige el criterio) y remite al diagnóstico para las opciones. Así la forma completa vive en un solo sitio.
4. `plugin/skills/auto/SKILL.md` no se toca: el test `skill_auto_delega_la_revision_local` (`auto/mod.rs:538-563`) fija su viñeta, y una tercera copia es justo lo que prohíbe la Regla 4D.
5. Tope: las dos guías siguen en 100 líneas o menos (`tests/referencia.rs:171`). Los textos se alargan dentro de las líneas 21, 38 y 87-89.

## Reutilizacion (Regla 4D)

- `carril::politica` y `carril::efectivo` (`crates/tc2/src/carril.rs:335`, `:383`). Usos: `auto/mod.rs:257-258`, `panel/mod.rs:135`, `lote/planificar.rs:48`, `seleccion/carril.rs:338`. Se **extrae** `politica_efectiva` de `auto/mod.rs:256-262` (efectivo + política) y la usan `auto` y `exige_plan`. A su vez, `exige_plan` sustituye el cálculo inline de `panel/mod.rs:130-137` y lo llama `start`. Así son tres llamadas a una sola regla, no cuatro copias. `lote/planificar.rs:42-55` y `seleccion/carril.rs:338` se quedan como están: ya llaman a `politica` una sola vez, sin `efectivo` duplicado, y necesitan el `Err` como motivo.
- Recorrido de transiciones por fase (`toma/operacion.rs:190`) y `REPLANIFICAR` (`ciclo/liberar.rs:46`). Se crea `replanificada(cuerpo)` junto a la constante, y la usan `toma`, `auto` y `panel`. No hay otra función que lo responda.
- Motivo `plan-sin-firmar` (`lote/planificar.rs:54`, ADR F1-16:618, informes de lote). Se reutiliza el código con el mismo sentido y no se crea `plan-sin-aprobar`.
- Patrón de rechazo con `arreglo` de `rechazo_de_toma` (`toma/mod.rs:111`, `pausada` → `tc2 reanudar`). Se añade un brazo.
- Builder `con_commits` (`toma/operacion.rs:109`) y `config::de_base_o_suelo` (`auto/mod.rs:215`). `con_config` sigue la misma forma.
- `aprobar::reutilizacion_rellena` (`plan/aprobar.rs:124-126`, sobre `Cuerpo::seccion_rellena`, `tarea/cuerpo.rs:182-198`). Su único uso hoy es `approve`. Pasa a `pub(crate)` y la llama `plan guardar`: no se escribe un segundo `contains`.
- `PLAN_SIN_REUTILIZACION` (`i18n/catalogo/plan.rs:113-116`) se parte con `{despues}`, no se duplica.
- Canal de avisos `con_aviso` (`lib.rs:437-453`) con `&mut Vec<Mensaje>`, como `dependencias` (`lib.rs:340-346`). La clave de lista `avisos`, como `con_resumen` de `plan` (`plan/mod.rs:442`).
- `regla4d::alcance::rutas_del_plan` (`regla4d/alcance.rs:37`). Usos: `alcance::avisos` (`:136-141`) y `revision/mod.rs:765-782`. Se reutiliza tal cual.
- Normalización de rutas de `carril::minimo` (`carril.rs:416-420`). Se extrae a un `fn partes` privado que usan `minimo` y `es_de_workflows`.
- `app_github::permisos(Rol::Agente)` (`plataforma/app_github.rs:45-62`, test `:462-470`) como fuente única de «el agente no tiene `workflows`».
- `que_hacer_al_publicar` / `informe_publicacion` (`git/remoto.rs:152-179`) ganan un brazo y no hace falta otro informe de push. El motivo `remoto-rechaza` (`:301`) no cambia.
- `con_mensaje` para incrustar un texto en otro (`identidad.rs:285`, `conexion.rs:89`). Lo usa `COMO_LANZAR_IDENTIDAD`.
- El camino probado de la ronda 2, `veredicto_local_con` (`crates/tc2/tests/comun/mod.rs:292-355`), es la fuente de los pasos de `RONDA_REPETIDA`.
- **Nuevo, y por qué no sirve lo que hay**:
  - `PLAN_SIN_FIRMAR`: ningún texto de `toma` dice que falta el `approve`. `lote` usa el código, pero no tiene diagnóstico.
  - `AVISO_WORKFLOWS` y `QUE_HACER_SIN_WORKFLOWS`: no existe ningún texto sobre el permiso `workflows`. `QUE_HACER_DENEGADA` es genérico.
  - `COMO_LANZAR_IDENTIDAD`: es un texto que se incrusta en dos, en vez de repetirlo.
  - `DESPUES_DE_APROBAR` y `DESPUES_DE_GUARDAR`: son los dos finales de un texto que hoy está fijo.
  - `es_sin_permiso_workflows` y `es_de_workflows`: dos predicados de una línea sin equivalente.

## Desacuerdos entre roles, y como se resuelven

1. **Qué condición rechaza `start`.** Arquitectura propone `!aprobado && (replanificada || exige_plan(carril congelado))`. Riesgos propone `politica(carril).plan && !aprobado` «con la misma función que `auto`» (con el efectivo) y avisa de que el candado incondicional contradice F1-10 y deja a `auto` atascado. **Gana arquitectura en la condición**, que es la decisión C1 del orquestador, y **gana riesgos en la función**: `exige_plan` y `auto` comparten `politica_efectiva`. Que `start` use el congelado sin mínimo y `auto` el efectivo es una diferencia solo en apariencia: en `en-diseno` solo hay ficheros en la rama si se replanificó, y `replanificada` lo cubre (fase 2, punto 1). El candado incondicional, que es la lectura literal del criterio, **no entra**: es un cambio de política de carriles y lo decide una persona.
2. **`carril: null` y `planificada`.** Riesgos pide decidirlo y probarlo (IMPORTANTE 3 y 4) sin elegir. Arquitectura no lo trata. **Decide el unificador, con los argumentos de riesgos y la consigna de no romper flujos**. `carril: null` en `en-diseno` no exige, salvo que esté replanificada: es lo que hacen `auto` y `panel`, son tareas migradas que nunca congelaron carril y su vía de escape (`approve`) puede no existir sin plan de tc2. `planificada` queda fuera del candado: hay 14 en este repo con `carril: null`, el carril no está congelado, muchos tests la usan de fixture y una liberada tras el `approve` tiene que poder empezarse (`ciclo/liberar.rs:22-23`). Ese hueco queda como riesgo aceptado 2.
3. **Dónde avisa de workflows.** Arquitectura: en `plan guardar` y en `start`, sobre rutas del plan más criterios. Riesgos: el texto da falsos positivos (3 de 6 con la señal `workflow`, y esta misma tarea por su criterio 2), la credencial decide y lo único determinista es el push. **Gana riesgos para la defensa principal** (fase 4: diagnóstico en el rechazo del push, cero falsos positivos). **Se queda de arquitectura el aviso previo, recortado**: solo en `plan guardar` y solo con rutas citadas en el plan (no criterios), con un texto condicional. No va en `start`, que releería el plan para repetir el mismo aviso y con una rama nueva no tiene ficheros. Tampoco se extrae `citadas`.
4. **Nombre del motivo.** Arquitectura propone `plan-sin-aprobar`. Riesgos solo prohíbe `plan-aprobado`. **Decide el unificador: `plan-sin-firmar`**, que ya existe en `lote` con el mismo sentido. Dos nombres para un mismo concepto serían Desviación (Regla 4D).
5. **Receta de identidad.** Arquitectura pone `$env:TC2_TOKEN_PERSONA = (gh auth token); tc2 identidad` y la variante de bash en el texto, y lo incrusta en tres rechazos. Riesgos señala que el agente puede ejecutarlo con el `gh` de la persona y dejar el token en la transcripción, que solo vale en GitHub, que es igual en es y en (falla `catalogo_completo`) y que la caché es por clon. **Gana riesgos** (decisión C3 del orquestador): sin receta de `gh` ni de shell, «en tu terminal, no en la del agente», por clon, válido para GitHub y GitLab, en dos rechazos (`SIN_IDENTIDAD_GUARDADA`, `NECESITA_TERMINAL`), sin `FALTA_IDENTIDAD`. **Se queda de arquitectura** el mecanismo: un solo texto incrustado con `con_mensaje`.
6. **Ronda 2: dónde van los pasos.** Arquitectura: seis pasos numerados en `RONDA_REPETIDA` y la misma secuencia en las guías. Riesgos: tres copias (diagnóstico, guía y skill `auto`) que se desincronizarán, y las líneas de código de la guía se ejecutan. **Mixto con dueño claro** (decisión C5): el diagnóstico es la fuente de la forma completa (arquitectura), la guía nombra los cuatro pasos en prosa y remite al diagnóstico, la skill no se toca (riesgos) y un test exige que los cuatro nombres estén en los dos sitios. **Desviación del criterio 5**: la guía da los pasos, pero no sus opciones completas. Se escribe en `## Resultado`.
7. **Los fix sin `approve` en el aviso de C4.** Riesgos lo ve como ruido menor. Arquitectura no lo trata. **Se acepta el ruido**: el aviso solo sale con `plan-final.md` y `approve` siempre está permitido (adenda F4-2). Filtrar por carril sería otra copia de «exige plan» en `plan guardar`.

**Sobre la alarma**: los roles discrepan en seis puntos con argumentos propios y coinciden en los hechos del código (las líneas citadas por los dos casan), que es lo esperable. No hay señal de contexto copiado.

## Riesgos aceptados y que los contiene

1. **El candado de `start` no es una puerta de seguridad** (riesgos, MENOR 12). Un tc2 anterior empieza sin aprobar. La puerta real es el check `carril` en CI, que verifica la firma del plan. El `## Resultado` y el CHANGELOG lo venden como ergonomía, no como control.
2. **`planificada` → `start` sin pasar por diseño** en `funcionalidad`/`riesgo-alto` (riesgos, IMPORTANTE 4). Sigue abierto como hoy. Lo contiene el check `carril` en CI. Queda como seguimiento con tarea propia si la persona lo quiere cerrar (exige decidir el carril antes de `plan`).
3. **Tareas que el fallo ya dejó `en-curso` sin aprobar** (otros repos): el candado no las toca y siguen pudiendo reanudarse. La salida es `replanificar` → `approve` → `start`, y se dice en el `## Resultado`.
4. **Fix replanificado dentro de un lote**: `lote` lo admite y `start` lo para con `plan-sin-firmar` (falla cerrado, con motivo). Se acepta.
5. **Aviso previo de workflows**: da falso negativo si el plan no cita la ruta entre comillas invertidas, y falso positivo si la cita sin tocarla o si el agente empuja con un PAT con scope `workflow`. Lo contiene el diagnóstico del push, que es exacto. Por eso el aviso es condicional y no rechaza.
6. **No verificado** (riesgos): qué hace GitHub con pushes posteriores de la rama ya subida por la persona si un `actualizar-rama` trae cambios de workflows. El diagnóstico del push sale en cada push rechazado, no solo en el primero, así que cubre los dos casos.
7. **`start` dice `sin-cambios` cuando sí escribe** el estado de una tarea con worktree ya existente (riesgos, MENOR 11, `toma/mod.rs:312-329`). No está en los criterios, no se corrige y queda en `## Resultado` como seguimiento.
8. **La configuración que lee `start` es la de la primera lectura**, no la de cada reintento de la transacción (como en `auto`). Se escribe en el comentario de `con_config`.
9. **Fuga de token** en el diagnóstico de identidad: el texto no interpola nada del entorno y lo fija un test con un token falso. Si alguna vez se imprimiera, el token se rota; el revert no lo borra (riesgos, «Vuelta atrás»).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; ninguno se pasa). Verificación local con target propio y sin solapar con otra verificación en marcha: `cargo test -p tc2` de los módulos tocados más `tests/referencia.rs`, `tests/revision.rs`, `tests/git_casos_limite.rs` e `i18n` (`catalogo_completo`).

### C1 — `start` rechaza sin plan aprobado, con motivo y sin cambiar de estado

1. **Tabla unitaria en `toma/operacion.rs`** (junto a los de `:537-548`), sobre `Tomar::aplicar` con un estado en memoria:
   | Caso | Esperado | Mutación que lo pone rojo |
   |---|---|---|
   | `en-diseno`, `fix`, sin aprobar, fila `replanificar` | `Err` `plan-sin-firmar`, sin `Cambio` | quitar `\|\| replanificada` |
   | `en-diseno`, `funcionalidad`, sin aprobar | `Err` `plan-sin-firmar` | `exige_plan` siempre `false` |
   | `en-diseno`, `fix`, sin aprobar, sin replanificar | `Ok` con cambio a `en-curso` | candado incondicional (`exige_plan` siempre `true`) |
   | `en-diseno`, `funcionalidad`, aprobada | `Ok` | mirar el estado en vez de `plan_aprobado` |
   | `en-diseno`, `carril: null`, sin aprobar | `Ok` | tratar `null` como el declarado por tipo |
   | `planificada`, `funcionalidad`, sin aprobar | `Ok` | candado sin `estado == EN_DISENO` |
   | `en-curso` propia, sin aprobar | `Ok(vec![])` (reanuda) | candado antes de la salida `EMPEZADA` |
   | `en-diseno` pausada, `funcionalidad`, sin aprobar | `Err` `pausada` | candado antes de la pausa |
2. **Integración de la orden** (`tests/`, donde ya se prueba `start`): repo fixture con `new` → `plan` de una `funcionalidad` → `start` sin `approve`. Esperado: línea `start rechazada id=TASK-001 motivo=plan-sin-firmar arreglo=tc2%20approve` (con la codificación de `contrato.rs:345-358`), código de rechazo, `tarea.md` de la rama de estado igual byte a byte, sin worktree ni rama de la tarea creados, y un diagnóstico que nombra `tc2 approve TASK-001`. Mutaciones: el candado solo en `paso()` tras el sondeo sin `aplicar` (sigue verde aquí; lo cubre el 1); motivo `plan-aprobado`; sin brazo en `rechazo_de_toma` (falta `arreglo`).
3. **`auto` coherente con `start`** (`auto/mod.rs` o `fase.rs`): un fix `en-diseno` replanificado, con plan redactado y sin aprobar, da `Puerta(Approve)` y no `Orden(Start)`. El caso de `fase.rs:191` (fix sin replanificar → `Start`) sigue igual. Mutación: no meter `replanificada` en `Observado::exige_plan` de `auto`.
   - Red sin coste: los tests de `panel` y `auto` existentes siguen verdes tras la extracción de `politica_efectiva` y `exige_plan`.

### C2 — `plan` avisa de `.github/workflows` y el push lo explica

1. **Unitario del diagnóstico del push** (`git/remoto.rs`): `informe_publicacion` con una `Publicacion` `Denegada`, motivo `remoto-rechaza` y `ultimo` = el texto real de GitHub (`[remote rejected] (refusing to allow a GitHub App to create or update workflow ` + `` `.github/workflows/x.yml` `` + ` without ` + `` `workflows` `` + ` permission)`). Esperado: la línea mantiene `motivo=remoto-rechaza` y el diagnóstico es `QUE_HACER_SIN_WORKFLOWS`. Con `(pre-receive hook declined)` sigue saliendo `QUE_HACER_DENEGADA`. Mutaciones: quitar el brazo; casar solo `workflow` (el negativo `[remote rejected] (workflow policy hook declined)` pasa a rojo); cambiar el motivo (rompe también `git_casos_limite.rs`).
2. **Integración de `plan guardar`** (fixture con tarea `en-diseno`): un `plan-final.md` con `` `.github/workflows/ci.yml` `` en el enfoque → código 0, `avisos=workflows-los-sube-la-persona` en la línea y el texto con la ruta en stderr. Uno que solo cita `` `.github/CODEOWNERS` `` o `` `crates/tc2/src/x.rs` ``, o que dice «.github/workflows» en prosa sin comillas invertidas → sin ese aviso. Una `salida-brainstorm-*` con la ruta → sin aviso. Mutaciones: `contains(".github")`; leer también los criterios (la tarea fixture lleva el literal en su criterio); avisar en cualquier destino.

### C3 — el rechazo `motivo=identidad` dice cómo lanzar `tc2 identidad`

1. **Integración de `plan` sin terminal y sin caché**, con `TC2_TOKEN_PERSONA=ghp_supersecreto0256` en el entorno del proceso. La línea sigue exacta (`motivo=identidad cache=falta`, como `plan/mod.rs:478-481`). El diagnóstico, en es y en (`--idioma`), contiene `tc2 identidad`, `TC2_TOKEN_PERSONA`, «no en la del agente» / «not the agent's», «clon» / «clone» y «GitLab». Ni stdout ni stderr contienen `ghp_supersecreto0256` ni el valor de `PATH`. Mutaciones: dejar el texto viejo sin `{como}`; interpolar la variable; quitar «por clon».
2. **Unitario de `NECESITA_TERMINAL`** (`identidad.rs`): el rechazo de `tc2 identidad` sin terminal incrusta el mismo `COMO_LANZAR_IDENTIDAD`. Mutación: copiar el texto en vez de incrustarlo (el test compara con `Mensaje::nuevo(&t::COMO_LANZAR_IDENTIDAD).texto(...)` como subcadena de los dos rechazos).
   - Red sin coste: `catalogo_completo` (es distinto de en y mismos huecos) y `catalogo_sin_ordenes_de_taskctl`.

### C4 — `plan guardar` avisa sin «Reutilizacion (Regla 4D)» rellena

1. **Integración de `plan guardar` de `plan-final.md`** (misma fixture que C2.2): sin la sección → código 0, `avisos=plan-sin-reutilizacion-4d` y stderr con `## Reutilizacion (Regla 4D)` y «antes de que la persona lance approve»; con el hueco del esqueleto → aviso; con `## Reutilización (Regla 4D)` (con tilde) → aviso; rellena → sin aviso; el mismo contenido otra vez (`sin-cambios`) → aviso; una `salida-brainstorm-*` sin la sección → sin aviso. Mutaciones: un `contains("## Reutilizacion")` propio (el caso del hueco no avisa); normalizar tildes; avisar solo en `Ok`; usar `Rechazada` (cambia el código).
2. **`approve` no cambia de texto**: el test existente del rechazo `plan-sin-reutilizacion-4d` (`aprobar.rs`) sigue comparando el diagnóstico con «y vuelve a aprobar». Mutación: pasar `DESPUES_DE_GUARDAR` en `approve`.
3. **La guía con el título exacto** (`tests/referencia.rs`): `docs/guia.md` y `docs/guia.en.md` contienen `p::REUTILIZACION` y no contienen «Reutilización (Regla 4D)». Mutación: volver a la tilde.

### C5 — la ronda 2 local da los pasos completos

1. **Integración en `tests/revision.rs`** (amplía el caso de `:1049-1052`): el diagnóstico de `ronda-repetida` contiene, en este orden, `tc2 hallazgos ronda`, `tc2 revisoras` con `--detalle`, `tc2 hallazgos abiertos`, `tc2 hallazgos validar` con `--abiertos`, `tc2 hallazgos veredicto` con `--ronda` y `tc2 review` con `--informe`; la clave `arreglo` sigue exacta. Mutaciones: quitar un paso; cambiar el orden; meter los pasos en `arreglo`.
2. **Guía y diagnóstico no divergen** (`tests/referencia.rs`): el párrafo «Sin puertas» de las dos guías nombra `revisoras --detalle`, `hallazgos abiertos`, `validar --abiertos` y `veredicto --ronda`, y cada uno aparece también en `RONDA_REPETIDA` del mismo idioma. Las guías siguen en ≤ 100 líneas (el test de tope existente). Mutaciones: borrar un paso de la guía; añadir una línea (tope).
3. **Las órdenes del diagnóstico existen**: cada paso de `RONDA_REPETIDA`, con los marcadores `<...>` sustituidos por rutas de la fixture, pasa el parser real sin `uso` (la técnica de `tests/referencia.rs:228-301`). Mutación: una opción mal escrita (`--detalles`).

## Lo que necesita decision de una persona

- Aprobar este plan con `tc2 approve TASK-256` (RR-04). Este plan no vale hasta entonces.
- **Candado condicionado, no incondicional**: `start` rechaza solo si el carril congelado exige plan o la tarea se replanificó. Un fix, una errata o un hotfix sin replanificar siguen pudiendo empezarse sin `approve`, como manda F1-10. Si Carlos quiere el candado para todo `en-diseno`, es un cambio de política de carriles (ADR F1-10 y `auto/fase.rs:97`) con tarea propia, no parte de este fix.
- **Desviaciones que irán al `## Resultado`**:
  - Criterio 2: el aviso previo sale en `plan guardar` (parte de `tc2 plan`) cuando **el plan cita** rutas de `.github/workflows`, no cuando «la tarea toca» (eso no se sabe hasta el push). No sale en `start`. La garantía sin falsos positivos es el diagnóstico del push.
  - Criterio 5: la guía nombra los cuatro pasos y remite al diagnóstico para sus opciones completas (Regla 4D, una sola fuente).
- Esta tarea no toca `.github/workflows`: el agente sube la rama entero, sin parada de Carlos salvo `approve` y `finish`.

## Decisiones del orquestador

Carlos pidió seguir en automático con lo recomendado; se aplican así:

- **C1**: `start` rechaza solo si el carril exige plan (con `carril::exige_plan`, que comparte `politica_efectiva` con `auto`) o la tarea fue replanificada, y no está aprobada. No cambia la política de carriles de F1-10. El candado va en `Tomar::aplicar`, después de la salida temprana de las tareas ya empezadas y de la pausa. El motivo es nuevo para `start` y distinto de `plan-aprobado`: `plan-sin-firmar`, el que ya usa `lote` con el mismo sentido. `carril: null` no exige salvo que esté replanificada, y `planificada` no entra, para no romper flujos existentes (desacuerdo 2). `auto` y `panel` añaden `replanificada` a su `exige_plan` para no ordenar un `start` que se rechaza.
- **C2**: la defensa principal es el diagnóstico en el rechazo del push (`git/remoto.rs`, «refusing to allow ... workflow»), con el motivo `remoto-rechaza` intacto. El aviso previo, barato y opcional, sale en `plan guardar` solo con rutas citadas en el plan. La desviación del criterio 2 queda escrita arriba.
- **C3**: `COMO_LANZAR_IDENTIDAD` se incrusta en `SIN_IDENTIDAD_GUARDADA` y `NECESITA_TERMINAL`: «en tu terminal, no en la del agente», sin interpolar el entorno, para GitHub y GitLab, con la caché por clon.
- **C4**: aviso, no rechazo, en `plan guardar` con `reutilizacion_rellena`. Se corrige la trampa de la guía (título con tilde) en es y en.
- **C5**: los pasos van en el diagnóstico de `ronda-repetida` (fuente única), no en claves. La guía los nombra y remite, la skill no se toca y un test ata los dos sitios. Las guías no pasan de 100 líneas.
- **No se trocea** (tc2 no tiene `trocear`). Pasa de 60 min (150): cinco fases internas ordenadas, con tests en cada una.
