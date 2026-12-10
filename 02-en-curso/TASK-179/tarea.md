---
id: TASK-179
titulo: "descartar el codigo movido en los candidatos 4D"
tipo: fix
sprint: 0
etiquetas: [seguimiento-h7]
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: fix/task-179-descartar-el-codigo-movido-en-los-candid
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
actualizado: 2026-12-10
dependencias: []
---
## Objetivo

IMP-3 e IMP-4 aceptados en TASK-170c: con una copia exacta que ordena antes, git empareja mal el renombrado; un fichero movido y reescrito mas de la mitad sale como copia de su ruta vieja.

## Criterios de aceptacion
- [ ] un fichero movido no sale como copia de su ruta vieja aunque haya una copia exacta que ordene antes
- [ ] un fichero movido y reescrito mas de la mitad no sale como copia de su ruta vieja
- [ ] la copia real de un fichero movido sigue saliendo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-10T05:27:42Z | plan | automatico | persona | 0.22.0 |
| 2026-12-10T05:28:34Z | approve | automatico | automatico | 0.22.0 |
| 2026-12-10T05:28:36Z | start | automatico | persona | 0.22.0 |
