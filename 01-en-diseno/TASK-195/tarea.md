---
id: TASK-195
titulo: "Guia de una pagina: lo que exige a la persona (ensayo de TASK-071b)"
tipo: fix
sprint: 0
etiquetas: [documentacion, guia]
complejidad: simple
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: fix/task-195-guia-de-una-pagina-lo-que-exige-a-la-per
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 482852
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-13
actualizado: 2026-12-14
dependencias: []
---
## Objetivo

Que docs/guia.md diga lo que el ensayo de TASK-071b encontro: tc2 identidad y tc2 approve exigen a la persona en un terminal con TC2_TOKEN_PERSONA (approve tambien una clave de firma de Git), finish exige el informe de la revision IA del workflow, y que hacer si doctor falla

## Criterios de aceptacion
- [ ] docs/guia.md explica tc2 identidad (terminal, TC2_TOKEN_PERSONA, cache) antes de tc2 plan (G1)
- [ ] docs/guia.md dice que tc2 approve necesita gpg.format y user.signingkey de Git (G2)
- [ ] docs/guia.md dice que finish exige el workflow de revision IA y que hacer sin el (G3, N4)
- [ ] Un nuevo ensayo con un subagente sin contexto llega a tc2 finish sin tropiezos de G1-G6

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-14T23:47:15Z | plan | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-14T23:50:32Z | diseno | agente:ae93802c3bfb08266 | 26 | 56044 | 414929 | 11853 | 23 | 482852 | - | - |
