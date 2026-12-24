# Plan — TASK-236: check carril parte b: paso calcular, concurrency y E2E antes de la 205 (troceo de TASK-180b)

(Lo consolida el unificador a partir de 4 roles: arquitectura, riesgos, testing, dominio; los desacuerdos se señalan, no se promedian. Ronda 2: sustituye entero al plan de la ronda 1, que se escribió sobre `develop` dfa8b4df y partía de un E2E que ya no existe. Todas las rutas y líneas de este plan son de `develop` 964db9ce, comprobadas por los cuatro roles y, para las citas clave, por el unificador. No hay `cambios-pedidos-1.md`; lo nuevo de esta ronda son las decisiones de la persona y del orquestador, aplicadas abajo. Depende de TASK-235, ya integrada: `tc2 carril` ya admite `--base`, `--rama` y `--firma`.)

### Qué cambió desde la ronda 1 (hechos, los cuatro roles coinciden)

- **La política 33943 ya no existe**: TASK-255 la borró con permiso de Carlos y el E2E quedó con 0 políticas (`tareas/TASK-255/tarea.md:82`; adenda de F1-8, `docs/adr/F1-8-seguridad-modelo-de-amenazas.md:1205`). El criterio 2 no se puede cumplir tal como está escrito (ver «Lo que necesita decisión»).
- **El llamador del E2E** ya no es `pull_request_target @ad81e38c`: es `workflow_run` de `verificacion` y fija `carril.yml@a5197c0f` en `main` y en `develop`. El E2E tiene la rama por defecto `main`, 0 rulesets, ningún PR abierto y una sola persona en `personas.yml` (riesgos y dominio, con `gh api` en GET).
- **`workflow_run` solo corre el llamador de la rama por defecto** (`docs/ci/carril.md:119-126`): la puerta nueva se activa en el E2E cuando el SHA nuevo llega a `main`.
- **`calcular` ya no corre siempre**: `if: inputs.motivo-rojo == ''` (`carril.yml:61`, TASK-255). Nada de lo nuevo toca la vía con motivo (`carril.yml:213-223`).
- **Regla rama→tarea ya ampliada** por TASK-238: `(feature|fix|chore|hotfix)/task-([0-9]{3,}[a-z]?)` (`carril.yml:147`).
- **Adenda de TASK-255 en F1-8** (`F1-8…md:1246-1256`, «Restricción heredada por TASK-180b»): `carril` solo se recalcula con cada push, y la primera tarea que imponga una puerta tiene que decir cómo se refresca. Es esta.

## Enfoque propuesto

Duracion estimada: 190 min (de la rama abierta al cierre con merge, sumando las dos partes del troceo recomendado: 236a ≈ 100 min y 236b ≈ 90 min más las esperas de la persona. Señales: 4 ficheros en la parte a (`.github/workflows/carril.yml`, `xtask/src/workflows.rs`, `docs/ci/carril.md`, adenda de `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`) y un test en `crates/tc2/tests/carril.rs`; el arnés de `el_check_carril_falla_cerrado` hay que rehacerlo, no solo ampliarlo (testing); revisión por pares de riesgo alto; E2E con dos o tres runs de `calcular` de 5-8 min cada uno (compila tc2 sin caché), tres paradas de la persona y una prueba de solape que depende de tiempos. La ronda 1 estimaba 110 min sin contar el arnés nuevo ni las paradas por el permiso `workflows`; se queda corta.)

Pasa de 60 min: ver `## Troceo` (recomendado: 236a workflow + xtask + guía + adenda; 236b E2E).

Todo cabe en el job `calcular` actual, sin job, evento, entrada ni permiso nuevos (arquitectura). `calcular` ya tiene `contents: read` y `actions: read` (`carril.yml:64-66`): el criterio 1 se cumple calculando la puerta **sin subir** esos permisos.

### Parte a (TASK-236a): workflow, tests, guía y adenda

1. **Partir «Carril efectivo» (`carril.yml:134-177`) en tres pasos dentro de `calcular`** (arquitectura; detalles de riesgos y testing). Los datos entre pasos van por ficheros en `$RUNNER_TEMP/carril/`, nunca por `outputs` ni `${{ }}` en `run:` (lo exige ya el `sin_head` de `lint_carril`, `xtask/src/workflows.rs:646`; y así el arnés de xtask prueba el cableado, testing).
   1. **«Puertas sin firma»** (sin token). El script de hoy con `--base "$BASE" --rama "$RAMA"` añadidos a la llamada de `carril.yml:150`, conservando `|| codigo=$?` (rechazada sale con código 3; sin él el paso muere y el verde sería imposible, riesgos modo 4a).
      - El `id` de la tarea se calcula **una sola vez** aquí (la línea de `carril.yml:147`, sin tocar) y se deja en `$RUNNER_TEMP/carril/tarea` para el tercer paso: el test `los_regex_de_rama_de_tarea_cubren_los_tipos_salvo_release` (`crates/tc2/tests/carril.rs:804`) exige **exactamente una** línea con `/task-` en `carril.yml`, comentarios incluidos (testing, trampa 6).
      - Si `.claves.aprobaciones` existe y no está vacío, escribe los SHA uno por línea en `$RUNNER_TEMP/carril/aprobaciones.txt`. El criterio es «hay `aprobaciones`», no «`puertas` contiene `falta:firma-sin-leer`»: con una tarea troceada pueden salir `falta:sin-aprobacion` y `falta:firma-sin-leer` juntas (arquitectura y riesgos, modo 4b).
      - Cada SHA se valida con `^[0-9a-f]{40}$` de verdad (`grep -Eqx` o `[[ =~ ]]`), **no** copiando el `case *[!0-9a-f]*|''` de `:123-125`, que no exige 40 caracteres (riesgos, modo 7). Un SHA que no vale hace salir el paso con error.
   2. **«Firma del approve»** (`GH_TOKEN: ${{ github.token }}`, sin tc2). **Sin `if:`**: si no existe `aprobaciones.txt`, el script sale sin hacer nada (testing: el arnés no evalúa `if:`; arquitectura pedía «solo corre si existe el fichero», que es lo mismo dicho dentro del script).
      - Por cada SHA: `gh api --method GET "repos/$REPO/commits/$sha"` en crudo; `jq -s .` los junta en `$RUNNER_TEMP/carril/firmas.json`. `set -euo pipefail` y sin `||` (no se copia el `|| echo` de `:132`, riesgos modo 7). Precedente: «Ronda anterior», `.github/workflows/revision-ia.yml:271-330`.
   3. **«Carril efectivo»** (sin token; conserva `id: carril` para que `outputs` de `:67-70` no cambien). Si existe `firmas.json`, repite la orden con `--firma "$RUNNER_TEMP/carril/firmas.json"` (ruta absoluta: la orden corre dentro de `cd base`, testing); si no, reutiliza el `carril.json` de la primera pasada. Como mucho dos llamadas a tc2, sin bucles.
      - **Verde solo con `codigo=0`, `resultado=ok` y `claves.puertas == "ok"`** (igualdad exacta, no lista negra), más la condición de tarea leída de `:156`. `sin-evaluar`, ausencia de `puertas` o cualquier valor nuevo es rojo (riesgos modo 4; invariante 1 de dominio).
      - La rama `carril: sin la tarea $id` (`:160-163`) **se conserva** como defensa aunque con `--base` un tc2 correcto ya dé `tarea-no-leida` (testing: si se borra, los casos de TASK-238 de `:4001-4011` dejan de detectar un regex roto).
      - **Rama nueva de rojo** antes del `else` de `:164-167`: con `resultado=rechazada` y `claves.motivo == "puerta"`, título `carril: puertas (<motivos literales unidos con coma>)` y resumen `puertas=<lista> carril=<carril>: <diagnostico de tc2>; que hacer: docs/ci/carril.md, «Puertas»`. `jq` acepta `puertas` como texto o como lista: `(.claves.puertas | if type == "array" then join(",") else . end)` (arquitectura). Hoy ese caso caería en «carril: sin carril (rechazada)», que es engañoso.
      - El resumen del verde (`:159`) añade `puertas=ok`. El delimitador aleatorio (`:169-177`) se queda igual.
2. **`concurrency` en la raíz de `carril.yml`** (arquitectura, con el valor que no falla abierto):

   ```yaml
   concurrency:
     group: carril-${{ github.repository }}-${{ inputs.head-sha }}
     cancel-in-progress: false
   ```

   Sin `github.workflow` en el grupo (en un reutilizable vale el del llamador y el mismo grupo en llamador y llamado cancela al llamador; arquitectura y riesgos, con la documentación de GitHub). Ver el desacuerdo 1 para el `false`.
3. **`publicar`** (`carril.yml:179-229`): sin cambios de lógica.
4. **Cabecera y guía.**
   - Cabecera de `carril.yml:19-20`: qué impone ya (plan aprobado y firmado en funcionalidad y riesgo alto) y qué sale en rojo con motivo literal hasta la parte c (`falta:revision-ia-sin-imponer`, `falta:d6a-sin-imponer`; `crates/tc2/src/seleccion/carril.rs:279-289`). Sin `/task-` en el texto.
   - `docs/ci/carril.md`, «Que hace» (`:9-41`): la orden con `--base/--rama/--firma` en el bloque de `:15-17`, el paso de la firma y quitar «es de TASK-180b» (`:37-41`).
   - Sección nueva **«Puertas»** con la tabla motivo → qué significa → qué hacer (dominio, tabla de motivos), una sola copia. Dice expresamente que `falta:sin-aprobacion` es **el approve del plan** (`tc2 approve`), no la review del PR, y que `firma-sin-leer`, `firma-de-otro-commit` o `no-se-pudo-comprobar` en el título son un fallo de CI, no algo que la persona deba hacer (dominio).
   - En «Limites» (`:144-177`), junto al de `:168-170`:
     - **Verde viejo** (el peligroso, dominio): tras `tc2 approve`, `approve-pedir-cambios`, una desaprobación o una replanificación sin commit nuevo, `carril` no cambia. Un verde viejo deja integrar un plan sin aprobar; un rojo viejo solo bloquea. **Salida segura: empujar** (vale un `git commit --allow-empty`) **o relanzar el run de `verificacion` del PR**: los dos crean un `workflow_run` nuevo con el llamador actual de la rama por defecto. **No se recomienda «Re-run» del run de `carril`**: relanza el llamador y el SHA del reutilizable del disparo original, y tras subir el SHA corre el reutilizable viejo y puede publicar verde sin plan (riesgos, modo 1). Tampoco «Re-run failed jobs», que solo relanza `publicar` con las salidas viejas (testing).
     - `concurrency` evita la carrera entre dos runs del mismo head; **no** refresca tras un approve, que no crea ningún run (dominio, punto 7).
     - **Release `develop`→`main` con código** sale en rojo `sin-tarea` hasta TASK-237 (riesgo aceptado, ver abajo), y **tareas troceadas con rama compartida**: el PR de una parte exige el approve vigente de todas las partes que existan (`tareas_de`, `seleccion/carril.rs:192-214`); hay que planificar y aprobar todas antes del primer PR (dominio).
     - **Al subir el SHA** en un proyecto: funcionalidad y riesgo alto en rojo hasta tener el approve firmado; hotfix a `main`, riesgo alto con 2 o más personas y releases con código, en rojo hasta TASK-237. No subirlo en un proyecto con `carril` exigido en `main` si hay que sacar releases antes de TASK-237.
5. **Adenda en F1-8** (arquitectura): un párrafo bajo «Restricción heredada por TASK-180b» (`F1-8…md:1246-1256`) que responde por escrito: el refresco elegido para esta parte es manual (empujar o relanzar `verificacion`); el automático es de TASK-237; la carrera con `revision-ia` en hotfix no aplica todavía porque hotfix sigue en rojo con `falta:revision-ia-sin-imponer`; la App del agente sigue **sin** `workflows` (F1-10 D7a, `docs/adr/F1-10-carriles-y-modo-automatico.md:68`; F1-8 A13, `:82` y `:90-91`), así que la tabla A13 no cambia.
6. **Tests de xtask y de la guía** (ver Plan de pruebas).
7. **Subida y revisión.** La rama toca `.github/workflows/carril.yml`: la App 5832411 no la puede empujar. **Parada de la persona 1**: Carlos hace el `git push` de la rama de la tarea en su terminal cada vez que el tramo que se sube toque `.github/workflows/` (el primero y cualquier corrección de la revisión al yml); los commits que solo tocan xtask, docs o ADR los sube el agente como siempre. No se reescribe la historia de la rama tras empujarla.

### Parte b (TASK-236b): E2E en `charliebk/taskcodetwo-e2e-github`

Fija el llamador del E2E al **merge commit de 236a en `develop` de TaskCodeTwo**, no a un commit de rama: así el SHA no queda huérfano si hubo `amend` o `push --force` en la revisión (riesgos, modo 6). Pasos en el Plan de pruebas, C2. Si el E2E encuentra un fallo del yml (por ejemplo, que `concurrency` de raíz no se aplica), la corrección va en 236b, con su propia parada de push de Carlos.

## Reutilizacion (Regla 4D)

- Job `calcular` y sus pasos «Version de tc2», checkouts, «Compilar tc2» y «Head del PR como dato» — `.github/workflows/carril.yml:57-133` — ya traen la base, el head como dato y la rama de estado (`:132`) con `contents: read`; no se añade job ni permiso (arquitectura).
- Script de «Carril efectivo» — `carril.yml:134-177` — es la base del primer y del tercer paso: misma lista de rutas (`:145`), misma expresión de la tarea (`:147`, una sola vez), mismo `|| codigo=$?` (`:150`), misma rama de tarea no leída (`:155-163`) y mismo delimitador aleatorio (`:169-177`). No se copia: se parte.
- Volcado en crudo de la API y la decisión en tc2 — «Ronda anterior», `.github/workflows/revision-ia.yml:271-330` — mismo `gh api --method GET` y `jq` (arquitectura).
- Contrato JSON de `tc2 carril` con puertas — `crates/tc2/src/seleccion/carril.rs:159-180` (`puertas` texto u objeto lista, `aprobaciones` solo con `sin_leer`), deserializador único de `--firma` `firmas_de_json` en `crates/tc2/src/plataforma/github.rs:349` — el workflow no reinterpreta nada en bash; no se toca código de tc2.
- `concurrency` de un reutilizable con `cancel-in-progress: false` — precedente `.github/workflows/verificacion.yml:323-329` (arquitectura).
- Arnés de tests de workflows — `run_del_paso` (`xtask/src/workflows.rs:1108`) y `bash` (`:1166`) — se reutilizan; `el_check_carril_falla_cerrado` (`:3948`) se amplía en su sitio con el arnés de tres pasos en vez de escribir otro test; su parte de `publicar` (`:4020-4081`) no cambia.
- `el_workflow_del_carril_pasa_el_lint` (`:3867`), `lint_carril` (`:646`) y perfiles `CARRIL` (`:493`) y `LLAMADOR_CARRIL` (`:481`) — se reutilizan tal cual; el perfil no cambia.
- Forma de leer un grupo de `concurrency` — `la_concurrencia_es_por_pr_o_ref` (`:2083`) — se copia solo su forma de lectura, apuntada a la raíz de `carril.yml` (mira `jobs.ejecutar` de `verificacion`, no sirve tal cual; testing).
- Fixture de la respuesta de `GET commits/{sha}` — `commit_api`, `crates/tc2/tests/carril.rs:266` — es la forma que imita el `gh` de pega de xtask (xtask no depende de tc2); comentario recíproco en los dos sitios (testing, «cómo envejece» 1).
- Test de la guía — junto a `la_doc_del_carril_nombra_los_tipos_de_rama_de_tarea` (`crates/tc2/tests/carril.rs:863`), con su misma lectura del doc.
- Repo E2E, identidades (App 5832411 con `TC2_E2E_REPO`, `TC2_E2E_APP_ID`, `TC2_E2E_APP_CLAVE` por ruta) y llamador `workflow_run` de TASK-255 — se reutilizan; solo cambia el SHA de `uses:`.
- **Nuevo**: ningún workflow, función, perfil, orden de tc2 ni fichero. Los tres pasos salen de partir uno; la sección «Puertas» de la guía es texto nuevo porque no hay ningún sitio que explique los motivos a la persona (el diagnóstico `CARRIL_PUERTA`, `crates/tc2/src/i18n/catalogo/seleccion.rs:13`, es genérico).

## Desacuerdos entre roles, y como se resuelven

1. **`cancel-in-progress`** — ronda 1 y testing: `true` / arquitectura: `false` — **gana arquitectura**, que es la opción que no falla abierta. Con `true`, el run viejo cancelado sigue corriendo `publicar` (`if: always()`, `carril.yml:182`; un job con `always()` no se cancela, según la documentación de GitHub que citan arquitectura y riesgos) y puede publicar **después** del run nuevo: un rojo «incompleto (calcular: cancelled)» o, peor, un verde viejo tras una desaprobación, que `filter=latest` tomaría. Con `false`, el nuevo espera a que el viejo acabe entero, `publicar` incluido; un tercero sustituye al pendiente, y un pendiente cancelado no corre ningún job. Coste: esperar un `calcular` (5-8 min). El test de forma de testing se ajusta a `false`.
2. **Salida del verde viejo** — arquitectura: «Re-run» del run de `carril` / riesgos: lo provoca el modo 1 (verde sin plan con el reutilizable viejo); relanzar `verificacion` o empujar / dominio: `verificacion` en este repo tarda más de 40 min — **gana riesgos**: la guía recomienda **empujar** (commit vacío) como salida principal y relanzar `verificacion` como alternativa; el «Re-run» de `carril` sale solo como advertencia. Es la decisión que dio el orquestador. El coste de dominio se contiene porque empujar dispara un run nuevo sin esperar a nada viejo, y el agente puede hacerlo con su App (resuelve la pregunta 4 de dominio: quién relanza).
3. **Orden de la subida del llamador en el E2E** — arquitectura: PR a `develop` primero (lo juzga el reutilizable viejo), luego `main` / riesgos: primero `main`, que es el que corre — **se resuelve sin PR**: como no hay PR del llamador (Carlos hace `git push` directo, el E2E tiene 0 rulesets), no hay nada que juzgue el reutilizable nuevo y desaparece el motivo de arquitectura. Queda lo de riesgos: la evidencia vale solo con runs nacidos **después** de que `main` tenga el SHA nuevo, comprobado con `referenced_workflows[].sha`. Orden: `develop` y después `main`, en la misma sesión. Si Carlos prefiere PR, se aplica el orden de arquitectura.
4. **Título del rojo** — arquitectura: `carril: falta <motivos>` / dominio: texto para personas (`carril: falta el approve del plan (TASK-NNN)`) — **mixto con dueño claro**: el título lleva los **motivos literales** (gana arquitectura: es lo que ya dice tc2, estable para los tests y sin una tabla de traducción en bash que duplique tc2 y envejezca), con el formato `carril: puertas (<motivos>)` para no repetir «falta falta:» (el problema que señala dominio). La explicación para la persona va en la sección «Puertas» de la guía y el resumen remite a ella (gana dominio en el qué; la guía es la única copia). Carlos lo puede cambiar (pregunta 4 de «Decisiones»).
5. **`if:` en «Firma del approve»** — arquitectura: el paso corre solo si hay SHA / testing: sin `if:`, el script sale solo — **gana testing**: mismo comportamiento y el arnés de xtask lo prueba; un `if:` mal escrito solo lo vería el E2E.
6. **Cómo provocar el rojo en el E2E** — testing: tarea sin approve y rama de tarea creada a mano / dominio: lo más fiel es replanificar con el PR abierto (rojo real del flujo de tc2) — **gana testing**, por coste (PoC mínimas): la vía de dominio pide dos `tc2 approve` de Carlos en vez de uno. Lo que se pierde (la transición verde→rojo tras replanificar) queda probado en xtask y escrito como límite; se dice en `## Resultado`.
7. **Permiso `workflows` para la App 5832411** — arquitectura y riesgos lo veían como opción con coste (choca con F1-10 D7a y F1-8 A13) / testing y dominio lo daban por hecho — **cerrado por decisión de la persona**: no se da. Toda subida de `.github/workflows/` la hace Carlos. Desaparecen el modo 3 de riesgos y la adenda que habría que escribir; la recomendación de riesgos de atar la evidencia a un run concreto se mantiene igual.
8. **Release `develop`→`main` en rojo** — riesgos: o se acepta por escrito o se cambia la puerta / dominio: aceptar con seguimiento (a) — **gana dominio**, ver «Riesgos aceptados».

**Alarma**: esta vez los roles discrepan en siete puntos, con argumentos propios: no hay señal de contexto copiado. Sí coinciden los cuatro en los hechos nuevos (33943 borrada, llamador `@a5197c0f`, líneas movidas), cada uno comprobado por su cuenta. No faltó ninguna salida.

## Riesgos aceptados y que los contiene

- **Release `develop`→`main` con código en rojo `sin-tarea`** (riesgos modo 2, dominio) — se acepta hasta TASK-237 como riesgo con seguimiento. Motivo para no arreglarlo aquí aunque serían pocas líneas (saltar `puerta_del_plan` si `tipo == "release"` y no hay tareas, `seleccion/carril.rs:290-292`): es **aflojar una puerta** de tc2, decidida por TASK-235 y F1-10, dentro de una tarea de workflow de riesgo alto que no planificó ese cambio, sin ADR ni E2E propio; y falla cerrado. Lo contiene: ningún consumidor tiene el SHA nuevo hasta que lo suba a mano; TaskCodeTwo no tiene llamador de `carril` (riesgos); el límite queda escrito en la guía con la advertencia de no subir el SHA si hay releases pendientes. **Seguimiento**: Carlos decide si va en TASK-237 o en una tarea nueva antes de que Topoplanet suba el SHA (se propone «la release no exige plan propio: exige que no haya tarea sin approve entre las que trae», que es de F1-10).
- **Tareas troceadas con rama compartida**: el PR de una parte exige el approve de todas las partes que existan (dominio). Es código de TASK-235; aquí se documenta («planifica y aprueba todas las partes antes del primer PR») y se propone un seguimiento.
- **Verde viejo** tras replanificar o desaprobar sin push — límite escrito con la salida segura; el refresco automático es de TASK-237. Lo contiene: en el flujo normal `tc2 start` exige el approve antes de abrir el PR (dominio), así que solo pasa al replanificar con el PR abierto.
- **«Re-run» del run de `carril` tras subir el SHA corre el reutilizable viejo** (riesgos modo 1) — no se puede impedir desde el yml nuevo (lo que corre es el viejo). Lo contiene: la guía no lo recomienda y lo advierte; la evidencia del E2E solo usa runs con `referenced_workflows[].sha` del SHA nuevo. Comportamiento según la documentación de GitHub; no se reproduce en el E2E (PoC mínimas).
- **Hotfix a `main` y riesgo alto con 2 o más personas** en rojo con motivo hasta TASK-237 — decisión de Carlos del 2026-12-19. El E2E, con una persona, no ejercita `d6a-sin-imponer` (dominio).
- **Suposición sin verificar: el GITHUB_TOKEN con `contents: read` devuelve `commit.verification` y `committer`** de un commit de la rama de estado — es lo primero que mira el E2E. Si `committer` sale `null`, rojo (`falta:firma-no-vale`), nunca verde (riesgos modo 8).
- **Suposición sin verificar: `concurrency` de raíz en un `workflow_call`** — la documentación solo trata `jobs.<id>.concurrency` (arquitectura, riesgos). Lo contiene E3 del E2E. Plan B: **mover** (no copiar) el grupo al job `carril` del llamador de `docs/ci/carril.md:85-94`, con otro nombre de grupo; si se copia y queda en los dos, el llamador se cancela y no hay check (riesgos modo 5). Coste del plan B: los llamadores ya desplegados no lo traen hasta editar su fichero, y hace falta un test del bloque de la guía (`lint_llamador_carril` no mira `concurrency`, testing).
- **Al subir el SHA en el E2E, un PR abierto de funcionalidad pasaría a rojo** — hoy no hay ninguno (riesgos). Vuelta atrás: el llamador a `@a5197c0f` en `main` y `develop`, **nunca a `@ad81e38c`** (el llamador actual pasa `motivo-rojo` y un reutilizable anterior a TASK-255 no la declara: el E2E se quedaría sin `carril`; riesgos).
- **Deriva del JSON entre tc2 y los fixtures de xtask** — la contiene la igualdad exacta `== "ok"` y el comentario recíproco entre `el_check_carril_falla_cerrado` y `puertas_cumplidas_dan_verde` / `firma_sin_leer_de_otro_commit_o_ilegible_da_rojo` (`crates/tc2/tests/carril.rs:449`, `:390`) (testing).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; se respeta: 3 para C1 y un E2E en 4 pasos para C2):

### C1 — `carril.yml` calcula la puerta con `contents: read` y `concurrency` por head-sha, documentado (parte a; sin red)

1. **`el_check_carril_falla_cerrado` ampliado** (`xtask/src/workflows.rs:3948`). **El arnés cambia** (testing): ejecuta en orden los `run:` de «Puertas sin firma», «Firma del approve» y «Carril efectivo» con `RUNNER_TEMP` común; `tc2` de pega que guarda `"$@"` en `llamadas.txt` y responde según los argumentos (con `--firma F` comprueba que `F` existe desde `base/` y que contiene el SHA esperado); `gh` de pega que guarda cada `commits/<sha>` pedido y responde con la forma de `commit_api`. Los casos que deben salir con error se aceptan como `Err` de `bash()` (hoy hay `assert!(r.is_ok())`, `:3977`). Fixtures con la forma real: `puertas` y `aprobaciones` como listas en el rojo (testing, trampa 2).

   | Caso | Esperado | Mutación que lo pone rojo |
   |---|---|---|
   | `ok` + `puertas:"ok"`, rama `fix/task-001-x` | `success`; resumen con `puertas=ok`; `llamadas.txt` con `--base develop --rama fix/task-001-x --tarea TASK-001` | quitar `--base`/`--rama`; quitar `puertas=` del resumen |
   | `ok` + `puertas:"sin-evaluar"`; `ok` sin `puertas`; `ok` + `puertas:"otra-cosa"` | `failure` | la condición de `:156` sin `puertas`; `// "ok"`; `!= "sin-evaluar"` |
   | `rechazada`, `motivo:puerta`, `puertas:["falta:sin-aprobacion"]`, código 3 | `failure`; título `carril: puertas (falta:sin-aprobacion)`; `gh` sin llamar | título genérico del `else`; llamar a `gh` sin SHA |
   | 1ª `["falta:firma-sin-leer"]` + `aprobaciones:[S1]` → 2ª `ok`/`"ok"` | `success`; `gh` pidió `commits/S1`; 2ª llamada con `--firma` a una ruta que existe desde `base/` | no pasar `--firma`; ruta relativa; no hacer la 2ª |
   | igual con `aprobaciones:[S1,S2]` | `gh` pidió los dos; `firmas.json` con 2 objetos | quedarse con el primero |
   | `aprobaciones:["abc;touch pwned"]`, SHA de 39 o en mayúsculas | el paso sale ≠ 0, `gh` sin llamar, no existe `pwned` | quitar la validación de 40 hex |
   | 2ª vuelve a `firma-sin-leer` o `firma-no-vale` | `failure`, solo 2 llamadas a tc2 | bucle; tomar el código de la 1ª |
   | 1ª `["falta:firma-sin-leer","falta:d6a-sin-imponer"]` → 2ª `["falta:d6a-sin-imponer"]` | `failure`, título con `d6a-sin-imponer` | título de la 1ª llamada |
   | ramas `chore/task-999-x` y `chore/task-999a-x` (TASK-238) | `--tarea TASK-999` / `--tarea TASK-999a` en `llamadas.txt` | regex sin `chore` o sin `[a-z]?` |

   Los fixtures `ok` y `sin_tarea` de hoy (`:3980-3981`) ganan `"puertas":"ok"`: sin eso sus asserts de `success` pasan a `failure` (testing).
2. **Test de forma nuevo**, junto a `el_workflow_del_carril_pasa_el_lint`: `concurrency` **de la raíz** con grupo que contiene `inputs.head-sha` y `github.repository`, sin `github.ref`, `github.run_id` ni `github.workflow`, y `cancel-in-progress: false`; ningún paso cuyo `run:` contenga `tc2 carril` tiene `GH_TOKEN` ni `TOKEN` en `env:`; el único paso de `calcular` con `GH_TOKEN` además de «Version de tc2» no contiene `tc2 `; `calcular` sigue con `contents` y `actions` (ya en `:3880`). Mutaciones: quitar el grupo; grupo por `github.ref` (con `workflow_run` todos los PR compartirían grupo) o por `run_id`; `cancel-in-progress: true`; `GH_TOKEN` en «Carril efectivo»; llamar a tc2 dentro de «Firma del approve». No se añade un assert de «ningún `|| true`» de comportamiento: su mutación no cambia el resultado (sigue rojo), testing.
3. **Test de la guía** junto a `la_doc_del_carril_nombra_los_tipos_de_rama_de_tarea` (`crates/tc2/tests/carril.rs:863`), con frases que **hoy no están** (testing, trampa 5): nombra `git commit --allow-empty` y `verificacion` como salida del verde viejo, advierte que el «Re-run» del run de `carril` corre el llamador del disparo original, nombra `concurrency`, tiene la sección «Puertas» con `falta:sin-aprobacion` y ya no contiene «es de TASK-180b». Mutaciones: borrar el límite; recomendar «Re-run»; dejar la frase vieja. Sin ejemplos nuevos con `` `<tipo>/task-NNN-...` `` (ese test exige una aparición).

Verificación local: los tests de `xtask` y `crates/tc2/tests/carril.rs`, con target propio y sin solapar con otra verificación en marcha.

### C2 — E2E: sin cambiar los ajustes de Actions ni los rulesets del E2E, el check `carril` da rojo sin plan aprobado y verde con él (parte b; GitHub real)

Precondiciones y evidencia común (riesgos, testing):
- Antes de E0 y después de E3, en solo lectura: `GET repos/{e2e}/actions/permissions`, la lista de políticas (0) y `GET repos/{e2e}/rulesets` (0). Tienen que ser iguales.
- Cada run citado como evidencia: `id` del check-run, `app.id = 15368`, `details_url` del run, run con `event == workflow_run`, `referenced_workflows[].sha` = SHA de 236a. Se listan **todos** los check-runs `carril` del head y vale el último por `completed_at`/`id`; ni `gh pr checks` ni la UI (testing, trampa 11).

Pasos:
- **E0. Llamador nuevo** — **Parada de la persona 2**: Carlos sube con su `git push`, en `develop` y luego en `main` del E2E, el cambio del `uses:` de `@a5197c0f` al merge commit de 236a. Mutación: dejarlo en `@a5197c0f` (E1 saldría verde).
- **E1. Rojo** — el agente (App 5832411) crea en su clon del E2E una tarea `feature` con su plan sin aprobar, empuja una rama `feature/task-NNN-...` que **solo** toca rutas de funcionalidad (nada en `.github/`: daría riesgo alto, testing trampa 9) y abre el PR. El último check-run: `failure`, título `carril: puertas (falta:sin-aprobacion)`; en el log, `"motivo":"puerta"` y «Firma del approve» sin llamadas a `gh`; la sección «GITHUB_TOKEN Permissions» de `calcular` solo con `Contents: read` y `Actions: read`. Mutación: revertir los pasos nuevos (verde).
- **E2. Rojo → verde en el mismo PR** — **Parada de la persona 3**: Carlos lanza `tc2 approve` de esa tarea en su clon del E2E, con `TC2_TOKEN_PERSONA` y su clave de firma. Antes de refrescar, el check sigue rojo (nada recalcula solo). El agente empuja un `git commit --allow-empty` a la rama del PR (la salida que recomienda la guía). El último check-run del head nuevo: `success`, `puertas=ok` en el resumen; en el log, la 1ª llamada con `falta:firma-sin-leer` y `aprobaciones:[S]` (S = SHA del approve en `origin/taskcodetwo/tareas`), `commits/S` con `verification.verified=true` y `committer` `charliebk`, `type=User`, y la 2ª llamada con `"puertas":"ok"`. Mutación: 2ª llamada sin `--firma` (se queda en `firma-sin-leer`).
- **E3. `concurrency`** — dos runs de `carril` sobre el mismo head con solape: relanzar el run de `verificacion` del PR y, cuando su `workflow_run` haya creado el run B de `carril`, relanzar el run A ya terminado (nacido tras E0). Lo lanza quien tenga `actions: write` en el E2E: se comprueba en solo lectura si la App 5832411 lo tiene; si no, **parada corta de la persona** (Carlos lanza los dos `gh run rerun`). La prueba exige **ver el solape**: un run en `pending` por el grupo `carril-...` (con `false` no debe haber `cancelled` de un run en curso); el último check-run es del run que empezó el último, y no hay ningún «incompleto (calcular: cancelled)» posterior. Dos verdes seguidos sin solape no prueban nada (testing, trampa 10). Si no se aplica en la raíz, plan B en 236b.

Lo que **no** se pide: App del revisor (5846307), suscripción, `revision-ia`, ni el permiso `workflows` de la App del agente.

Limpieza al terminar (sin preguntar, tras comprobar que no queda nada sin subir): cerrar el PR de prueba, borrar su rama, cancelar o cerrar la tarea de prueba en la rama de estado del E2E (no se borra, pero no debe ensuciar futuros E2E; riesgos) y borrar el clon en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-236-e2e`. El llamador nuevo se queda. En `## Resultado` se guardan `run_id`, ids de check-run y `referenced_workflows[].sha` como evidencia reproducible, en vez de prometer repetir el E2E (testing).

## Lo que necesita decision de una persona

- Aprobar este plan con `tc2 approve TASK-236` (RR-04), y con él el troceo y la reformulación del criterio 2 (abajo).
- **Paradas de la persona durante la implementación** (la App 5832411 no tiene ni tendrá `workflows`):
  1. 236a: `git push` de la rama de la tarea cada vez que el tramo a subir toque `.github/workflows/` (la primera subida y cualquier corrección del yml en la revisión).
  2. 236b, E0: `git push` del llamador del E2E en `develop` y en `main`, con el SHA del merge de 236a.
  3. 236b, E2: `tc2 approve` de la tarea de prueba del E2E (el agente no aprueba).
  4. 236b, E3, solo si la App no tiene `actions: write`: los dos `gh run rerun`.
  5. `tc2 approve` y `tc2 finish` de 236a y 236b, como siempre.
- **Precondición para E2**: la clave de firma de Carlos dada de alta en GitHub como clave de firma, con un correo enlazado a su cuenta, y `charliebk` en `.taskcode/personas.yml` de `develop` del E2E (ya está, dominio).

## Decisiones de la persona

Ya tomadas por Carlos y el orquestador (aplicadas):
- **Sin permiso `workflows`** para la App 5832411 (F1-10 D7a, F1-8). Las subidas de `.github/workflows/` las hace Carlos (paradas 1 y 2).
- **Criterio 2 reformulado.** Texto exacto propuesto:
  `E2E: sin cambiar los ajustes de Actions ni los rulesets del E2E, el check carril da rojo sin plan aprobado y verde con el`
  (la política 33943 se borró en TASK-255; recrearla volvería a abrir `pull_request_target`, riesgos). No hay orden en `docs/referencia.md` para editar criterios: se aplica con el mecanismo del orquestador; si no se puede, la desviación consta en `## Resultado`. Con el troceo, este criterio pasa a 236b y el criterio 1 a 236a.

Resueltas con la opción recomendada (Carlos las puede cambiar):
1. **`concurrency`**: en la raíz, `cancel-in-progress: false` (desacuerdo 1). Alternativa: `true`, descartada porque puede publicar fuera de orden.
2. **Salida del verde viejo**: empujar (commit vacío) o relanzar `verificacion`; nunca «Re-run» del run de `carril` (desacuerdo 2).
3. **Release `develop`→`main` en rojo `sin-tarea`**: riesgo aceptado hasta TASK-237, con seguimiento; no se arregla aquí (ver «Riesgos aceptados»). Alternativa: tarea nueva antes de que un consumidor suba el SHA.
4. **Título del rojo**: motivos literales `carril: puertas (<motivos>)` y la explicación en la sección «Puertas» de la guía. Alternativa de dominio: textos para personas en el título (`carril: falta el approve del plan (TASK-NNN)`), con una tabla en el workflow.
5. **E2E con un solo approve** de Carlos (rojo sin plan → approve → push → verde). Alternativa de dominio, más fiel y más cara: approve → verde → replanificar → rojo → approve → verde (dos approves). Si Carlos no puede aprobar en el E2E, se puede reutilizar un approve firmado existente en un PR nuevo, pero no prueba el paso de rojo a verde: solo con su visto bueno.
6. **Llamador del E2E por `git push` directo** de Carlos, `develop` y luego `main` (desacuerdo 3). Alternativa: PR a `develop` primero.
7. **Tareas troceadas con rama compartida**: se documenta el límite; seguimiento para que la puerta exija solo las partes en curso o aprobadas (cambio de `seleccion/carril.rs`, fuera de alcance).
8. **Seguimiento sin bloquear** (dominio, pregunta 6): comprobar si el `approve-hito` que sale del panel (TASK-223) va firmado con la clave de Carlos y un correo enlazado; si no, toda aprobación por lote daría `falta:firma-no-vale` en CI.

## Troceo

Recomendado trocear en dos partes, en este orden:

- **TASK-236a — workflow, tests y guía** (≈ 100 min). Criterio: `carril.yml calcula la puerta con contents: read y concurrency por head-sha, documentado en docs/ci/carril.md`. Alcance: pasos 1-7 de la parte a (tres pasos en `calcular`, `concurrency`, cabecera, guía con «Puertas» y límites, adenda de F1-8, los tres tests de C1). Una parada de push de Carlos.
- **TASK-236b — E2E** (≈ 90 min más las esperas de la persona). Depende de 236a integrada. Criterio: el criterio 2 reformulado. Alcance: C2 (E0-E3), limpieza y, si el E2E lo pide, la corrección del yml (por ejemplo, el plan B de `concurrency`), con su propia parada de push.

Por qué, frente a la ronda 1 (que no troceaba porque «el yml sin E2E queda sin evidencia real»):
- El SHA que fija el E2E pasa a ser el **merge commit de 236a en `develop`**, que no se reescribe: elimina el modo 6 de riesgos (SHA huérfano tras `amend` o `push --force` en la revisión).
- Integrar 236a sin E2E no cambia nada para nadie: los consumidores fijan el reutilizable por SHA y no lo tienen hasta subirlo, y TaskCodeTwo no tiene llamador de `carril`. La guía dice que el SHA no se sube hasta que 236b dé evidencia.
- Separa el trabajo del agente (236a, casi sin esperas) del que depende de Carlos y de los tiempos de GitHub (236b, tres paradas), y deja cada ciclo de revisión corto.
- Coste: si el E2E encuentra un fallo del yml, hace falta otro SHA y otra subida de Carlos en 236b. Se acepta: el mismo fallo sin trocear costaría lo mismo y además reabriría la revisión de todo.

### Decision del orquestador: no se trocea (2026-12-24)

Se aprueba entera, en dos fases internas en el orden de arriba (a: workflow, tests y guia; b: E2E). Motivos:

- tc2 no tiene orden `trocear` y la tarea ya tiene rama, worktree y criterios en la rama de estado; partirla exigiria dar de alta tareas nuevas y reescribir criterios, que el agente no puede editar.
- El riesgo del SHA huerfano (modo 6 de riesgos) se contiene igual: el E2E fija un commit de la rama ya publicado y en la rama no se hace `amend` ni `push --force`; tras el merge el commit sigue alcanzable desde develop.
- El criterio 2 no se puede reformular con tc2: el texto propuesto arriba se aplica como evidencia y la desviacion (politica 33943 borrada en TASK-255) queda en `## Resultado`.
