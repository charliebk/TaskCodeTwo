---
id: TASK-180a
titulo: "tc2 carril y workflow que publica el check carril (parte a de TASK-180)"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-180-publicar-el-check-carril-en-ci
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-02
actualizado: 2026-12-09
dependencias: []
---
## Objetivo

Parte a del troceo de TASK-180 (publicar el check carril en CI), partes TASK-180a, TASK-180b en la rama fix/task-180-publicar-el-check-carril-en-ci.

Orden `tc2 carril --rutas <f> [--nul] [--tarea <id>] [--json]` que da el
carril efectivo con `carril::minimo` (rutas y politica de la base) y el carril
de la tarea (`seleccion::orden::de_tarea`), con la linea `carril carril=<c>
minimo=<m> declarado=<d>`; una politica de la base invalida falla cerrado.
Workflow reutilizable `.github/workflows/carril.yml` (llamado desde
`pull_request_target`, saca la base, nunca ejecuta el head: lo trae como
dato para el diff) que compila tc2 a la version del workflow, corre la orden
y publica el check-run `carril` con `GITHUB_TOKEN` (App de Actions, como
espera `puertas.rs`): `success` con el carril en el resumen, `failure` si la
orden falla. Uso documentado en la cabecera del workflow y en la guia.

Objetivo de la tarea entera:

> main y develop exigen el check carril pero ningun workflow lo publica: tc2 finish y tc2 release se quedan en esperando (aviso de TASK-056).

## Criterios de aceptacion

- [ ] un workflow publica el check carril en cada PR contra develop y main
- [ ] tc2 finish de un PR con el carril verde no se queda en esperando por ese check

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-09T20:39:48Z | plan | automatico | persona | 0.22.0 |
| 2026-12-09T20:42:13Z | approve | automatico | persona | 0.22.0 |
| 2026-12-09T20:42:14Z | start | automatico | persona | 0.22.0 |
