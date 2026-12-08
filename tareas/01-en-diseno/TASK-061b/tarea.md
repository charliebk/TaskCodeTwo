---
id: TASK-061b
titulo: "adaptador GitLab (parte b de TASK-061)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-061-f8-4-espejo-opcional-en-issues-de-github
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-08
actualizado: 2026-12-08
dependencias: [TASK-061a]
---
## Objetivo

Parte b del troceo de TASK-061 (F8-4 Espejo opcional en issues de GitHub o GitLab), partes TASK-061a, TASK-061b, TASK-061c en la rama feature/task-061-f8-4-espejo-opcional-en-issues-de-github.

Endpoints en `gitlab.rs` y la batería compartida.

## Criterios de aceptacion
- [ ] GitHub y GitLab dan la misma línea byte a byte contra `Mock` en crear, sin cambios y actualizar (test `misma_linea_en_las_dos`)
- [ ] Sin persona, GitLab tampoco hace ninguna llamada; `cargo test` y `cargo clippy -- -D warnings` en verde

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T12:59:09Z | plan | automatico | persona | 0.22.0 |
