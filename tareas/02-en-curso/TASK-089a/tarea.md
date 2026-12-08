---
id: TASK-089a
titulo: "datos de eleccion, hallazgos desglosados y escapados (parte a de TASK-089)"
tipo: feature
sprint: 8
etiquetas: []
complejidad: null
modelo_sugerido: sonnet
estado: en-curso
plan_aprobado: true
rama: feature/task-089-f8-6-medicion-del-acierto-de-skills-agen
asignado_a: charlie.bk@gmail.com
agente_revisor: general-purpose
skills_recomendados: []
regla_seleccion_skill: null
ultimo_commit_revisado: null
revision_codex: false
tokens_diseno: 691919
tokens_implementacion: null
tokens_revision: null
creado: 2026-11-14
actualizado: 2026-12-08
dependencias: [TASK-058a, TASK-085]
---
## Objetivo

Parte a del troceo de TASK-089 (F8-6 Medicion del acierto de skills, agentes y modelo), partes TASK-089a, TASK-089b, TASK-089c en la rama feature/task-089-f8-6-medicion-del-acierto-de-skills-agen.

Toca `tarea/coste.rs`, `metricas/hallazgos.rs`, `metricas/fila.rs` (+ literales de `Fila` en `lote/informe.rs`, `metricas/agregado.rs`, `metricas/informe.rs`); tests 4 y 5.

Objetivo de la tarea entera:

> Medición del acierto: hallazgos por revisora y por rol, coste y resultado por modelo, en `metricas` y en el informe por versión (RF-15)
>
> Tarea F8-6 del plan (docs/plan/PLAN-TASKCODE-2.md). Dependencias en el plan: F8-1, F4-6.
>
> Contexto (Carlos, 2026-11-14, RR-17, imprescindible): para cada tarea y cada rol (diseño, implementación, revisión) hay que elegir las skills y los agentes adecuados y el modelo según complejidad y carril, solo entre lo que está instalado en la máquina y el proyecto, anotar la elección en la tarea y medir si acierta (hallazgos por revisora y coste por modelo). En la 0.16 existe con `catalogo-skills.yml`, `skills_recomendados` y `modelo_sugerido`, pero se usó en 21 / 0 / 2 tareas de ToolsaWeb / OpenDockTrading / TaskCode porque el catálogo apenas se configuró: hoy la elección la hace el agente sin criterio registrado. Nada debe decidirlo el modelo «a ojo»: reglas deterministas. Detalle completo: docs/plan/AMPLIACION-2026-11-14.md §1–4.

## Criterios de aceptacion

- [ ] `Cuerpo::costes()` expone `revisor` y `ronda` de cada fila de `## Coste`, y un test lo comprueba con una tabla real
- [ ] Cada `Fila` de `metricas` lleva la eleccion por rol (formato 2: `roles`; formato 1: `modelo_sugerido`, `skills_recomendados`, revisora del informe) y los hallazgos por revisora, clase, severidad y ronda, contados una vez por `(revisora, id)` con la misma clave de dedup que `resumir_20` y `resumir_016` (test `hallazgos::desglose_por_revisora_clase_y_dedup`)
- [ ] Los escapados de puertas se cuentan segun F1-15 decision 12 (test `acierto::escapados_de_puertas`)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-08T21:58:29Z | plan | automatico | persona | 0.22.0 |
| 2026-12-08T22:07:25Z | approve | automatico | persona | 0.22.0 |
| 2026-12-08T22:07:26Z | start | automatico | persona | 0.22.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-08T22:06:29Z | diseno | agente:ab84223063253fb32 | 18 | 117820 | 553767 | 20314 | 29 | 691919 | - | - |
