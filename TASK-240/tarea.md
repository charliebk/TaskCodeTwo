---
formato: 2
id: "TASK-240"
titulo: "F11-4a Servidor local de tc2 panel: puerto libre, seguridad y pagina estatica"
tipo: "feature"
sprint: 11
etiquetas: ["panel"]
complejidad: "media"
carril: "funcionalidad"
estado: "en-revision"
motivo: null
plan_aprobado: true
rama: "feature/task-240-f11-4a-servidor-local-de-tc2-panel"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], senales: ["puertas-seguridad:palabra:token"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:palabra:token"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:.gitattributes"]}
estimacion:
  calculada: "2026-12-21T16:36:58Z"
  nivel: "carril"
  n: 6
  por_fase: {implementacion: [53, 70], rondas: [0, 0], cierre: [32, 60]}
  total: [83, 130]
  agente: null
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
creado: "2026-12-21"
actualizado: "2026-12-21"
dependencias: ["TASK-129", "TASK-130"]
---
## Objetivo

Parte a de la TASK-132 (troceada por la regla de una hora; plan en tareas/TASK-132/planificacion/plan-final.md, seccion Troceo, Parte a): tc2 panel sin --json arranca un servidor local std::net que sirve una pagina estatica embebida con las pestanas Dashboard y Planificacion.

## Criterios de aceptacion

- [ ] tc2 panel abre el navegador en http://127.0.0.1:<puerto> con las pestanas Dashboard y Planificacion (test con el navegador sustituido); si el navegador falla, avisa con la URL y sigue
- [ ] Dos paneles de dos proyectos arrancan a la vez sin choque de puerto, cada uno en un puerto libre que se muestra al arrancar (test); con --puerto N ocupado falla con motivo
- [ ] Solo escucha en 127.0.0.1, solo GET/HEAD (405), valida Host/Origin y token con cookie nombrada por puerto, y una conexion ociosa no bloquea a las demas (test)
- [ ] La pagina va embebida en el ejecutable, funciona sin Node y sin red en tiempo de ejecucion, con tema claro y oscuro y CSP default-src self

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — 2157020f: helper buscado (http_mock, comun/verificacion, ring rand, escritura::atomica, huella::en_comun), usos buscados (rama_de_estado y Commit movidos a tests/comun/tareas.rs), criterios citados C1-C4 y seguridad, 23 tests mutados (22 en rojo, M22 sobrevive por redundante)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T13:52:42Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T13:54:48Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T16:36:58Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T20:19:39Z | review | automatico | agente | 0.1.0-rc.1 |
