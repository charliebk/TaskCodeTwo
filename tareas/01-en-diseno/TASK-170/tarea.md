---
id: TASK-170
titulo: "F7-5 Regla 4D preventiva en todo el ciclo del plugin"
tipo: feature
sprint: 7
etiquetas: [regla-4d]
complejidad: null
modelo_sugerido: sonnet
estado: en-diseno
plan_aprobado: false
rama: feature/task-170-f7-5-regla-4d-preventiva-en-todo-el-cicl
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 4307513
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-26
actualizado: 2026-12-02
dependencias: [TASK-055a, TASK-055b, TASK-055c]
---
## Objetivo

Que todo el codigo y todos los procesos (scripts, workflows, config) que se generen o revisen con el plugin TaskCodeTwo cumplan la Regla 4D por construccion: sin Duplicacion, sin Desviacion del objetivo, sin Diluvio y sin Disfraz. La 4D deja de ser una auditoria a posteriori y entra en cada fase: plan, implementacion, autorrevision, revision por pares y cierre. Complementa TASK-055 (seccion Regla 4D del informe de revision exigida en finish) sin repetirla. Origen: segunda auditoria 4D (docs/auditoria-4d-2026-11-25.md, 114 hallazgos, varios introducidos por las propias correcciones).

## Criterios de aceptacion
- [ ] Plan: el plan-final que genera tc2 lleva una seccion obligatoria de reutilizacion 4D (helpers y utilidades existentes buscados con git grep, cuales se reutilizan y por que no se crea uno nuevo) y tc2 approve rechaza un plan sin ella; con test en rojo si se quita la comprobacion
- [ ] Implementacion: las instrucciones que tc2 da al implementador exigen buscar el helper antes de crear uno y prohiben copiar con pequenas diferencias; tc2 calcula de forma determinista los candidatos de duplicacion del diff (cuerpos normalizados iguales o casi iguales y nombres repetidos frente a todo el repo) y los entrega como Candidatos 4D; con test sobre un diff con una copia real
- [ ] Desviacion: tc2 compara las rutas que toca el diff con el alcance del plan y avisa de lo que sale de el; la tarea solo avanza si el cambio se anota en el Resultado o se bifurca en otra tarea; con test
- [ ] Diluvio: tc2 avisa de forma determinista cuando el diff supera el tamano esperado para la complejidad y el carril de la tarea, y pide justificar o reducir; con test
- [ ] Disfraz: la autorrevision exige una linea 4D por ronda con usos buscados y N tests mutados (mutante en verde y control en rojo) y tc2 review la rechaza si falta; las reglas de Disfraz cubren tests que no comprueban, comentarios que prometen lo que el codigo no hace y stubs; con test
- [ ] Revision: las revisoras locales y la de CI reciben la Regla 4D, los Candidatos 4D y la orden de buscar todos los usos fuera del diff; duplicacion y disfraz reales son IMPORTANTE como minimo; se reutiliza lo que deje hecho TASK-055 sin duplicarlo
- [ ] Procesos: la misma regla se aplica a scripts, workflows, plantillas y config, no solo al codigo Rust; con un caso de prueba en un script
- [ ] Medicion: tc2 deja por tarea el recuento 4D (candidatos, hallazgos por D, mutantes) y la tendencia entre auditorias docs/auditoria-4d-*.md, para comprobar que las auditorias a posteriori van a menos

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T18:41:19Z | plan | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T18:55:54Z | diseno | agente:a988aa280a06cd02e,a3d5290cc5df4dc1e,ae1c6cf9251749ceb | 150 | 218596 | 4038842 | 49925 | 111 | 4307513 | - | - |
