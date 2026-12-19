# Plan — TASK-202: Skills revisoras en el plugin de TaskCodeTwo para la revision IA de la CI

(Consolidado por el unificador a partir de 3 roles lanzados en paralelo: arquitectura, riesgos, testing. Se lanzaron 3 porque la complejidad declarada es alta y la heuristica da trivial sin ninguna senal: el enunciado no refleja el coste real, que toca ADR, binario, tests, workflow y E2E.)

## Enfoque propuesto
Duracion estimada: 95 min (parte a del troceo; la tarea entera estimaba 170 min)
(de la rama abierta al cierre con merge; senales: 5 SKILL.md nuevas, unos 10 ficheros de codigo/tests/docs, 4 capas (skills, ADR embebido, binario, workflow), 4 criterios, 1 run E2E real)
- Se crean las cinco `plugin/skills/{angular-vue,code-quality,csharp-autocad-ifc,java-spring,rust-wasm}-reviewer/SKILL.md` desde la 0.23 local; `claude plugin validate plugin` (arquitectura).
- En el mismo commit: S08/S09 del ADR F1-15 a `taskcodetwo:*-reviewer` (la tabla entra al binario por `include_str!`) y adenda a la decision 4; tests a `plugin/skills` con sustitucion literal del prefijo, solo en los `*-reviewer`; S02-S07 no se tocan (arquitectura, riesgos y testing coinciden).
- Workflow: fuera el checkout `plugin` y las entradas `plugin-*`; `PLUGIN=tc2-src/plugin`, nombre con `jq -r .name` de su plugin.json; docs/ci y comentario del lint (arquitectura).
- Se fija el llamador del E2E al SHA nuevo y se cita el run de `preparar` con la asercion sobre el artefacto (testing).

## Reutilizacion (Regla 4D)
- Arnes de binario real de `crates/tc2/tests/revisoras.rs` y `catalogo::de_carpeta`/`skills_de` (inventario.rs:486-510) — para leer `plugin/skills` con `--plugin taskcodetwo=<repo>/plugin` (arquitectura, testing).
- `huella::NOMBRE` y `cada_mutacion_del_revisor_da_su_error`/`run_del_paso` en xtask — para atar el prefijo y mutar el workflow (testing).
- Se borra `crates/tc2/tests/fixtures/revisoras/skills/*`: duplicaria las skills reales (arquitectura y testing).
- Nuevo: las cinco SKILL.md — no hay copia en TaskCodeTwo; la 0.23 es la unica legible (arquitectura).
- Hueco 4D: la lista de sitios con `taskcode-plugin:*-reviewer` no la cierra ningun rol entera; se suma la de los tres (seleccion/mod.rs, hallazgos/prompt.rs:150-174, tests/revisoras.rs, tests/hallazgos.rs, fixtures/seleccion-taskcodetwo/tabla.md, seleccion.rs `diez_tareas_de_taskcodetwo`, docs/ci/revision-ia.md:191,213, inyeccion y revision) y quedan sin leer metricas/acierto.rs, metricas/fila.rs, recursos.rs y plan/operacion.rs; se busca con grep antes de renombrar. `PLUGIN_016` de recursos.rs NO cambia (testing).

## Desacuerdos entre roles, y como se resuelven
- Revisoras duplicadas en local — riesgos: deduplicar en `casar` prefiriendo `taskcodetwo`, o como minimo una prueba del aviso `estorba` / arquitectura: se acepta la coexistencia (criterio 1) — gana arquitectura en esta tarea; la de riesgos sube a decision 3 — los criterios solo hablan de CI, que usa `--plugin` y no suma instalados.
- Fallback silencioso de `preparar` — riesgos: el job falla con «0 revisoras en modo completa» / testing: ese paso es opcional, la evidencia es el test estatico ADR↔skills mas la asercion E2E sobre `resumen.txt` y `prompts/<i>.md` — gana testing — su test estatico se pone rojo con la mutacion exacta que teme riesgos (S09 sin skill) y no cambia el comportamiento del job para todos los llamadores.
- Copiar tal cual o adaptar — arquitectura: copia tal cual / riesgos: adaptar el enlace a `../task-workflow/revision.md`, las menciones a `taskctl` y revisar la `description` — no se decide aqui: decision 2.
- Version de la fuente — arquitectura: 0.23, unica legible, mismos yaml que la 0.16.2 / riesgos: decidir version y dejar el diff de prosa en el Resultado — gana arquitectura con la contencion de riesgos: diff en el Resultado si la 0.16.2 es legible — el criterio 1 exige «Que se revisa» y testing duda de que la 0.16.2 la tenga.
- PR abierto durante el cambio de prefijo — solo lo trae riesgos (equivalencia o ronda completa); arquitectura y testing no lo tratan — decision 4.
- Licencia — solo riesgos la trae como punto sin retorno; arquitectura la deja como suposicion — decision 1.

## Riesgos aceptados y que los contiene
- Revision generica perdida sin ruido si S09 no cambia con el prefijo — riesgos — mismo commit (arquitectura) y test estatico ADR↔skills (testing).
- Migracion de mas a S02-S07 — riesgos — renombrar solo los cinco `*-reviewer`, lista de sitios arriba.
- Duplicadas en local con los dos plugins: n=4>3 deja la generica sola — riesgos — aceptado en esta tarea, segun decision 3.
- Serie de metricas partida por id (fila.rs:510 no reescribe) — riesgos — sin contencion propuesta por ningun rol; se anota en el Resultado.
- Prosa 0.23 cambia el revisor IA de la 2.0.0 sin medirlo — riesgos — diff en el Resultado; la calidad del contenido queda fuera (testing).
- Skills que se disparan solas en local por su `description` — riesgos — depende de la decision 2.
- Suposicion no verificada: Topoplanet no pasa entradas `plugin-*` (el E2E si esta comprobado por quien orquesta) — riesgos — si las pasa, borrar las entradas rompe su llamada; mirar su llamador antes del paso de workflow.
- Suposicion no verificada: el lint no exige un numero fijo de checkouts y el SHA de `tc2-src` es siempre el del reutilizable — arquitectura — leer xtask/src/workflows.rs y el paso de checkout.
- Suposicion no verificada: el cierre guarda en `c.revisora` el id de quien cierra y acierto.rs agrupa por id completo — riesgos — leer hallazgos/mod.rs:1697 y metricas/acierto.rs.
- Suposicion no verificada: charliebk/TaskCodeTwo sigue publico con ese dueno (filtro revision-ia.yml:159) — riesgos — comprobar con `gh repo view`.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: cada id de S08/S09 tiene `plugin/skills/<n>/SKILL.md`, `name`=`<n>`, `rol: revisor`, `patrones_archivo`, prefijo = `huella::NOMBRE` — repo real — rojo al renombrar una carpeta, cambiar el prefijo del ADR o borrar el yaml — testing.
- C1: «Que se revisa» no vacia en las cinco — repo real — rojo al vaciarla en una sola — testing; `claude plugin validate plugin` a mano, citado en el Resultado (testing).
- C3: `tc2 revisoras --plugin taskcodetwo=<repo>/plugin` con .rs+.vue elige `taskcodetwo:rust-wasm-reviewer` y `angular-vue`, con README.md la generica, sin `no-instalado:`, `skill` de detalle.json existe — binario real — rojo al quitar una carpeta o volver a `taskcode-plugin=` — testing. Los tests existentes de hallazgos/revisoras solo cambian el prefijo, sin relajar asserts (testing).
- C2: el lint rechaza entradas `plugin-*`, checkouts con `repository` distinto de charliebk/TaskCodeTwo y `PLUGIN` fuera de `tc2-src/plugin` — xtask — rojo si vuelve `path: plugin` o `repository: ${{ inputs.plugin-repo }}` — testing.
- C4: PR con un .rs en el repo E2E; `resumen.txt` con `revisoras=taskcodetwo:...` sin `avisos=no-instalado` y cada prompt con «Tu SKILL.md, de la rama base» y «Que se revisa» — run real y `gh run download` — rojo si `preparar` compone sin SKILL.md — testing; «preparar en verde» solo no vale.

## Lo que necesita decision de una persona
- (1) Licencia: la 0.23 es «Proprietary — Source Available» y TC2 es MIT; opciones: Carlos autoriza publicarlas bajo MIT / LICENSE propio en las carpetas de las revisoras. Recomendada: LICENSE propio, porque publicar bajo MIT es irreversible (riesgos) y lo otro se puede relajar despues — es una decision de propiedad, no tecnica.
- (2) Copiar tal cual o adaptar las referencias a `task-workflow` y `taskctl`. Recomendada: adaptar solo esas referencias y la `description` (riesgos), porque el texto entra en el prompt de CI y pediria leer un fichero inexistente — cambia el revisor IA de la 2.0.0.
- (3) Duplicadas en local con taskcode-plugin y taskcodetwo: deduplicar aqui o en tarea aparte. Recomendada: tarea aparte, porque los criterios no la piden y cambia la semantica de `casar` — el riesgo queda escrito arriba.
- (4) PR abierto durante el cambio de prefijo: equivalencia `taskcode-plugin:X ≡ taskcodetwo:X` o regla «tras el cambio, ronda completa». Recomendada: regla de ronda completa en docs/ci, porque la transicion es unica y la equivalencia seria codigo permanente — ningun rol mas que riesgos la evaluo. Y la aprobacion del plan entero con `taskctl approve`: no se implementa nada sin ella.

## Troceo
### Parte a: skills en el plugin y prefijo taskcodetwo
Duracion estimada: 95 min
Crear las cinco SKILL.md en `plugin/skills`, cambiar S08/S09 y la adenda del ADR F1-15 y renombrar el prefijo solo de las revisoras en binario, tests y fixtures, borrando la fixture duplicada; aplica las decisiones 1, 2 y 4.
- [ ] Las cinco skills con «Que se revisa» en `plugin/skills`, ids de `seleccion::mod.rs`, y `claude plugin validate plugin` pasa
- [ ] Prefijo `taskcodetwo` en S08/S09; `tc2 revisoras` y `tc2 hallazgos` pasan sus tests (`cargo test -p tc2`)
### Parte b: workflow sin plugin externo y E2E
Duracion estimada: 75 min
Quitar del reutilizable el checkout y las entradas `plugin-*`, leer las skills de `tc2-src/plugin`, actualizar lint, docs/ci y su test, y demostrarlo con un PR real en el repo E2E. Depende de la parte a.
- [ ] `revision-ia.yml` sin checkout externo ni entradas `plugin-*`, lint y test actualizados (`cargo test -p xtask`)
- [ ] PR real en el E2E con el llamador al SHA nuevo pasa `preparar`, con la asercion sobre el artefacto citada en el Resultado

## Decidido por la persona (2026-12-15)

1. Trocear en a y b segun `## Troceo`.
2. Licencia: LICENSE propio (la licencia propietaria de TaskCode) en cada carpeta de revisora; no se publican bajo MIT.
3. Adaptar solo las referencias a `task-workflow` y `taskctl` y la `description`; los criterios de revision no cambian; el diff respecto a la 0.23 va al Resultado.
4. Revisoras duplicadas en local: tarea aparte (MENOR); esta tarea solo arregla la CI.
5. PR abierto durante el cambio de prefijo: opcion recomendada, la regla «tras el cambio, ronda completa» escrita en docs/ci/revision-ia.md.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-15: TASK-202a, TASK-202b, todas en la misma rama. Este plan es el de TASK-202a; las demas partes se planifican al empezarlas.
