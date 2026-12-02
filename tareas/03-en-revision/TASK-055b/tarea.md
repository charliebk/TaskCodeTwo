---
id: TASK-055b
titulo: "Regla 4D en las instrucciones de la revisora y en el informe (parte b de TASK-055)"
tipo: feature
sprint: 7
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-revision
plan_aprobado: true
rama: feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 1309652
tokens_implementacion: 12637734
tokens_revision: 4474218
creado: 2026-12-02
actualizado: 2026-12-02
dependencias: [TASK-055a]
---
## Objetivo

Parte b del troceo de TASK-055 (F7-2 Resultado obligatorio en cada tarea), partes TASK-055a, TASK-055b, TASK-055c en la rama feature/task-055-f7-2-resultado-obligatorio-en-cada-tarea.

Entrega: las instrucciones del revisor IA describen las cuatro D, cada hallazgo puede llevar su D en el contrato `hallazgos` y el informe de la tarea escribe la seccion `## Regla 4D`.

## Criterios de aceptacion
- [ ] `tc2 hallazgos instrucciones` (y `prompt::componer`) describe las cuatro D con un ejemplo cada una y clasifica como IMPORTANTE la duplicacion y el disfraz reales (test sobre `instrucciones()` que recorre `Regla4d::TODAS`)
- [ ] El hallazgo admite `regla_4d` opcional con los cuatro valores; `esquemas/hallazgos.schema.json` y `EJEMPLO` lo recogen, el test esquema/ejemplo sigue en verde y un valor desconocido se rechaza
- [ ] `InformeTarea::markdown()` escribe `## Regla 4D` con una linea por D (`- Duplicacion: <ids abiertos>` o `cumple`), con test de un abierto de duplicacion y un cerrado de disfraz
- [ ] `cargo xtask verificar --perfil rapida` en verde

## Autorrevision

- rust-wasm-reviewer — 5f2fb162
- code-quality-reviewer — 5f2fb162
- 4D — 5f2fb162: helper buscado (molde Clase TODAS/texto, bucle de instrucciones, Severidad::texto, plano, AceptadoDe::abierto, motivo hallazgo-invalido; en tests abierto, EV_BORDE, BORDE, una, diff, ESQUEMA); usos buscados (tests de integracion que dependian del EJEMPLO o del informe: tests/hallazgos.rs aceptados=3 y tests/inyeccion.rs con el titulo `## Regla 4D`); criterios citados (C1 a C5 de la parte b); 12 tests mutados, 11 en rojo y 1 equivalente (serde(default) en Cabecera, quitado del codigo)
- Divergencias: severidad_minima es campo de Ficha4d; Cabecera sin serde(default) (equivalente); H3 anclado en un fichero nuevo del diff (src/promedio.rs) para no mover las lineas fijadas por otro test; `regla_4d: null` se acepta como ausente.

- rust-wasm-reviewer — 517db576
- code-quality-reviewer — 517db576
- 4D ronda 1 — 517db576: usos buscados (todos los consumidores de markdown(): revision/guardar.rs e INY-14; el required del esquema); 3 tests mutados (sin plano, separador de ids, regla_4d obligatoria en el esquema), los 3 en rojo

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-02T04:10:01Z | plan | automatico | persona | 0.20.0 |
| 2026-12-02T04:15:06Z | approve | automatico | persona | 0.20.0 |
| 2026-12-02T04:15:08Z | start | automatico | persona | 0.20.0 |
| 2026-12-02T04:57:27Z | review | automatico | persona | 0.20.0 |
| 2026-12-02T05:15:59Z | review | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T04:15:05Z | diseno | agente:a6733d72ed2c228f7 | 48 | 74478 | 1218971 | 16155 | 36 | 1309652 | - | - |
| 2026-12-02T04:57:27Z | implementacion | sesion:6d482018-73bb-4d45-a5fe-cfaccadcf4be | 18 | 17356 | 3485406 | 4682 | 0 | 3507462 | - | - |
| 2026-12-02T04:57:27Z | implementacion | agente:ac4fbca2ea95b2309 | 120 | 181065 | 8915245 | 33842 | 21 | 9130272 | - | - |
| 2026-12-02T05:07:40Z | revision | agente:a2b5e4dde5e96cd47 | 48 | 143654 | 2825892 | 21399 | 5 | 2990993 | 1 | rust-wasm-reviewer |
| 2026-12-02T05:07:40Z | revision | agente:a6f0452ffc94c879f | 28 | 117827 | 1357801 | 7569 | 5 | 1483225 | 1 | code-quality-reviewer |

## Revisores no relanzados

- ronda 2: code-quality-reviewer - solo tenia hallazgos MENOR pendientes y la correccion no toca sus ficheros
