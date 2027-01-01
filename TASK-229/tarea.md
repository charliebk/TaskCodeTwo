---
formato: 2
id: "TASK-229"
titulo: "doctor parte b: aviso del worktree de estado con cambios sin guardar (troceo de TASK-210)"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "doctor"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-229-doctor-parte-b-aviso-del-worktree-de"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M03", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/estado/sin_guardar.rs"]}
estimacion:
  calculada: "2026-12-20T09:04:11Z"
  nivel: "repo"
  n: 243
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 60]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: 10112854
tokens_revision: 5527012
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-210 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-210, seccion Troceo. Parte 210b: criterios 2 y 3 de TASK-210. Decision de Carlos: el aviso sale tambien en status y board, no solo en doctor.

## Criterios de aceptacion

- [ ] tc2 doctor, tc2 status y tc2 board avisan con un arreglo no destructivo cuando el worktree de estado tiene cambios sin guardar, p. ej. un fichero borrado (test)
- [ ] docs/guia.md y docs/guia.en.md avisan de no cambiar el principal a un commit anterior a la migracion con tareas/ montado, con el test de referencia.rs ajustado si aplica

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte b del troceo de TASK-210: `tc2 doctor` (hallazgo `estado worktree`), `tc2 status` y `tc2 board` (clave `tareas-sin-guardar=N` y aviso por stderr) avisan cuando el worktree de estado `tareas/` tiene cambios sin guardar, con un arreglo no destructivo: `git --literal-pathspecs -C <carpeta> restore --worktree -- <rutas>` solo para ficheros borrados (como mucho 20) y `git -C <carpeta> status` para el resto; nunca confirma, borra ni toca ficheros nuevos. Si git falla o falta la carpeta, doctor da `no-comprobado` y status/board siguen sin avisar. Unificada la busqueda de la carpeta montada (`carpeta_montada`, antes copiada en roadmap). Guias es/en avisan de no volver a un commit anterior a usar `tc2` con `tareas/` montado (siguen en 100 lineas). Decision de Carlos: el aviso sale tambien en status y board.

Revision por pares (opus, independiente, reproduciendo en clon):
- Ronda 1 (3e8602da): 0-1-6. H1 IMPORTANTE: `git restore` trata las rutas como patrones y restaurar `notas[1].md` pisaba `notas1.md` editado a mano (reproducido). H3-H7 MENOR (tests del fallo de git, borde de 20, aserción muerta, borrado preparado en el indice, carpeta `tareas/` borrada entera). Corregidos en d3008594. H2 MENOR (mas de 20 borrados solo propone `git status`) aceptado: el arreglo no cambia, los textos ya no prometen mas.
- Ronda 2 (d3008594): todos cerrados; 1 MENOR nuevo aceptado sin corregir (ciclo corto): R2-1 el aviso y las guias escriben "hasta 20" a mano en vez de `MAX_RESTAURAR`.

Verificacion rapida en verde en 3e8602da (2526 s) y d3008594 (2578 s). Mutantes: 5 + 6 del implementador y 4 del revisor, todos en rojo.

## Autorrevision

- 4D — 3e8602da: helper buscado, usos buscados, criterios citados, 5 tests mutados
- 4D ronda 2 — d3008594: helper buscado, usos buscados, criterios citados, 6 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 65 | 20 | 0.31 | 0.69 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 63 | 27 | 0.43 | 0.57 |
| total | 95 | 128 | 33 | 0.26 | 0.74 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:37Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:05:35Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T09:04:11Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T10:08:56Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T11:24:35Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T11:24:35Z | implementacion | agente:a5e08b3b226ad1378 | 138 | 399331 | 9656992 | 56393 | - | 10112854 | - | - |
| 2026-12-20T11:24:35Z | revision | agente:af0e7809d7c66c998 | 90 | 302242 | 5185828 | 38852 | - | 5527012 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a5e08b3b226ad1378 | claude-sonnet-5-5 |
| agente:af0e7809d7c66c998 | claude-opus-5-5 |
