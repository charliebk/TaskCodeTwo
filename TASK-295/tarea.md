---
formato: 2
id: "TASK-295"
titulo: "ADR: confirmar approve y finish desde el movil cuando se trabaja en remote control"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-295-adr-confirmar-approve-y-finish-desde-el"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:amenaza", "puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:firma"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:amenaza", "puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:firma"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:amenaza", "puertas-seguridad:palabra:aprobacion", "puertas-seguridad:palabra:firma"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:docs/adr/F1-6-identidades-agente-revisor-persona.md", "desviacion:docs/adr/F11-1-panel-web.md", "desviacion:docs/adr/README.md"]}
estimacion:
  calculada: "2026-12-30T22:39:12Z"
  nivel: "carril+complejidad+tamano"
  n: 11
  por_fase: {implementacion: [69, 83], rondas: [0, 0], cierre: [14, 59]}
  total: [86, 141]
  agente: null
tokens_diseno: 2950270
tokens_implementacion: 5938094
tokens_revision: 5676271
creado: "2026-12-30"
actualizado: "2026-12-30"
dependencias: []
---
## Objetivo

Peticion de Carlos (2026-12-30): cuando trabaja con Claude Code en remote control desde el movil no esta delante del PC y no puede hacer el gesto de Windows Hello de --confirmar so. Decidir como confirmar approve y finish desde el movil sin rebajar RR-04 (el agente no aprueba ni cierra): comparar al menos la llave de acceso del movil como autenticador FIDO2 por QR/Bluetooth (hybrid de Windows Hello), una confirmacion firmada en el movil (app o pagina con WebAuthn) y una aprobacion por GitHub movil, con su amenaza (quien puede forzar el gesto), coste cero y lo que exige en la maquina.

## Criterios de aceptacion

- [ ] ADR en docs/adr/ con las alternativas, su modelo de amenaza frente a RR-04 y la decision
- [ ] PoC minima de la alternativa elegida medida en esta maquina con el movil de Carlos, o motivo para no hacerla
- [ ] Tareas de implementacion dadas de alta con su orden

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

- Entregado (daf30aa0, df1d7c73): ADR nuevo `docs/adr/F11-3-confirmacion-remota.md` (aceptada con condicion D7), notas de enlace en la adenda TASK-245 de F11-1 y en F1-6, fila en el indice de ADR. Decision: confirmar approve y finish desde el movil con la review «Approve» de un PR de confirmacion en GitHub Mobile (B1), atada a S = desafio byte a byte; la garantia la da la puerta `carril`; condicionada a que Carlos retire del PC las credenciales de `charliebk` con escritura en PR (D7). Plan B sin esa condicion: passkey del movil en una pagina WebAuthn de GitHub Pages (A′, D13). Environments, commit web, GitLab, hybrid BLE, segunda cuenta y tunel descartados con motivo.
- PoC: P0 hecha (solo lectura: repo publico, sin environments ni proteccion, PR del bot `Bot` 358716741, Carlos `User` 11063961; credenciales de Carlos en el PC: gh con scope `repo` y entradas GCM, sin leer ningun token). P1 y P4 no hechas: no hay via soportada para que la App abra un PR con base arbitraria y pida revisores sin leer la .pem ni escribir codigo; pasan a criterios de la TASK-299 (T-C). En GitHub no se creo nada. P2 y P3 ejecutables ya sobre el PR 61 (Carlos aprueba desde GitHub Mobile fuera de casa; lectura sin autenticar de sus reviews), pendientes de Carlos. P5/D7 pendiente de decision de Carlos.
- Tareas dadas de alta (etiqueta seguridad): TASK-296 T-A (detector de credenciales de persona; incluye R295-N1), TASK-297 T-B (verificacion D4 pura y claves reservadas; incluye R295-N2), TASK-298 T-D (puerta del plan en carril; dep. 297; incluye R295-N3 y branches-ignore de ci.yml), TASK-299 T-C (approve --confirmar github; dep. 296, 297, 298; incluye P1 y P4), TASK-300 T-E (finish --confirmar github; dep. 299, 298), TASK-301 T-F (bandeja del panel; dep. 299), TASK-302 T-G (analisis de GitLab). Si Carlos rechaza D7, 299 y 300 se sustituyen por las del plan B (A′-0 PoC, A′-1, A′-2) segun el ADR.
- Revision ronda 1: rojo, 4 IMPORTANTE (phishing: lo aprobado no era lo visto; D7 incompleta: TC2_TOKEN_PERSONA, otros tokens del administrador de credenciales, --confirmar so con gh auth token; firmantes de D6a por el camino D4; P2/P3 ejecutables ya) y 3 MENOR (base de tc2 review, D4 byte a byte y submitted_at con decisiones B1, orden del plan B). Todos corregidos en df1d7c73.
- Revision ronda 2: verde, 7 cerrados. 3 MENOR nuevos no corregidos aqui y llevados a sus tareas: R295-N1 (el detector no ve el permiso de un PAT fine-grained) a TASK-296; R295-N2 (commit canonico del enlace al plan) a TASK-297; R295-N3 (varios aprobadores en firmantes) a TASK-298.
- Hallazgos no corregidos: `Contents: write` en el PAT de D7.1 permitiria commits por API (hoy salen `web-flow`, excluido); a confirmar en TASK-296. `develop` sin proteccion (la App podria editar personas.yml), fuera de alcance (F1-5). Correccion al plan: empujar ramas de confirmacion lanzaria `ci` por el `push:` sin filtro; asignado a TASK-298.

## Autorrevision

- 4D — daf30aa0: helper buscado (Desafio, puerta_d6a, aprobadores y fijo_valido citados para reutilizar; ningun formato nuevo), usos buscados (adendas TASK-245 de F11-1 y F1-6, indice README), criterios citados (ADR con alternativas y amenaza, PoC con motivo de no hacer P1, tareas listadas), 0 tests mutados (solo documentacion)
- 4D ronda 2 — df1d7c73: helper buscado (mismas piezas citadas: Desafio, puerta_d6a, firmantes de carril.rs, GhAuthToken), usos buscados (modelo de amenaza, D1, D4, D5, D7, PoC, T-A..T-G y plan B), criterios citados (R295-1..7), 0 tests mutados (solo documentacion)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 69 | 7 | 62 | 9.38 | 10.38 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 14 | 19 | 5 | 0.28 | 0.72 |
| total | 86 | 26 | 60 | 2.29 | 3.29 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T22:28:03Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T22:37:34Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T22:39:12Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T22:45:51Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T23:05:20Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-30T23:05:20Z | diseno | agente:a60afa7c50d744992 | 64 | 142269 | 2767263 | 40674 | - | 2950270 | - | - |
| 2026-12-30T23:05:20Z | implementacion | agente:ae43503fffb6f2cb5 | 96 | 302634 | 5589470 | 45894 | - | 5938094 | - | - |
| 2026-12-30T23:05:20Z | revision | agente:a59cf7a0062cf03b7 | 72 | 138209 | 4435075 | 27343 | - | 4600699 | - | - |
| 2026-12-30T23:05:20Z | revision | agente:ad4042826f25e7214 | 22 | 90343 | 969337 | 15870 | - | 1075572 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a59cf7a0062cf03b7 | claude-opus-5-5 |
| agente:a60afa7c50d744992 | claude-opus-5-5 |
| agente:ad4042826f25e7214 | claude-opus-5-5 |
| agente:ae43503fffb6f2cb5 | claude-opus-5-5 |
