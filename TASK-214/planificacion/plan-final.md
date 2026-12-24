# Plan — TASK-214: GitLab: finish lee el status revision-ia tras un merge a mano

(Lo consolida el unificador a partir de 2 roles: arquitectura y riesgos. Ronda 1. Los desacuerdos se señalan, no se promedian. Las salidas de los roles se escribieron el 2026-12-22 sobre un `develop` anterior; el unificador ha comprobado cada referencia contra `develop` 27e146ee y corrige abajo las que se han movido. No faltó ninguna salida; el `tarea.md` avisa de `no-instalado:taskcode-plugin:brainstorm-*`, pero las dos salidas están rellenas.)

### Hechos que condicionan todo (comprobados por el unificador)

- **Con solo `pr_mergeado` no basta** (arquitectura y riesgos, coinciden). `revisado_en_ci` (`crates/tc2/src/terminar/mod.rs:509-568`) llama a `pr_mergeado` (`:523`) y después a `leer_revision` (`:536-547`); en GitLab las dos caen en el defecto del trait (`crates/tc2/src/plataforma/mod.rs:468` y `:486`): `gitlab.rs` no implementa ninguna (`impl Plataforma for GitLab`, `crates/tc2/src/plataforma/gitlab.rs:742`).
- **Hoy, en GitLab con `ci`, `finish` no cierra nunca, ni siquiera con su propio merge** (riesgos, modo 2; el unificador lo confirma leyendo, sin ejecutar): la puerta de la Regla 4D de `Terminar` exige en `ci` un informe `Origen::Ci` (`crates/tc2/src/ciclo/operacion.rs:397-416`, `crates/tc2/src/revision/guardar.rs:117-122`), y `review` solo lo guarda leyendo el check con `leer_revision` (`guardar_informe`, `crates/tc2/src/revision/mod.rs:703-718`, llamado en `:544` y `:585`). Implementar `leer_revision` en GitLab arregla también eso, sin tocar `review`.
- **Nada de tc2 publica `revision-ia` en GitLab**: `plantillas/gitlab/verificacion.gitlab-ci.yml:16` lo deja fuera y `docs/ci/revision-ia.md` no nombra GitLab (arquitectura). Lo que se implementa es la **lectura**; quien publique el status (con el título de `tc2 hallazgos veredicto` en `description`) es un seguimiento.
- **Un status de GitLab no trae anotaciones**: solo `id`, `name`, `status`, `description`, `author` (riesgos, modo 1). Comprobado por GET en el proyecto E2E (`taskcodetwo-e2e/taskcodetwo-e2e-gitlab`, id 88976934): los estados del head del MR 19 (`1af584ec…`) traen `description` (vacía) y `author.id` (33021007).
- **La lista `state=merged` trae lo que hace falta**: GET de `merge_requests?state=merged` en el E2E devuelve `merge_commit_sha` (40 hex), `source_project_id` y `target_project_id` en cada MR (iid 19, 18 y 9). El proyecto E2E tiene `merge_method=merge`; el merge commit del MR 19 (`7b67c39c…`) tiene como segundo padre el `sha` del MR (`1af584ec…`), que es lo que exige `merge_de_la_rama` (`terminar/mod.rs:413-440`) y `leida.sha != head` (`:548`).
- **Cómo valida tc2 un título** (decide el alcance de lo legible): `aceptados_de_check` (`crates/tc2/src/hallazgos/mod.rs:1623-1639`) exige que el título sea exactamente `titulo_de(d, ronda, recuento(aceptados))` y que la conclusión sea la del dictamen (`dictamen_publicado`, `:1653`; `Dictamen::conclusion`, `:1419-1424`). Con los aceptados vacíos, **solo casa un `verde` con `criticos=0 importantes=0 menores=0` o un `incompleta`**; un `verde` con MENORES aceptados o un `rojo` no casan y fallan cerrado.
- **El informe que se guarda pasa la Regla 4D**: `InformeTarea::markdown` (`hallazgos/mod.rs:2075-2138`) escribe siempre `## Regla 4D` con `cumple` por cada D sin abiertos, que es justo lo que `regla_4d_completa` (`:2146`) exige. Con aceptados vacíos solo es verdad si no había hallazgos: por eso solo se admite el `verde` sin hallazgos (desacuerdo 2).

### Referencias de los roles que han cambiado en `develop` 27e146ee

| Rol | Decía | Está en |
|---|---|---|
| arquitectura, riesgos | `plataforma/mod.rs:460` (defecto `leer_revision`) | `:468`; doc `:463-467`; defecto `pr_mergeado` `:486`, doc `:477-485` |
| riesgos | `plataforma/mod.rs:457-459` y `:476-477` | `:463-467` y `:477-485` |
| arquitectura, riesgos | `gitlab.rs:867-876` (último estado por id en `estado_puertas`) | `:881-892` |
| riesgos | `gitlab.rs:755` (filtro de fork) | `:771` (dentro de `prs_abiertos`, `:759-783`) |
| arquitectura | `github.rs:1087-1105` (uno/ninguno/varios) | `:1119-1137` (dentro de `pr_mergeado`, `:1102-1138`) |
| arquitectura | `github.rs:1015` (`aceptados_de_check`) | `:1047` (dentro de `leer_revision`, `:1002-1056`) |
| arquitectura, riesgos | `revision/mod.rs:700` (`guardar_informe`) y `:712` (`informe_de`) | `:703` y `:723` |
| riesgos | `ciclo/operacion.rs:403-413` | `:397-416` |
| riesgos | `tests/comun/plataforma.rs:34/84/174` y `plataforma/prueba.rs:33` «dependen del `no-soportada` por defecto» | **No dependen**: `Parcial` hace `panic!` (`tests/comun/plataforma.rs:35-40`), `Doble` delega (`:88-93`) y `prueba.rs:33` prueba ese `panic!`. Ningún doble cambia. |

Siguen valiendo: `terminar/mod.rs:508`, `:517-520`, `:523-547`; `gitlab.rs:113` (`MrsAbiertos`), `:318` (`EstadoApi`), `:742`; `hallazgos/mod.rs:1623`; `revision/guardar.rs:117`; `plataforma_gitlab_e2e.rs:168-175`, `:507`, `:540`; ADR F1-13 `:585` y `:698-703`.

## Enfoque propuesto

Duracion estimada: 180 min (de la rama abierta al cierre. Señales: dos operaciones nuevas en un adaptador con su helper extraído (≈ 50 min), tests de adaptador y de `finish` con el adaptador real sobre el doble HTTP, con un envoltorio nuevo (≈ 60 min), E2E reescrito y ejecutado contra gitlab.com (≈ 25 min), ADR, guía y comentarios (≈ 15 min), revisión por pares (≈ 30 min). La declarada es `media` y la heurística `simple`: el coste real lo pone la prueba, no el código.)

Pasa de 60 min y no se trocea (ver «Decisiones del orquestador»): se hace en **cinco fases internas ordenadas**, cada una con sus tests antes de pasar a la siguiente. `finish` (`terminar/mod.rs`) **no cambia de lógica**: solo el comentario de `:508` (arquitectura).

### Fase 1 — extraer el reparto «uno / ninguno / varios» (`plataforma/operaciones.rs`)

1. `operaciones::unico_mergeado(op, candidatos: Vec<u64>, (rama, base, merge)) -> Paso<u64>`, con el `match` de `github.rs:1119-1137` tal cual (`sin-pr-mergeado` y `pr-mergeado-ambiguo prs=` con sus diagnósticos `SIN_PR_MERGEADO` y `PR_MERGEADO_AMBIGUO`, `i18n/catalogo/plataforma.rs:373-380`). `GitHub::pr_mergeado` pasa a llamarlo (arquitectura; RR-15: la misma línea en las dos plataformas). Precedente: `operaciones::prs_abiertos` (`:360`).
2. Los tests de GitHub (`tests/plataforma.rs:1485`) siguen verdes sin cambiar expectativas.

### Fase 2 — GitLab (`plataforma/gitlab.rs`)

1. **Endpoint**: `Endpoint::MrsAbiertos { rama, base }` (`:113`, URL en `:155-162`, único uso `AbrePr::abierto`, `:504`) gana el estado: `MrsDeRama { rama, base, estado: &'static str }` con `"opened"` en `abierto` y `"merged"` en `pr_mergeado`. Una sola URL, sin construirla en otro sitio (arquitectura).
2. **`MrListaApi`** (`:266-278`, ya lleva `iid`, ramas e ids de proyecto) gana `#[serde(default)] merge_commit_sha: Option<String>` y `#[serde(default)] state: String`. No se crea `MrMergeadoApi` (desacuerdo 4).
3. **`EstadoApi`** (`:318-323`) gana `#[serde(default)] description: Option<String>` (arquitectura).
4. **Helper** `fn ultimo_estado<'a>(estados: &'a [EstadoApi], nombre: &str, origen: u64) -> Option<&'a EstadoApi>`: el de mayor `id` con ese `name` y `author.id == origen`. Sustituye al `sort_by_key` + `rev().find` de `estado_puertas` (`:883-892`) y lo usa `leer_revision` (arquitectura; riesgos, modo 5).
5. **`pr_mergeado(rol, rama, base, merge)`**: `sin_revisor` (como GitHub, `github.rs:1104`); `rama_valida` de las dos ramas; `leer_paginas` de `MrsDeRama { estado: "merged" }`; candidatos con `source_project_id == target_project_id`, `state == "merged"`, `source_branch == rama`, `target_branch == base` y `merge_commit_sha == Some(merge)`; devuelve el `iid` (riesgos, modo 4); reparto con `operaciones::unico_mergeado`. Coste: una llamada paginada.
6. **`leer_revision(rol, pr, origen)`**: `sin_revisor`; `GET Mr(pr)` (`MrApi`, `:254`) y `es_sha(sha)` (si no, `invalida_por`); `leer_paginas` de `Estados(sha)` (`:182-185`, ya con `all=true`); `ultimo_estado(…, "revision-ia", origen)`:
   - ninguno, o su `status` es pendiente según `estado_check` (`:591-597`: todo lo que no es `success`, `failed` ni `canceled`): `esperando motivo=sin-check` con `REVISION_SIN_CHECK`, igual que GitHub (`github.rs:1021-1031`);
   - `success` → conclusión `success`; `failed` → `failure`; `canceled` → `cancelled` (el vocabulario de GitHub, para que falle igual: ningún dictamen tiene esa conclusión);
   - título = `description` (vacío si no hay); `aceptados_de_check(&titulo, &conclusion, &[])` (`hallazgos/mod.rs:1623`) y, si no casa, `invalida_por` con un diagnóstico nuevo `REVISION_GITLAB_SIN_TITULO` («la description del status revision-ia no es un título de `tc2 hallazgos veredicto` que case con su estado; en GitLab solo se lee un verde sin hallazgos») (riesgos, modo 1: nunca un verde fabricado desde `status=success`);
   - `RevisionPublicada { sha, conclusion, titulo, resumen: "", aceptados: [] }`. Coste: dos llamadas (la segunda paginada).
7. Texto nuevo en `crates/tc2/src/i18n/catalogo/plataforma.rs` (es y en). `LEER_REVISION_NO_SOPORTADA` y `PR_MERGEADO_NO_SOPORTADA` (`:353`, `:369`) se quedan para el defecto del trait, con «solo existe en GitHub» cambiado a «esta plataforma no la implementa».

### Fase 3 — tests de adaptador y de `finish` (ver Plan de pruebas)

Adaptador en `tests/plataforma_gitlab.rs`; `finish` con el adaptador GitLab real sobre `Mock` en `tests/terminar.rs`, con un envoltorio de test `EnGitLab(Rc<GitLab>)` que implementa `Parcial` delegando `pr_mergeado` y `leer_revision` (y nada más: lo demás sigue en `panic!`). Se quitan los dos asertos de GitLab `no-soportada` de los tests de GitHub (`tests/plataforma.rs:1262-1265` y `:1530-1536`) y se sustituye `finish_en_ci_tras_merge_a_mano_en_gitlab_no_soportada` (`tests/terminar.rs:1579-1608`), que hoy afirma lo contrario del objetivo (riesgos, compatibilidad).

### Fase 4 — E2E `#[ignore]` (`tests/plataforma_gitlab_e2e.rs`)

`pr_mergeado_no_soportado_con_un_mr_mergeado` (`:495-549`) se reescribe como `pr_mergeado_y_leer_revision_con_un_mr_mergeado` (arquitectura; riesgos, modo 6). Ver Plan de pruebas, C3. El arnés `estado` (`:168-175`) gana la `description` opcional (`estado_con(sha, nombre, estado, descripcion)`; `estado` la llama con `None`; sus cuatro usos no cambian).

### Fase 5 — documentación y revisión

1. **Adenda «TASK-214» en `docs/adr/F1-13-adaptador-de-plataforma.md`** tras la de TASK-209d (`:671-709`), que revisa de forma explícita su viñeta de GitLab (`:698-703`) y la frase de la adenda F6-5 (`:585`, «GitLab no tiene revisión en CI»): qué endpoints, el filtro (propio, `merged`, ramas, `merge_commit_sha`), `author.id` como origen (decisión 6), el título en `description`, qué es legible (solo `verde` sin hallazgos e `incompleta`), qué no cierra (merge por `git push`, `ff`, `rebase_merge`, squash) y que la decisión de Carlos del 2026-12-17 queda sustituida por la de esta tarea (arquitectura, «límites que cruza»).
2. **Guía** `docs/guia.md:85` y `docs/guia.en.md:85`: quitar «en GitLab con `modo_revision: ci` se rechaza con `no-soportada`» y decir qué exige en GitLab (status `revision-ia` del revisor con el título de tc2, verde sin hallazgos).
3. **Comentarios** que pasan a ser falsos (riesgos): `plataforma/mod.rs:463-467` y `:477-485`, `terminar/mod.rs:508`, cabecera de `tests/terminar.rs:33-36`, doc del E2E.
4. Revisión por pares independiente que reproduce (modo `local`).

## Reutilizacion (Regla 4D)

- `operaciones::prs_abiertos` y `PrLeido` — `crates/tc2/src/plataforma/operaciones.rs:360` y `:340` — usados por `GitHub::prs_abiertos` y `GitLab::prs_abiertos` (`gitlab.rs:780`). Es el precedente de la extracción: la lógica común del puerto vive en `operaciones` y cada adaptador solo lee.
- Reparto uno/ninguno/varios de `GitHub::pr_mergeado` — `crates/tc2/src/plataforma/github.rs:1119-1137` — hoy solo ahí; se **extrae** a `operaciones::unico_mergeado` y lo usan los dos adaptadores. No se copia en `gitlab.rs` (arquitectura).
- `sin_revisor` — `operaciones.rs:289` — usado por `leer_revision` y `pr_mergeado` de GitHub (`github.rs:1004`, `:1104`) y por `prs_abiertos`; las dos operaciones nuevas de GitLab lo llaman igual.
- Regla «último estado por `id` de ese nombre y ese origen» — `gitlab.rs:883-892`, inline en `estado_puertas` — se **extrae** a `ultimo_estado` y la usan `estado_puertas` y `leer_revision` (arquitectura; riesgos, modo 5).
- `estado_check` — `gitlab.rs:591-597` — usado por `estado_puertas` (`:892`); `leer_revision` lo reutiliza para separar terminado de pendiente, sin otra tabla de estados.
- `Endpoint::MrsAbiertos` — `gitlab.rs:113`, URL en `:155-162`, uso único en `:504` — se generaliza con el estado; no hay una segunda URL de MR por rama.
- `MrListaApi` — `gitlab.rs:266-278`, usado por `prs_abiertos` (`:762`) — gana dos campos opcionales en vez de un `struct` nuevo.
- `EstadoApi` — `gitlab.rs:318`, usado en `:492`, `:873`, `:1232` — gana `description` con `serde(default)`; los tres usos no cambian.
- `MrApi` y `Endpoint::Mr` — `gitlab.rs:254`, `:150`, usados por `merge_con` (`:612-618`) — `leer_revision` lee el `sha` del MR con ellos.
- `aceptados_de_check` — `crates/tc2/src/hallazgos/mod.rs:1623`, usado por `GitHub::leer_revision` (`github.rs:1047`), `hallazgos/orden.rs:474` y `review --informe` — es la única validación de un título de `revision-ia`; GitLab la llama con los aceptados vacíos, sin escribir otra regla de título (riesgos, modo 1).
- `revision::informe_de`, `revision::guardar` y el atajo de `revisado_en_ci` — `revision/mod.rs:723`, `:738`, `terminar/mod.rs:517-520` — sin cambios; los usa `finish` en GitLab igual que en GitHub.
- `guardar_informe` de `review` — `revision/mod.rs:703`, llamado en `:544` y `:585` — sin cambios: con `leer_revision` en GitLab, `review` guarda el informe `Ci` (lo que pide riesgos, modo 2) sin código nuevo.
- Diagnósticos `SIN_PR_MERGEADO`, `PR_MERGEADO_AMBIGUO`, `REVISION_SIN_CHECK` — `i18n/catalogo/plataforma.rs:373`, `:377`, `:381` — se reutilizan.
- Tests: `Mock`/`Simulada` (`tests/comun/http_mock.rs:100`, `:136`), `adaptadores::gitlab` (`tests/comun/adaptadores.rs:34`), `gitlab(mock, roles)` de `tests/plataforma_gitlab.rs:30`; en `tests/terminar.rs`, `en_revision`, `en_revision_sin_informe` (`:109`), `mergear_a_mano` (`:639`), `rev`, `estado_en`, `rama_estado`, `finish` (`:166`) y `lanzar_como` (`tests/comun/terminar.rs:96`). En el E2E, `Arnes`, `Limpieza`, `esperar` y `adaptador` (`plataforma_gitlab_e2e.rs:320`).
- **Nuevo, y por qué no sirve lo que hay**:
  - `GitLab::pr_mergeado` y `GitLab::leer_revision`: el defecto del trait es justo lo que el objetivo pide sustituir; las de GitHub leen check-runs y anotaciones, que GitLab no tiene.
  - `REVISION_GITLAB_SIN_TITULO`: `RAW_DETAILS_REVISION` (`:385`) habla de anotaciones, que en GitLab no existen; el diagnóstico tiene que decir qué falta (el título en `description`).
  - `EnGitLab` (envoltorio de test): ningún doble de `Parcial` delega en un adaptador real (los once `impl Parcial` del repo son dobles con respuestas fijas); sin él, `finish` no se puede probar contra el doble HTTP de GitLab, que es lo que pide el criterio 1.

## Desacuerdos entre roles, y como se resuelven

1. **Alcance.** Arquitectura: `pr_mergeado` + `leer_revision` en GitLab, `finish` sin cambios; que `review` empiece a guardar informes es un «efecto lateral». Riesgos: el alcance real es además «que `review` en GitLab guarde el informe», porque sin él `finish` nunca llega a su propio merge y el criterio 2 no se puede dar con el código real. **Gana riesgos en el qué y arquitectura en el cómo**: `review` guarda el informe en GitLab y eso entra en el alcance y en el `## Resultado`, pero no hace falta código en `review`: `guardar_informe` (`revision/mod.rs:703`) ya llama a `leer_revision`. El criterio 2 se prueba con el informe `Ci` en la rama de estado tal como lo deja `review`.
2. **De dónde sale el veredicto y qué se acepta.** Arquitectura: título desde `description`, aceptados vacíos, sin `description` legible falla cerrado, nunca un verde desde `status=success`; deja sin verificar si `aceptados_de_check` admite el verde con aceptados vacíos. Riesgos: no fabricar título, ronda ni aceptados. **Gana riesgos, con la validación de arquitectura**: se pasa por `aceptados_de_check` con `&[]`, que el unificador ha leído: solo casa el `verde` con `0/0/0` y el `incompleta`. Un `verde` con MENORES aceptados **no se lee** en GitLab (falla cerrado: `respuesta-invalida` → `finish` da `revision-ia-no-verde`; `review` da `hallazgos=sin-leer`). Relajar la cuenta de MENORES dejaría un informe con «cumple» en las cuatro D sin haber leído los hallazgos: un Disfraz. Límite escrito y seguimiento (publicar los aceptados en GitLab).
3. **Merge hecho con `git push`, `ff`, `rebase_merge` o squash.** Riesgos (modo 3): con `merge_commit_sha` nulo (sin comprobar) el filtro deja la lista vacía y la tarea queda en `sin-pr-mergeado`; documentarlo y no relajar el filtro sin decisión de dominio. Arquitectura filtra por `merge_commit_sha == merge` sin tratarlo. **Gana riesgos**: el filtro no se relaja; la adenda y la guía lo dicen. `ff` y `rebase_merge` ni siquiera llegan a `pr_mergeado`: `merge_de_la_rama` ya da `sin-merge-de-la-rama` (`terminar/mod.rs:431-439`). Comprobar qué da GitLab con un merge por `git push` exige escribir y no aporta al criterio: no se hace.
4. **Struct nuevo para la lista de mergeados.** Arquitectura propone `MrMergeadoApi`. **Decide el unificador (Regla 4D)**: `MrListaApi` ya tiene `iid`, ramas e ids de proyecto; gana `merge_commit_sha` y `state` opcionales. Un `struct` casi idéntico sería Duplicación.
5. **Fixtures en `tests/fixtures/plataforma/gitlab/`.** Arquitectura los propone. **Decide el unificador: JSON en línea con `mock.responder`**, como el test de `pr_mergeado` de GitHub (`tests/plataforma.rs:1485`). Esa carpeta es de casos de `estado-puertas` que se comparan byte a byte con GitHub, y `los_fixtures_de_plataforma_son_casos_y_su_origen_existe` (`tests/plataforma_gitlab.rs:1112`) exige que cada fichero sea un caso con origen.
6. **Filtro de estado del MR.** Ninguno de los dos lo pide (la consulta ya va con `state=merged`). **Lo añade el unificador** (`state == "merged"` en el filtro): es el `merged_at.is_some()` de GitHub (`github.rs:1112`), cuesta una comparación y hace que un MR abierto que se cuele en la respuesta no case.
7. **Preguntas de dominio** (no hubo rol de dominio): «¿un `success` sin título cierra?» (arquitectura) y «¿un status sin anotaciones basta para la Regla 4D en `ci`? ¿cierran los merges por `git push`?» (riesgos). **Se resuelven con lo recomendado** (ver «Decisiones del orquestador»): no, solo el verde sin hallazgos, y no.

**Alarma**: con dos roles discrepan en el alcance (1) y en lo que se acepta del status (2, 3), con argumentos propios; coinciden en los hechos (los dos vieron por separado que hace falta `leer_revision`), lo esperable. Falta el punto de vista de testing y de dominio: el plan de pruebas y las respuestas de dominio son del unificador.

## Riesgos aceptados y que los contiene

- **Sin revisor en GitLab que publique el status**: la lectura no sirve hasta que alguien publique `revision-ia` con el título de tc2 en `description`. Lo contiene: sin status, `finish` rechaza (`revision-ia-sin-terminar`), nunca cierra. Seguimiento: el publicador de GitLab (plantilla de CI).
- **Verde con MENORES aceptados y rojo no se leen** (desacuerdo 2): falla cerrado (`revision-ia-no-verde`, `hallazgos=sin-leer`). Seguimiento: publicar los aceptados en GitLab.
- **Merge por `git push`, `ff`, `rebase_merge` o squash**: `sin-merge-de-la-rama`, `sin-pr` o `sin-pr-mergeado`, todo rechazo sin escritura. Documentado en la adenda y en la guía.
- **Origen por `author.id`** (decisión 6 de F1-13): un status lo puede publicar cualquier cuenta con acceso; solo cuenta el del `revisor_id` de la base de antes del merge (`terminar/mod.rs:487-491`). En el E2E el status lo publica el token de la persona (una sola cuenta): se dice en el `## Resultado`.
- **Tareas atascadas que se desatascan**: un repo GitLab con `ci` y tareas en `no-soportada` las cerrará al actualizar, si el status cumple. Es el objetivo; queda escrito en la adenda.
- **Corte entre `guardar` y `Terminar`**: lo cubre el atajo de `revisado_en_ci` (`:517-520`), que el test de C2 ejercita en GitLab (mata el M8 de TASK-209d, MEN-1).
- **Informe verde guardado cuyo `.md` no pasa `regla_4d_completa`** (riesgos, «estados intermedios»): no puede salir de GitLab, porque `markdown` siempre escribe la sección; sigue el comportamiento de GitHub.
- **Paginación**: `leer_paginas` con su tope (`conexion::MAX_PAGINAS`); con más, falla cerrado.
- **E2E con un token caducado**: si `glab` no tiene token válido al ejecutarlo, parada mínima de Carlos (`glab auth login`). Hoy vale (GET del unificador al proyecto 88976934, 2026-12-24).
- **Vuelta atrás** (riesgos): el código se revierte limpio; las tareas cerradas y los informes `Ci` escritos en `taskcodetwo/tareas` se quedan.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; dentro del presupuesto). Las mutaciones se aplican a mano en la implementación y en la revisión; cada una tiene que poner algún test en rojo.

### C1 — En GitLab con ci, finish cierra tras un merge a mano con merge commit y status revision-ia verde del commit, contra el doble de GitLab

1. **Adaptador** (`tests/plataforma_gitlab.rs`, `pr_mergeado_y_leer_revision_de_gitlab`, JSON en línea):
   | Caso | Esperado | Mutación que lo pone rojo |
   |---|---|---|
   | lista `state=merged` con el bueno (iid 5) y cuatro malos: abierto con el mismo `merge_commit_sha`, base `main`, de fork (`source_project_id` distinto), otro `merge_commit_sha` | `Ok(5)` | quitar cualquiera de los filtros (sale `pr-mergeado-ambiguo`) |
   | solo los malos / dos buenos | `sin-pr-mergeado` / `pr-mergeado-ambiguo prs=5,6`, la misma línea que GitHub | devolver el primero |
   | `Rol::Revisor` en las dos operaciones | `rechazada motivo=identidad rol=revisor`, sin peticiones | quitar `sin_revisor` |
   | estados: `revision-ia` `success` de otro autor con título verde (id mayor) y `success` del origen con título verde v3 `0/0/0` | `RevisionPublicada` del origen, `sha` del MR | quitar el filtro de `author.id` |
   | del origen: `failed` id 20 y `success` id 10, en los dos órdenes del array | `conclusion=failure` (gana el id 20) | «primero del array» |
   | `success` sin `description`; `success` con `verde (… menores=1)`; `failed` con `rojo (… importantes=1)` | `leer-revision error motivo=respuesta-invalida` | tomar el verde de `status`; relajar el recuento |
   | `running` del origen, o ninguno | `leer-revision esperando pr=5 motivo=sin-check` | tratar `running` como terminado |
   Más: `registro()` da una llamada en `pr_mergeado` y dos en `leer_revision`.
2. **`finish`** (`tests/terminar.rs`, `finish_en_ci_tras_merge_a_mano_en_gitlab_lee_el_status_del_mr_mergeado`, sustituye a `:1579`): `en_revision_sin_informe`, `mergear_a_mano`, y `EnGitLab` sobre un `Mock` que da el MR 12 mergeado con ese `merge`, `GET merge_requests/12` con `sha` = head y el status `revision-ia` `success` de 99001 con el título verde. Esperado: `ok`, tarea `terminada`, informe `revision-ia-<head12>.json` con `origen: ci`, `veredicto: verde`, `pr: 12`; peticiones exactamente las tres de lectura (ningún `PUT`/`POST`). Repetir con `Nada`: `sin-cambios`. Mutaciones: `leida.sha != head` quitado (con el MR en otro `sha`, cierra); `informe_de` sin filtro `Verde`.
3. **`finish` rechaza sin escribir** (mismo fichero, tabla): status rojo del origen → `revision-ia-no-verde`; `success` sin título → `revision-ia-no-verde`; solo de otro autor → `revision-ia-sin-terminar`; lista sin el MR → `sin-pr-mergeado`. En todos, `en-revision` y la rama de estado intacta. Mutación: mapear `success` a verde sin título (cierra).

### C2 — Un finish cortado tras su propio merge se reanuda y cierra en GitLab

1. **`tests/terminar.rs`, `finish_en_gitlab_cortado_tras_su_merge_se_reanuda_y_cierra`**: `en_revision` (con el informe `Ci` verde del head en la rama de estado, como lo deja `review`), y el merge como lo deja `merge-pr` de GitLab (`--no-ff`, segundo padre = head) sin escribir el estado: es el estado del remoto tras un corte entre el merge y la escritura (el doc del test lo dice: no se corta un proceso). Reintento con `EnGitLab` sobre un `Mock` **sin rutas**: `ok`, `terminada`, `mock.recibidas()` vacío; segundo reintento, `sin-cambios`. Mutación: anular el atajo de `revisado_en_ci` (`:517-520`; el M8 vivo de TASK-209d): pide la lista de MR al mock, que no responde, y el test cae.
2. **Mismo test, segunda fase**: con el informe guardado de otro commit (una ronda anterior) y el mismo corte, el reintento lee el MR mergeado y el status en el `Mock` y cierra. Mutación: aceptar en el atajo un informe de otro `sha` (cierra sin leer, y la aserción de las tres peticiones cae).

### C3 — E2E #[ignore] en GitLab que mergea un MR y lo encuentra con pr_mergeado

1. **`pr_mergeado_y_leer_revision_con_un_mr_mergeado`** (sustituye a `pr_mergeado_no_soportado_con_un_mr_mergeado`): base temporal desde `develop`, rama con un commit, MR con `abrir_pr`, status `revision-ia` `success` en el head con el título `revision-ia: verde (ronda=1 criticos=0 importantes=0 menores=0)` publicado con el token de la persona (`estado_con`), `merge_pr` y `GET` del MR: `state == "merged"` y **aserción dura** de que `merge_commit_sha` existe y es de 40 hex (sin el `unwrap_or(&sha)` de `:540`; riesgos, modo 6). Después: `pr_mergeado(Persona, rama, base, merge) == iid`; con `"0".repeat(40)`, `sin-pr-mergeado`; `leer_revision(Persona, iid, yo)` da `sha` = head, `success` y el título; con otro origen, `esperando motivo=sin-check`. Limpieza con `Limpieza` (ramas y MR).
2. **Ejecución real** (la hace el agente, sin parada): `TC2_E2E_GITLAB_PROYECTO=taskcodetwo-e2e/taskcodetwo-e2e-gitlab`, `TC2_E2E_GITLAB_TOKEN` de `glab config get token --host gitlab.com` (nunca se muestra), `--ignored --test-threads=1`, solo ese test. Evidencia en `## Resultado`: iid, `merge_commit_sha`, el `registro()` de llamadas. Sin coste (gitlab.com Free).

Verificación local: `cargo fmt`, `clippy -D warnings` y los tests de `plataforma`, `plataforma_gitlab`, `terminar` y los unitarios de `gitlab.rs` y `operaciones.rs`, con target propio y sin solapar con otra verificación en marcha.

## Lo que necesita decision de una persona

- Aprobar este plan con `tc2 approve TASK-214` (RR-04). Este plan no vale hasta entonces.
- `tc2 finish TASK-214`, como siempre.
- **No hay más paradas previstas**: no toca `.github/workflows` y el E2E usa el token de `glab` que ya está en la máquina. Solo si ese token ha caducado al ejecutarlo: Carlos lanza `glab auth login` (parada mínima, sin tokens nuevos).
- La adenda de F1-13 sustituye la decisión de Carlos del 2026-12-17 («GitLab: el defecto del trait»): esa decisión ya contemplaba «leer el status `revision-ia` de GitLab queda para una tarea nueva», que es esta. El `approve` del plan la da por revisada.

## Decisiones del orquestador

Carlos pidió seguir en automático con lo recomendado; se aplican así:

- **Alcance mínimo: los tres criterios**, más lo que hace falta para que se den con el código real: `leer_revision` en GitLab (sin ella el criterio 1 cambia `no-soportada` de `pr-mergeado` por el de `leer-revision`) y, con ella, el informe `Ci` que guarda `review` (desacuerdo 1). **No entran** y pasan a seguimientos con tarea propia: el publicador de `revision-ia` para GitLab (plantilla de CI con el título en `description`); publicar los aceptados en GitLab para leer verdes con MENORES y rojos; el merge por `git push`.
- **Respuestas de dominio** (no hubo rol de dominio): un `success` sin título de tc2 **no** cierra; un status sin anotaciones **sí** basta para la Regla 4D, pero **solo** si su título dice que no hubo hallazgos (`0/0/0`), porque entonces el «cumple» de las cuatro D es verdad; los merges por `git push` **no** cierran (falla cerrado). Las tres son las opciones que fallan cerrado.
- **No se trocea**: tc2 no tiene `trocear` y los criterios no se pueden editar. Pasa de 60 min (180): cinco fases internas ordenadas, con tests en cada una; la extracción de la fase 1 va primero porque no cambia comportamiento y deja verde la base para la fase 2.
- **E2E con la identidad existente**: el test solo necesita la cuenta de la persona (`TC2_E2E_GITLAB_TOKEN`, de `glab`), como el E2E de TASK-209d que sustituye; no usa la cuenta de servicio del agente (su token caduca en días y aquí no aporta). Sin gasto extra: gitlab.com Free y ningún modelo.
- **Sin `.github/workflows`**: nada de esta tarea lo toca; el push lo hace el agente.
