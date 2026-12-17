---
id: TASK-212a
titulo: "catálogo y modelo (120 min) (parte a de TASK-212)"
tipo: feature
sprint: 9
etiquetas: [migracion, cli]
complejidad: alta
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-212-actualizar-conserva-todo-y-demuestra-que
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 2568612
tokens_implementacion: null
tokens_revision: null
creado: 2026-12-17
actualizado: 2026-12-17
dependencias: [TASK-211]
---
## Objetivo

Parte a del troceo de TASK-212 (actualizar conserva todo y demuestra que no pierde datos), partes TASK-212a, TASK-212b, TASK-212c, TASK-212d en la rama feature/task-212-actualizar-conserva-todo-y-demuestra-que.

`migrar/legado.rs` con las filas 1-85 y la regla por defecto; `Destino::Legado`; `Tarea.legado` con lectura y escritura; unificar los sitios 4D listados; los textos «en legado» (`config/validar.rs:188`, `config/mod.rs:468`). Se entrega sola: `desde_v1` deja de perder nada. Tests: los dos primeros de C1.

Objetivo de la tarea entera:

> Implementa la tabla de la TASK-211: tc2 actualizar traduce cada dato de la 0.16/0.2x a su equivalente de la 2.0 y lo que la 2.0 no usa lo guarda legible (bloque legado en el frontmatter de formato 2 y carpeta legado/ en la rama de estado taskcodetwo/tareas), y un informe demuestra campo a campo que no se pierde nada. Reutiliza migrar/formato2.rs, migrar/adopcion.rs y migrar/criterio.rs. Para un proyecto ya migrado (Topoplanet en la TASK-069a) recupera lo descartado desde el commit anterior a la migracion.

## Criterios de aceptacion

- [ ] `migrar/legado.rs` es la unica tabla de destinos (filas 1-85 de la adenda TASK-211 de F1-12 y regla por defecto `legado motivo=no-inventariado`); `RETIRADAS` de `migrar.rs` y `Destino::Retirar` desaparecen, con test que recorre `CLAVES_V1` y `CLAVES_016` enteras
- [ ] Una tarea 0.16 con las 22 claves fuera de su valor por defecto y una clave desconocida sale en formato 2 con `revision_codex`, `ultimo_commit_revisado` y la desconocida bajo `legado:` con su valor crudo, y tc2 la vuelve a leer y reescribir sin avisos ni cambios (test; mutacion: reponer `RETIRADAS` lo pone en rojo)
- [ ] Toda clave de config de la 0.16 que no se renombra va a legado (`decision=legado` en el plan), nunca a la config de formato 2, con test

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-17T22:44:19Z | plan | automatico | persona | 0.22.0 |
| 2026-12-17T22:53:54Z | approve | automatico | persona | 0.22.0 |
| 2026-12-17T22:53:55Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-17T22:51:17Z | diseno | agente:aaae6bcde5e9136a7,a469e0be8ef5b3028,aee9f98f1c47b9c22,a6874907b7541de41 | 100 | 256384 | 2275029 | 37099 | 63 | 2568612 | - | - |
