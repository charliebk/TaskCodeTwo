---
id: TASK-056b
titulo: "orden tc2 release (parte b de TASK-056)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 4351322
tokens_implementacion: 19098117
tokens_revision: 2169591
creado: 2026-12-02
actualizado: 2026-12-02
dependencias: [TASK-056a]
---
## Objetivo

Parte b del troceo de TASK-056 (F7-3 release y hotfix con tag y notas desde los PR), partes TASK-056a, TASK-056b, TASK-056c en la rama feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de.

Entrega: la orden `release` registrada en `lib.rs` con textos es/en: abre el PR `develop`->`main` con las notas, mergea por la plataforma con las puertas de `main` y pone el tag anotado sobre el merge; repetirla converge.

## Criterios de aceptacion
- [ ] T6, T6b y T6c en verde en `crates/tc2/tests/release.rs`, con bare local y plataforma doble
- [ ] El camino que solo pone el tag exige `Quien::Persona`, con un test
- [ ] Sin textos que falten en el catalogo `en` (test de i18n)
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — 411012eb
- 4D — 411012eb: helper buscado (terminar::integrar extraido a integrar_pr y usado por finish y release; parser privado del log comun a notas_release y merge_con_segundo_padre; actualizar_cli::comparar movido a distribucion sin puente; git::traer, commit_de, es_ancestro, en_origin, ultimo_tag, es_tag_de_release, tag_anotado; Plataforma sin operaciones nuevas; dobles Apuntes/Nada movidos a tests/comun); usos buscados (las 3 llamadas de comparar; tests/terminar.rs sin tocar asserts); criterios citados (C1 a C7 de la parte b); 11 tests mutados, los 11 en rojo
- Divergencias: el atajo de tag ya publicado solo converge sin conectar si develop no tiene merges nuevos desde el tag; el argumento se valida antes de traer; integrar_pr anade rama= y pr= a los errores (como finish); version-no-mayor lleva ultimo=; en release la rama Ok(None) de integrar_pr es inalcanzable y devuelve error comentado.

- rust-wasm-reviewer — 86c09e3c
- 4D ronda 1 — 86c09e3c: usos buscados (el atajo de release es el unico usuario de la comprobacion; es_merge_del_primer_padre reutiliza el parser privado de notas.rs); 2 tests mutados (guardia viejo es_ancestro, develop en vez de pr.sha), los 2 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T11:02:08Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T11:11:50Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T11:11:51Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T12:09:49Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T12:27:57Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T11:11:48Z | diseno | agente:a9bb48e9ef4d34c90 | 90 | 133834 | 4187277 | 30121 | 61 | 4351322 | - | - |
| 2026-12-02T12:09:49Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 34 | 23168 | 8983486 | 6858 | 0 | 9013546 | - | - |
| 2026-12-02T12:09:49Z | implementacion | agente:aef83c271b22e2594 | 116 | 231240 | 9799108 | 54107 | 19 | 10084571 | - | - |
| 2026-12-02T12:22:54Z | revision | agente:a4f94ab7b1b904912 | 34 | 147121 | 2004770 | 17666 | 4 | 2169591 | 1 | rust-wasm-reviewer |
