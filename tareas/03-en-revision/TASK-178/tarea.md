---
id: TASK-178
titulo: "candidatos 4D en el prompt del revisor IA de CI"
tipo: feature
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-178-candidatos-4d-en-el-prompt-del-revisor-i
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: 8549660
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

Apartado de TASK-170: el revisor IA en CI no recibe los candidatos de tc2 hallazgos candidatos.

## Criterios de aceptacion
- [ ] el prompt del revisor IA de CI incluye la seccion Candidatos 4D de la rama
- [ ] sin candidatos o con fallo de git el prompt se genera igual

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T03:16:05Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T03:17:18Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T03:17:20Z | start | automatico | persona | 0.22.0 |
| 2026-12-10T04:11:35Z | review | automatico | persona | 0.22.0 |

## Autorrevision

- rust-wasm-reviewer — d83b47e9
- code-quality-reviewer — d83b47e9
- 4D — d83b47e9: helper buscado (candidatos_en, texto_de_rama, renombres, dato::bloque, runs_del_job reutilizados con un parametro), usos buscados (texto_de_rama y renombres solo en leer_candidatos; Partes en orden.rs, mod.rs y prompt.rs), criterios citados (TASK-178 en cada cambio), 6 tests mutados

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-10T04:11:35Z | implementacion | sesion:942a5ce5-2815-4c33-ad99-605763613359 | 76 | 62606 | 8459205 | 27773 | 8 | 8549660 | - | - |
