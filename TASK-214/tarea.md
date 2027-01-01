---
formato: 2
id: "TASK-214"
titulo: "GitLab: finish lee el status revision-ia tras un merge a mano"
tipo: "feature"
sprint: 0
etiquetas: ["cli", "gitlab"]
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-214-gitlab-finish-lee-el-status-revision-ia"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:merge"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:merge"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:palabra:merge"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-24T19:40:42Z"
  nivel: "carril+complejidad"
  n: 10
  por_fase: {implementacion: [72, 135], rondas: [0, 0], cierre: [59, 90]}
  total: [149, 184]
  agente: null
tokens_diseno: 2264135
tokens_implementacion: 22218822
tokens_revision: 4361870
creado: "2026-12-17"
actualizado: "2026-12-24"
dependencias: ["TASK-209d"]
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Tras la TASK-209d, en GitLab con modo_revision ci, finish rechaza siempre con no-soportada el cierre tras un merge a mano, y una tarea se queda atascada si finish se corta justo despues de su propio merge (MEN-1 de la revision de calidad de la TASK-209d). Implementar pr_mergeado en el adaptador de GitLab leyendo el status revision-ia del MR mergeado, como en GitHub.

## Criterios de aceptacion
- [ ] En GitLab con ci, finish cierra tras un merge a mano con merge commit y status revision-ia verde del commit, con test contra el doble de GitLab
- [ ] Un finish cortado tras su propio merge se reanuda y cierra en GitLab (test)
- [ ] E2E #[ignore] en GitLab que mergea un MR y lo encuentra con pr_mergeado

## Autorrevision

- 4D — 773a6c33: helper buscado (reparto uno/ninguno/varios de github.rs extraido a operaciones::unico_mergeado, regla de estado_puertas extraida a ultimo_estado, aceptados_de_check, MrListaApi y EstadoApi ampliados), usos buscados (pr_mergeado de GitHub, estado_puertas, revisado_en_ci de finish, textos NO_SOPORTADA), criterios citados (criterios 1-3 y fases 1-5 del plan), 17 tests mutados

## Resultado

Implementado en 2959393c (codigo y tests), 67484496 (adenda y guias) y 773a6c33 (guias dentro del tope), PR 38.

- `plataforma/operaciones.rs`: `unico_mergeado`, el reparto uno/ninguno/varios que estaba en `github.rs`, ahora compartido por GitHub y GitLab (Regla 4D, RR-15).
- `plataforma/gitlab.rs`:
  - `pr_mergeado`: MR `state=merged` del propio proyecto (sin forks), misma rama y base, y `merge_commit_sha` igual al merge.
  - `leer_revision`: el status `revision-ia` mas nuevo por id cuyo `author.id` es el origen. El titulo se lee de `description` y se valida con `aceptados_de_check`, asi que nunca da verde por `status=success` sin titulo.
  - Helper `ultimo_estado`, que ahora usan `estado_puertas` y `leer_revision`. `MrListaApi` y `EstadoApi` se amplian; no se crean tipos nuevos.
- Efecto en `review`: en GitLab con `ci`, guarda el informe `Ci` sin cambiar su codigo, y `finish` cierra tras su propio merge.
- `finish` no cambia de logica.
- Textos y docs:
  - Texto nuevo `REVISION_GITLAB_SIN_TITULO`.
  - `*_NO_SOPORTADA` deja de decir «solo existe en GitHub».
  - Adenda TASK-214 en el ADR F1-13.
  - `guia.md` y `guia.en.md` explican lo que exige GitLab en `ci` y siguen en 100 lineas.

Tests:
- Adaptador: `pr_mergeado_y_leer_revision_de_gitlab`.
- `finish`, sobre el doble de GitLab:
  - `finish_en_ci_tras_merge_a_mano_en_gitlab_lee_el_status_del_mr_mergeado`;
  - `..._sin_status_verde_rechaza`, con 6 casos;
  - `finish_en_gitlab_cortado_tras_su_merge_se_reanuda_y_cierra`, con dos fases; mata el mutante M8 que quedo vivo en TASK-209d.
- E2E `pr_mergeado_y_leer_revision_con_un_mr_mergeado` (#[ignore]).
- `tests/referencia.rs`: la guia ya no puede decir `no-soportada` tras `finish`, porque esta tarea lo elimina. Ahora exige el titulo verde sin hallazgos y `description`. La revisora confirma que endurece la comprobacion.

Evidencia:
- Mutaciones: 17, de las que 16 matadas. M10b sigue viva en los tests de `finish` porque `revision::informe_de` ya rechaza un titulo vacio (defensa en profundidad), y la mata el test del adaptador (M10).
- `tc2 verificar --perfil rapida`:
  - primer intento en rojo: `guia.md` tenia 102 lineas y la frase `no-soportada` habia quedado vieja;
  - corregido en 773a6c33, segundo intento en verde (3083 s).
- E2E real contra gitlab.com (proyecto taskcodetwo-e2e/taskcodetwo-e2e-gitlab), `1 passed`:
  - MR 21, mergeado con merge commit: head 93b77b07, `merge_commit_sha` a6caeff4;
  - `pr-mergeado` da `pr=21`; con un merge que no existe da `sin-pr-mergeado`;
  - `leer-revision` da `success` y el titulo verde 0/0/0; con otro origen se queda en `esperando`, `sin-check`;
  - solo 6 GET y ninguna escritura del adaptador.
  - El status del E2E lo publica el mismo token de la persona (una sola cuenta) y el token no aparece en el log.

Desviaciones del plan:
- Los tests de `finish` usan una configuracion con `proveedor: gitlab`, que es mas fiel que `CONFIG_REVISOR`.
- Se anaden casos `incompleta` y «MR con otro head» para matar dos mutantes.
- Se cambia el test de guias de `referencia.rs`: la frase que exigia describia el comportamiento que esta tarea quita.

Revision independiente (opus, taskcodetwo:code-quality-reviewer), ronda 1: verde, 0 CRITICO, 0 IMPORTANTE, 1 MENOR.
- M1 (MENOR, aceptado sin corregir, ciclo corto): ningun test cubre el rechazo de un head que no es sha en `leer_revision` de GitLab (`gitlab.rs:828`); con esa comprobacion desactivada todo sigue en verde.
- Sin falsos verdes. Comprobado:
  - el status de otro autor no cuenta;
  - `success` sin titulo y `canceled` no dan verde;
  - los MR de fork, de otra rama o base, o con `merge_commit_sha` nulo o ajeno, no casan;
  - el resultado no depende del orden de los status;
  - GitHub no cambia de comportamiento con `unico_mergeado`.

Seguimientos:
- Publicador de `revision-ia` para GitLab: hoy nada lo publica, asi que la lectura no sirve hasta que lo haya.
- Publicar los aceptados, para poder leer verdes con MENORES; hoy fallan cerrado.
- Merge por `git push`, squash o rebase: no cierra.
- Test de status en la pagina 2.
- M1.
- `REVISION_SIN_CHECK` dice «App» tambien en GitLab.

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 72 | 118 | 46 | 0.39 | 0.61 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 59 | 14 | 45 | 3.36 | 4.36 |
| total | 149 | 132 | 17 | 0.13 | 1.13 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-22T13:58:46Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T19:40:30Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-24T19:40:42Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T21:45:58Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-24T21:59:29Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-24T21:59:29Z | diseno | agente:a055240ec783c2be9 | 36 | 72097 | 736306 | 12049 | - | 820488 | - | - |
| 2026-12-24T21:59:29Z | diseno | agente:ae75a72a3e4c58229 | 54 | 84254 | 1343740 | 15599 | - | 1443647 | - | - |
| 2026-12-24T21:59:29Z | implementacion | agente:a2ddc70b0080416b2 | 224 | 561701 | 21586943 | 69954 | - | 22218822 | - | - |
| 2026-12-24T21:59:29Z | revision | agente:a8d3181758727fa3d | 68 | 163659 | 4175953 | 22190 | - | 4361870 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a055240ec783c2be9 | claude-opus-5-5 |
| agente:a2ddc70b0080416b2 | claude-opus-5-5 |
| agente:a8d3181758727fa3d | claude-opus-5-5 |
| agente:ae75a72a3e4c58229 | claude-opus-5-5 |
