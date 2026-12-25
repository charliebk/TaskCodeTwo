---
formato: 2
id: "TASK-246"
titulo: "F11-9c Lote de aprobar y cerrar por POST desde el panel"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: "alta"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-246-f11-9c-lote-de-aprobar-y-cerrar-por-post"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-testing", "taskcodetwo:brainstorm-unificador"], reglas: ["M06", "S02", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-testing", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "opus", skills: [], regla: null, reglas: ["M06"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M06", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estado/cerrojo.rs", "desviacion:crates/tc2/src/i18n/catalogo/panel.rs", "desviacion:crates/tc2/src/i18n/catalogo/plan.rs", "diluvio:1747/1700"]}
estimacion:
  calculada: "2026-12-25T21:14:59Z"
  nivel: "carril"
  n: 16
  por_fase: {implementacion: [72, 135], rondas: [0, 0], cierre: [54, 91]}
  total: [131, 213]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-25"
dependencias: ["TASK-245"]
---
## Objetivo

Parte c de la TASK-223 (plan en tareas/TASK-223/planificacion/plan-final.md, Troceo, Parte c): POST con Origin obligatorio, lote con una confirmacion y trabajo asincrono, cerrojo de un escritor, revalidacion de la version del plan y adenda al ADR de la TASK-129.

## Criterios de aceptacion

- [ ] POST sin Origin propio responde 403 y la rama de estado no cambia (test)
- [ ] Un lote de N tareas pide una confirmacion y deja N commits; con fallo en una se para e informa por tarea (test)
- [ ] Un plan cambiado entre la bandeja y la confirmacion se rechaza (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — cc6ecf9f: helper buscado (Desafio y quien_confirmado, version_del_plan, paso_aprobar_version, Cerrojo::tomar extendido con tomar_en, MAX_LOTE frente a MAX_HITO, accion::ejecutar, leer_peticion/responder/origin_valido extendidos, con_quien/guardar_plan/preparar_hito extendidos), usos buscados (Desafio::nuevo en plan, terminar y tests; transicion y de_una_tarea en lib.rs; PLAZO y accion::ejecutar; include_str de panel sustituido por read_dir), criterios citados (C1 POST sin Origin 403 y rama sin cambios; C2 un desafio, N commits y parada con informe por tarea; C3 plan cambiado rechazado antes del gesto y al sellar), 9 tests mutados
- 4D ronda 2 — 2d14bb3c: helper buscado (Bloqueado/terminado/id_de de trabajo::tests, post/contexto de servidor::tests extendido con post_de, Varias de accion::tests, pedir/pedir_con de panel_servidor, tomar_confirmacion reutilizado en terminar.rs, lote_confirmado/blob_de de aprobar.rs), usos buscados (motivos sin-respuesta/sin-linea solo los produce accion::ejecutar; los tres topes MAX_LOTE en accion, post_trabajo y validar_lote; tomar_confirmacion en approve y finish), criterios citados (C1 defensa del POST 413/400/415; C2 tope, no-pendiente, un escritor e informe por tarea con desconocido; plan paso 7 y decisiones 5, 7, 10 y 11 de la adenda), 9 tests mutados

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-25T19:51:15Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T20:02:37Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-25T21:14:59Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-25T22:41:40Z | review | automatico | agente | 0.1.0-rc.1 |
