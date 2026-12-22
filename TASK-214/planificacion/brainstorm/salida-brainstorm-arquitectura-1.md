## Enfoque propuesto
- Con solo `pr_mergeado` no basta: `terminar::revisado_en_ci` (crates/tc2/src/terminar/mod.rs:523-547) llama despues a `leer_revision`, y en GitLab esa funcion sigue en el defecto del trait (`no-soportada`, crates/tc2/src/plataforma/mod.rs:460). Hacen falta las dos operaciones en `impl Plataforma for GitLab` (crates/tc2/src/plataforma/gitlab.rs:742).
- `GitLab::pr_mergeado`: `GET /merge_requests?source_branch&target_branch&state=merged`, paginado. Cuentan los MR con `source_project_id == target_project_id`, `source_branch == rama`, `target_branch == base` y `merge_commit_sha == merge`. Reparto uno/ninguno/varios igual que GitHub.
- `GitLab::leer_revision(rol, pr, origen)`: `GET Mr(pr)` da el `sha` del head y `GET Estados(sha)` el ultimo estado (por `id`) llamado `revision-ia` con `author.id == origen`. `pending`/`running` → `esperando motivo=sin-check`; `success`/`failed`/`canceled` → `RevisionPublicada { sha, conclusion, titulo: description, resumen: "", aceptados: [] }`.
- `finish` (terminar/mod.rs) no cambia; solo el comentario de la linea 508.

## Que se extiende y que se crea
- Se extiende `Endpoint::MrsAbiertos { rama, base }` (gitlab.rs:113) para admitir el estado `merged` (parametro o variante hermana), sin construir la URL a mano en otro sitio.
- Se extiende `EstadoApi` (gitlab.rs:318) con `description: Option<String>` (`serde default`).
- Se extrae un helper neutral (4D) «ultimo estado con este nombre y este origen», hoy inline en `estado_puertas` (gitlab.rs:867-876), usado por `estado_puertas` y `leer_revision`.
- Se extrae a `plataforma::operaciones` (4D) el `match` uno/ninguno/varios con `SIN_PR_MERGEADO` y `PR_MERGEADO_AMBIGUO` de github.rs:1087-1105 (p. ej. `operaciones::unico_mergeado(op, candidatos, rama, base, merge) -> Paso<u64>`), usado por los dos adaptadores (precedente: `operaciones::prs_abiertos`, `operaciones::espejo`; linea identica, RR-15).
- Nuevo solo `struct MrMergeadoApi` (`iid`, `merge_commit_sha`, `source_branch`, `target_branch`, ids de proyecto) y fixtures del doble en `tests/fixtures/plataforma/gitlab/`.
- El E2E `pr_mergeado_no_soportado_con_un_mr_mergeado` (tests/plataforma_gitlab_e2e.rs:507) se reescribe: hoy afirma lo contrario de lo que pide la tarea.

## Limites que cruza
- Contrato del puerto: las adendas de la ADR F1-13 de TASK-209d (docs/adr/F1-13-adaptador-de-plataforma.md:698-703, «GitLab: el defecto del trait... decision de Carlos del 2026-12-17») y de F6-5 (linea 585, «GitLab no tiene revision en CI») dicen lo contrario: hace falta una adenda TASK-214 que las revise de forma explicita.
- Ninguna operacion nueva en el trait: solo cambia la implementacion en GitLab.
- Efecto lateral: con `leer_revision` soportada, `tc2 review` en modo `ci` en GitLab (revision/mod.rs:700, `guardar_informe`) empezara a guardar informes.
- Dependencias: `terminar` → trait `Plataforma` ← `gitlab`; reutilizar `hallazgos::aceptados_de_check` haria depender a GitLab de `hallazgos`, como ya pasa en GitHub (github.rs:1015).
- Coste: `pr_mergeado` 1 llamada paginada; `leer_revision` 2.

## La decision de diseno que mas me preocupa
- De donde sale el veredicto en GitLab. `finish` solo cierra si `revision::informe_de` (revision/mod.rs:712) encuentra un titulo tc2 (`Dictamen::de_titulo`: «revision-ia: verde (...)»). Un estado de GitLab solo trae `status` y `description`, y nada de tc2 publica hoy `revision-ia` en GitLab (`plantillas/gitlab/verificacion.gitlab-ci.yml` lo deja fuera, linea 16; `docs/ci/revision-ia.md` no menciona GitLab).
- Posicion: el titulo sale de `description` (el de `tc2 hallazgos veredicto`), aceptados vacios; sin `description` legible, falla cerrado (`revision-ia-no-verde`). Nunca se fabrica un «verde» desde `status=success`.
- Descartada: una rama propia de GitLab en `finish` que de por bueno `status=success` sin informe (rompe la reanudacion, terminar/mod.rs:517-520, y mete el proveedor en `terminar`).

## Desacuerdos previstos
- Con riesgos: `description` como canal falsificable o truncable; respuesta: origen filtrado por `author.id` y el titulo debe cuadrar con el estado (`success` exige «verde»).
- Con dominio: el enunciado dice «status verde»; aqui se exige ademas el titulo tc2 en `description`. Decidir si un `success` sin titulo cierra.

## Suposiciones no verificadas
- Que `aceptados_de_check(titulo, conclusion, &[])` admita un titulo verde con aceptados vacios (crates/tc2/src/hallazgos/mod.rs:1623, `dictamen_publicado`).
- Que la lista de MR con `state=merged` traiga `merge_commit_sha` y los ids de proyecto, y que `description` (~255 caracteres) quepa el titulo v3.
- Que exista o vaya a existir un revisor en GitLab que publique `description` con el titulo tc2.
