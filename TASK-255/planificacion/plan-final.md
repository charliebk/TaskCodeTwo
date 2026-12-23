# Plan — TASK-255: carril con workflow_run sin pull_request_target y E2E sin la politica 33943 (parte b de TASK-205)

(Ronda 2: re-planificacion porque el carril real es riesgo-alto. Sustituye entero al plan de ronda 1. La implementacion de ronda 1 ya esta en la rama de la tarea, commit bfadc918 del worktree `.taskcodetwo/worktrees/TASK-255`: llamador `workflow_run` en `docs/ci/carril.md`, perfil `LLAMADOR_CARRIL` con sus tests, adenda en F1-8, cabecera de `carril.yml` y guia de init. Este plan dice que se ANADE o CAMBIA sobre bfadc918. No hay `cambios-pedidos-1.md`: la persona no pidio cambios sobre la ronda 1.)

Roles: arquitectura y riesgos reutilizan su salida de ronda 1 (de TASK-205) sin relanzarse (lo dicen sus notas); testing y dominio son nuevos de ronda 2 y leyeron bfadc918. No falta ninguna salida. Hay desacuerdos reales (abajo), sobre todo de dominio contra lo que la ronda 1 llamo «falla cerrado».

## Enfoque propuesto

Duracion estimada: 75 min (de bfadc918 al cierre con merge; senales: 5 ficheros (`.github/workflows/carril.yml` una entrada solo anadida y su rama en `publicar`, `docs/ci/carril.md` llamador y limites, adenda F1-8, `xtask/src/workflows.rs` tests, cabecera de `carril.yml`), 2 capas (lint/tests y E2E real), 3 criterios, esperas de runs en el E2E y un `init --simular` de la persona)

Lo ya hecho en bfadc918 se conserva (perfil `LLAMADOR_CARRIL` `xtask/src/workflows.rs:481`, tests `:3576` y `:3593`, adenda F1-8 `:1199-1236`, guia de init). Sobre eso, en este orden:

1. **`carril` en ROJO con motivo en lugar de no publicar** (decision tomada, ver desacuerdo D1). Entrada nueva **solo anadida** en el reutilizable `.github/workflows/carril.yml`:
   - `inputs.motivo-rojo` (`type: string`, `default: ""`). Valores admitidos, lista cerrada: `varias-bases`, `fork`, `sin-pr`, `base-unica-caida`.
   - `calcular` lleva `if: inputs.motivo-rojo == ''`: con motivo no compila tc2 ni trae el head.
   - `publicar` (ya tiene `if: always()`, `carril.yml:194`) recibe `MOTIVO: ${{ inputs.motivo-rojo }}` por `env:`; si no esta vacio publica `failure` con titulo y resumen fijos segun el motivo (texto del reutilizable, no del llamador; un valor fuera de la lista da `failure` «motivo desconocido»). Nunca puede dar verde por esa via: la condicion de verde actual (`RESULTADO == success && CONCLUSION == success`, `:217`) se mantiene y se exige ademas `MOTIVO` vacio.
   - Textos: `varias-bases` → «el SHA tiene PR abiertos a mas de una base: abre un PR por base con commits distintos»; `fork` → «PR desde un fork: sin tarea en la rama de estado; trae los commits a una rama de tarea propia (`tc2 start`) y abre el PR desde ella»; `sin-pr` → «el run de verificacion no trae PR: relanza o empuja de nuevo»; `base-unica-caida` → «el job base-unica del llamador fallo».
   - Contrato: ninguna entrada se quita ni se renombra; un llamador viejo (sin `motivo-rojo`) sigue igual (riesgos, compatibilidad; precedente `revision-ia.md:198`).
2. **Llamador de `docs/ci/carril.md` (seccion «Llamador»)**, sobre el de bfadc918:
   - `base-unica` deja de fallar: `if: github.event.workflow_run.event == 'pull_request'` (ya sin `pull_requests[0] != null`, para que forks y runs sin PR lleguen al rojo), `permissions: {}`, y su paso «Una sola base» escribe `motivo=` en `$GITHUB_OUTPUT`: `PRS` vacio y `HEAD_REPO != REPO` → `fork`; `PRS` vacio y mismo repo → `sin-pr`; mas de una `base.ref` distinta → `varias-bases`; si no, vacio. `HEAD_REPO` (`workflow_run.head_repository.full_name`) y `REPO` van por `env:`, nunca en el `run:`. Sale con `outputs: motivo`.
   - `carril`: `needs: base-unica`, `if: ${{ !cancelled() }}` y `motivo-rojo: ${{ needs.base-unica.result != 'success' && 'base-unica-caida' || needs.base-unica.outputs.motivo }}`. **Ojo con el orden**: la forma `result == 'success' && motivo || 'base-unica-caida'` es incorrecta, porque un motivo vacio es falso y daria `base-unica-caida` en el caso bueno (aportacion del unificador; la cubre N2). `base` y `rama` siguen como en bfadc918 (con `pull_requests` vacio llega `base` vacia, pero `calcular` no corre).
   - Permisos sin cambio: el unico `write` sigue siendo `checks` en el job que llama al reutilizable. `LLAMADOR_CARRIL` no cambia.
3. **Correccion de `carril.md:84-87`** (dominio 5): el texto «se sustituye uno por otro en la misma rama» no es posible. Queda: `workflow_run` corre solo el llamador de la rama por defecto, y `pull_request_target` corria el de la base de cada PR; por eso hay que quitar el llamador viejo de **todas** las ramas base (si no, alli donde `pull_request_target` este permitido publica un segundo `carril`, y donde no, deja `startup_failure` de ruido) y poner el nuevo en la rama por defecto. Se deja tambien en las demas ramas largas para que release y hotfix no lo diverjan. Por eso el E2E lo cambio en `main` y en `develop` (dominio 6).
4. **Procedimiento de migracion** en `carril.md` (dominio 5; huevo y gallina de riesgos): en un repo publico con rulesets que exigen `carril` y el llamador viejo bloqueado, el PR que trae el llamador nuevo no puede recibir `carril`. Pasos: (1) un admin quita a mano `carril` de los checks exigidos (tc2 no tiene orden para quitar rulesets, F1-8 D3); (2) tarea que pone el llamador nuevo y quita el viejo, PR a `develop`, merge; (3) llevarlo a la rama por defecto (release u hotfix; nada si la rama por defecto es `develop`); (4) un PR cualquiera: comprobar que `carril` llega con `event == workflow_run`; (5) `tc2 init --aplicar-puertas` restaura los rulesets. El SHA de `uses:` del reutilizable puede quedarse igual (contrato sin cambios). Ni `init` ni `doctor` detectan el llamador viejo: limite documentado; detectarlo es seguimiento S3.
5. **Limites nuevos en `carril.md`** y en la adenda F1-8 (reescribir los tres puntos de «Limites aceptados», `F1-8:1222-1227`, que hoy dicen «no publica»):
   - Forks, varias bases, run sin PR y `base-unica` caida: `carril` **en rojo con motivo**, no ausencia (dominio 1 y 2). El motivo de forks es que no tienen tarea en la rama de estado y su `head_branch` podria nombrar una ajena, no el de `revision-ia` (secretos, F1-15 d7) (dominio 2).
   - Renombrar `verificacion` o ponerle `paths:` sigue dejando sin check (no hay run que lo dispare): limite, como en bfadc918 (arquitectura, su mayor preocupacion).
   - `carril` aparece al terminar `verificacion` (minutos), no a los segundos (dominio 3, MENOR).
   - Cola de merge (`merge_group`, F1-7): el `if:` de `base-unica` descarta esos runs y la cola se atasca con `carril` obligatorio; ya pasaba con el viejo. Limite documentado; soporte es seguimiento S4 (decision por defecto, dominio pregunta 5).
   - `verificacion` corre en `opened`, `synchronize` y `reopened`: cambiar la base de un PR (edicion) sin push no recalcula `carril` hasta otro push o re-run (aportacion del unificador; el viejo tenia los mismos tipos segun dominio 4).
6. **Restriccion heredada por TASK-180b** en la adenda F1-8 (dominio 4, IMPORTANTE), sustituyendo la ultima frase de `F1-8:1234-1236`: con `workflow_run` cae F1-5:442 («se relanza con cada review, cada edicion de la descripcion y cada push»). Hoy es correcto porque `carril.yml:162` no impone puertas; pero TASK-180b no puede basar sus puertas (plan aprobado, dos aprobaciones en riesgo alto, `## Resultado`, `revision-ia` en hotfix) en `carril` sin un refresco que no dependa de un push (re-run del run de `carril`, otro disparador, o relanzarlo desde `tc2 finish`), y debe resolver la carrera estructural en hotfix: `carril` y `revision-ia` cuelgan del mismo `workflow_run` de `verificacion` y corren a la vez (F1-5:593). Se deja como restriccion escrita, no como pregunta.
7. **Cabecera de `carril.yml`** (`:21-44`): se reduce a un puntero a `docs/ci/carril.md` mas la frase de contrato. Hoy duplica un llamador incompleto (sin `base-unica`) que nadie prueba (testing, envejecimiento 2; Duplicacion de la Regla 4D).

## E2E (repo `charliebk/taskcodetwo-e2e-github`, publico, rama por defecto `main`)

Ya obtenido (no se repite): llamador de bfadc918 en `main` (c0dab4c) y `develop` (47c447a); PR 52: `carril` por `workflow_run` en verde antes del borrado (run 51339117550) y despues (run 51341164719, check-run 158613302010, App 15368); politica 33943 borrada (0 politicas); PR 52 mergeado con merge commit 628038b (padres 47c447a y f29c162). Esto ya es la evidencia del criterio 1 con el llamador de bfadc918.

Como el llamador cambia (paso 2) hay que volver a desplegarlo y probarlo. **Cuidado con el orden** (aportacion del unificador): si el llamador nuevo se empuja directo a `develop`, la cabeza de `develop` deja de ser 628038b y pasa a ser un commit normal sin `carril`, e `init --aplicar-puertas` daria `puertas-sin-origen`. Por eso en `develop` entra por PR con merge commit:

1. Empujar el llamador nuevo (con `@` el SHA de la rama de TASK-255 que trae `motivo-rojo`) a `main` del E2E, directo como c0dab4c (el E2E tiene 0 rulesets).
2. Rama con el mismo llamador para `develop` → PR 53 a `develop`: `verificacion` y despues `carril` en verde con `event == workflow_run`.
3. Varias bases en real (recomendado, porque la publicacion en rojo es codigo nuevo y N1 no prueba la API): abrir un segundo PR desde la misma rama a `main` → `carril` en rojo `varias-bases` sobre el head; cerrar ese PR sin mergear; relanzar el run de `verificacion` del PR 53 → `carril` vuelve a verde (gana el ultimo). Cerrar un PR se puede reabrir: no es irreversible.
4. Mergear el PR 53 con merge commit (sin fast-forward).
5. **Carlos** lanza `tc2 init --simular --aplicar-puertas --json` (binario con TASK-254) sobre `develop` integrado: sale `ok` sin `puertas-sin-origen` ni `faltan`. `--simular` ejercita `preparar_puertas` (`inventario.rs:344`) sin escribir (testing §1). Si Carlos lanza tambien el `init` real, el borrado posterior de los rulesets de prueba lo autoriza el.

Forks en real: no se prueba. Hace falta otra cuenta con un fork y no hay ninguna lista; queda como limite no demostrado en real (testing 8), con N1 como unica red.

## Reutilizacion (Regla 4D)

- `publicar` de `carril.yml:191-228`: se reutiliza para el rojo con motivo (solo una rama mas en su `run:`). No se crea un segundo publicador en el llamador: eso duplicaria el `gh api POST check-runs` y daria `write` a un job con `run:` del llamador (D1).
- Patron `if: always()` + rojo por defecto de `publicar` (`:194`, `:217-222`): ya falla cerrado ante `calcular` saltado; el motivo solo cambia el texto.
- `LLAMADOR_CARRIL` (`xtask/src/workflows.rs:481`) sin cambios; `llamador_de_carril_de_la_guia` (`:3563`) sigue extrayendo el bloque, pero leido como YAML para N2-N5.
- `run_del_paso` (`:1108`) y `bash` (`:1166`), con el patron de `el_check_carril_falla_cerrado` (`:3716`): base de N1 y de la prueba del rojo con motivo. Nada nuevo de infraestructura de tests.
- `el_workflow_del_carril_pasa_el_lint` (`:3643`) se amplia, no se duplica.
- La adenda de F1-8 (`:1199`) se edita; no se crea una segunda adenda.

## Desacuerdos entre roles, y como se resuelven

- **D1. Que es «falla cerrado» para forks y varias bases.** Arquitectura (ronda 1) y riesgos (ronda 1) aceptan «no publicar» (forks sin carril, `base-unica` falla), y asi quedo en bfadc918. Dominio (ronda 2) lo rechaza: F1-5:450-452 dice que `carril` siempre informa, y un check que no corre deja el PR pendiente para siempre. Ademas, en varias bases puede **fallar abierto**: si el SHA ya tenia un `carril` verde calculado contra la otra base, `filter=latest` lo toma para el PR nuevo. **Gana dominio**, porque el fallo abierto es concreto y contradice un ADR vigente. Para el *como*, dominio deja dos opciones: (a) `checks: write` en `base-unica`, que publica el rojo el mismo; (b) una entrada en el reutilizable. **Gana (b)**, con los argumentos de riesgos («solo anadir entradas», compatibilidad; llamador con el minimo de escritura) y de arquitectura (contrato del reutilizable estable, una sola logica de publicacion). (a) duplicaria el publicador y daria `write` a un job con `run:` que lee datos del run. No abre A8: la via nueva solo puede dar rojo.
- **D2. Disparador.** Arquitectura propone `workflow_run` de `verificacion` y su mayor preocupacion es el acoplamiento al nombre; ofrece un disparador propio si `verificacion` pudiera faltar. Riesgos y dominio no lo discuten. Gana `workflow_run` (ya probado en el E2E); el acoplamiento queda como limite documentado y lo vigila N4.
- **D3. Relanzado por review.** La adenda de bfadc918 lo despacha en una frase («deja de existir»). Dominio pide restriccion explicita para TASK-180b mas la carrera con `revision-ia`. **Gana dominio**: paso 6.
- **D4. Sustitucion de llamadores.** Riesgos y bfadc918 dicen «se sustituye en la misma rama»; dominio dice que es imposible porque viven en ramas distintas. **Gana dominio**: paso 3.
- **D5. Varias bases en real.** Testing: opcional si se hace N1. Unificador: recomendado (E2E paso 3), porque ahora la publicacion en rojo es codigo nuevo contra la API y N1 solo prueba el calculo del motivo. Gana hacerlo, a coste de unos 10 min.
- **D6. Base en el resumen del check.** Dominio pregunta si anadir `base=<rama>` al resumen; que tc2 lo valide es mas grande. Fuera de alcance: seguimiento S1.

## Riesgos aceptados y que los contiene

- Falsificacion via `workflow_run` (A8, ALTA; riesgos 2): del run disparador solo `head_sha`, base, rama, `head_repository` y la lista de PR; `carril.yml` recalcula desde la base; la via de motivo solo da rojo.
- `base-unica` caida → `base-unica-caida` en rojo. Si el run entero de `carril` no arranca (cancelado, Actions caido), no hay check: residual aceptado (no se puede publicar desde un run que no corre).
- Publicar en rojo sobre el SHA de un fork: **supuesto** (se cree viable con `GITHUB_TOKEN` y `checks: write`, porque los commits del fork estan en `refs/pull/N/head`). Si la API lo rechaza, `publicar` cae y no hay check, que es lo mismo que en bfadc918: no empeora.
- Rojo de varias bases que bloquea tambien el PR legitimo hasta cerrar el otro: es lo buscado; el texto dice que hacer.
- Huevo y gallina en proyectos reales: contenido por el procedimiento de migracion (paso 4); requiere un admin.
- Borrar 33943 ya hecho; volver atras es recrear la politica con otro id (riesgos, vuelta atras).
- El llamador real vive fuera del repo: en el E2E se compara el desplegado con el bloque del doc (testing, envejecimiento 1).
- Evidencia E2E caduca (90 dias): ids, SHAs y salida de `init` se copian en el `## Resultado`.

## Plan de pruebas

Criterio 3 (perfil, docs y adenda; local, `cargo test -p xtask` con cerrojo o target propio):
- T1 `llamador_de_carril_de_la_guia_pasa_el_perfil` (`:3576`): se queda. Mutacion: `escritura_solo = Some("contents")` o quitar `workflow_run`.
- T2a-c, T2e (`:3593`): se quedan (secrets, `contents: write`, checkout del head, `pull_request_target`). **T2d** (`head_branch` en `run:`) se documenta como red de la regla global `DATOS_DEL_EVENTO`, no como prueba del perfil (testing, trampa 5). Se anade un caso: `HEAD_REPO` interpolado en el `run:` en vez de por `env:` → rojo.
- **N1 (obligatoria)**: ejecutar el `run:` de «Una sola base» con `run_del_paso` + `bash`, con `PRS`, `HEAD_REPO` y `REPO`, y leer `motivo=` de `$GITHUB_OUTPUT`. Casos: `[]` y fork → `fork`; `[]` y mismo repo → `sin-pr`; una base → vacio; dos PR a la misma base → vacio; bases distintas → `varias-bases`. Sin saltarse si falta jq (patron `bash()` `:1173`): falla. Mutaciones que debe detectar: quitar `| unique`, cambiar `!= "1"` por `-gt 1`, invertir la comparacion de `HEAD_REPO`.
- **N2**: estructura leida del arbol YAML (no `contains`, que pasa con un comentario; testing, trampa 6): `jobs.carril.needs == "base-unica"`; el `if` de `base-unica` es `event == 'pull_request'` y no menciona `conclusion`; el `if` de `carril` es `!cancelled()`; `with.motivo-rojo` es exactamente la expresion `result != 'success' && 'base-unica-caida' || outputs.motivo`. Mutacion: escribir la forma con el orden invertido → rojo.
- **N3**: las claves `with:` del llamador estan dentro de `on.workflow_call.inputs` de `carril.yml` y estan todas las `required`. Mutacion: renombrar `motivo-rojo` en un solo lado.
- **N4**: `workflows: [verificacion]` igual en `carril.md` y `revision-ia.md`, y el `name:` de `verificacion-reutilizable.md:100` es `verificacion`.
- **N5**: el bloque `name: carril` aparece una sola vez en `carril.md`.
- **Rojo con motivo en el reutilizable** (amplia `el_check_carril_falla_cerrado`): con `gh` de pega, `publicar` con `MOTIVO=varias-bases` y `RESULTADO=skipped` publica `conclusion=failure` con el titulo del motivo; con `MOTIVO=otro` → `failure` «motivo desconocido»; con `MOTIVO` no vacio y `RESULTADO=success`/`CONCLUSION=success` → sigue `failure` (mutacion: quitar la guarda de `MOTIVO` → rojo el test). Estructura: `calcular` lleva `if: inputs.motivo-rojo == ''`.
- `crates/tc2/tests/referencia.rs`: comprobar que `QUE_INIT`/`QUE_CARRIL` y su `.en` siguen regenerados (testing §4).

Criterio 1 (evidencia, no test): ya cumplido con bfadc918 (runs 51339117550 y 51341164719, check-run 158613302010). Con el llamador nuevo: run del PR 53 con `actions/runs/<id>` → `event == workflow_run`, `path == .github/workflows/carril.yml`; `commits/<head>/check-runs?check_name=carril&filter=all`, con un solo `carril` de `app.id` 15368. El `app.id` no distingue llamador viejo y nuevo; lo distingue `event` (testing, trampa 1). Varias bases: check-run en rojo con titulo `varias-bases` y despues verde tras el re-run (dos ids).

Criterio 2 (evidencia): salida completa de `tc2 init --simular --aplicar-puertas --json` de Carlos, `commits/<merge>` con 2 padres (el segundo = head del PR 53) y `git ls-remote` de `develop` en ese momento. Docs: N2-N5 mas lectura de `carril.md` (forks y varias bases ahora en rojo; migracion; ramas).

## Lo que necesita decision de una persona

Decisiones ya tomadas por defecto con lo recomendado (la persona pidio seguir siempre con lo recomendado):
- Forks, varias bases, run sin PR y `base-unica` caida: `carril` en rojo con motivo, por una entrada `motivo-rojo` solo anadida en el reutilizable (D1).
- Restriccion heredada por TASK-180b: relanzado por review y carrera con `revision-ia` (paso 6).
- Procedimiento de migracion y correccion de `carril.md:84-87` (pasos 3 y 4).
- Cola de merge: limite documentado (seguimiento S4).
- N1 (obligatoria) y N2-N5 dentro de la tarea.

Sigue haciendo falta la persona para:
- **Aprobar este plan con `tc2 approve`** (checkpoint obligatorio; en riesgo alto, con lo que exija la politica).
- Lanzar `tc2 init --simular --aplicar-puertas --json` en el E2E (Carlos). Si ademas lanza el `init` real, autorizar el borrado de los rulesets de prueba.
- Abrir y cerrar el PR de prueba a `main` (E2E paso 3) y empujar a `main` del E2E: se pueden deshacer y lo cubre la autorizacion de la tarea. Si la persona prefiere no tocar `main` de nuevo, el paso 3 se salta y queda solo N1 (lo que proponia testing).

## Seguimientos (fuera de alcance, tareas nuevas)

- S1: `base=<rama>` en el resumen del check y que tc2 lo valide al leer `carril` (dominio 2, pregunta 2).
- S2: refresco de `carril` sin push para las puertas de TASK-180b (lo recoge la propia 180b por la restriccion del paso 6).
- S3: que `doctor` o `init` detecten un llamador de `carril` viejo (`pull_request_target`) en el proyecto (dominio 5).
- S4: soporte de `merge_group` en `carril` (dominio 6).

## Troceo

Duran 75 min, por encima de 60. Se podria trocear en: (a) TASK-255 tal cual esta en bfadc918 mas la correccion de docs, la restriccion de 180b y N1-N5; y (b) una tarea aparte para el rojo con motivo (`motivo-rojo` y su E2E). **Se recomienda no trocear**: la mayor parte ya esta hecha (perfil, docs, adenda, criterio 1 en real), y sacar (b) dejaria cerrada una tarea cuyo «falla cerrado» puede fallar abierto en varias bases (D1). Ese es justo el defecto IMPORTANTE que motiva la ronda 2.
