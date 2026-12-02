---
id: TASK-056b
titulo: "orden tc2 release (parte b de TASK-056)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-056-f7-3-release-y-hotfix-con-tag-y-notas-de
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 4351322
tokens_implementacion: null
tokens_revision: null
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

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T11:02:08Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T11:11:50Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T11:11:51Z | start | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T11:11:48Z | diseno | agente:a9bb48e9ef4d34c90 | 90 | 133834 | 4187277 | 30121 | 61 | 4351322 | - | - |
