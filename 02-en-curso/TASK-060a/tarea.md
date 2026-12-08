---
id: TASK-060a
titulo: "informe por versión frente a la anterior y auditorías (parte a de TASK-060)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-060-f8-3-ciclo-de-iteracion
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1449814
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-08
dependencias: [TASK-058a, TASK-058b, TASK-058c]
---
## Objetivo

Parte a del troceo de TASK-060 (F8-3 Ciclo de iteracion), partes TASK-060a, TASK-060b en la rama feature/task-060-f8-3-ciclo-de-iteracion.

`Fila::carril`, `metricas/informe.rs`, flag `--informe vX.Y.Z` (texto y JSON), catálogo i18n y los tests 1 a 3 del criterio 2. Entregable sola.

Objetivo de la tarea entera:

> Ciclo de iteración: informe por versión frente a la anterior y auditoría externa por versión mayor (RR-05)
>
> Tarea F8-3 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F8-1.

## Criterios de aceptacion

- [ ] `tc2 metricas --informe vX.Y.Z` da la línea `version=X anterior=Y|ninguna auditoria-interna=... auditoria-externa=...` y una tabla Cifra / anterior / actual / Δ con tokens por fase, mediana de tiempo total y por carril, rondas, % a la primera, hallazgos por severidad y verificaciones repetidas; con `--json`, el hermano `informe`
- [ ] Una cifra sin dato en un lado sale `—`, nunca 0; el grupo sin versión nunca es la anterior (test de `informe::frente_a_anterior`)
- [ ] La auditoría externa solo aplica si sube el primer número semver; sin fichero en `docs/auditoria/` sale `pendiente` y el exit sigue siendo 0 (test)
- [ ] Reutiliza `por_version`, `distribucion::comparar` y los formatos de `tabla_versiones`; `cargo test` y `cargo clippy -- -D warnings` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-07T23:46:37Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T00:41:46Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-08T00:41:55Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-07T23:52:27Z | diseno | agente:aa6467ce63219fc41 | 50 | 82708 | 1347484 | 19572 | 41 | 1449814 | - | - |
