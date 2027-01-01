---
formato: 2
id: "TASK-228"
titulo: "doctor parte a: ok en exclude, gitignore y versionar tras migrar (troceo de TASK-210)"
tipo: "fix"
sprint: 0
etiquetas: ["cli", "doctor"]
complejidad: "media"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-228-doctor-parte-a-ok-en-exclude-gitignore-y"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M03", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M03"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M03", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/actualizar.rs", "desviacion:crates/tc2/src/migrar.rs", "desviacion:crates/tc2/src/migrar/deshacer.rs"]}
estimacion:
  calculada: "2026-12-20T06:33:43Z"
  nivel: "repo"
  n: 242
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: 9434916
tokens_revision: 8404349
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: []
---
## Objetivo

Troceo de TASK-210 por decision de Carlos (2026-12-19). Plan de referencia: el plan-final de TASK-210, seccion Troceo. Parte 210a: regla unica en huella, actualizar escribe todas las LINEAS_* con su marcador compatible y versionar con dos motivos. Decision de Carlos: el criterio se cumple si una migracion nueva da ok y el Topoplanet ya migrado avisa con su arreglo (tc2 init), sin relajar avisos ciertos.

## Criterios de aceptacion

- [ ] tc2 doctor da ok en exclude, gitignore y versionar en un proyecto recien migrado con tc2 actualizar (test con mutacion)
- [ ] Un proyecto migrado antes del arreglo, como Topoplanet, recibe un aviso con su arreglo (tc2 init) en vez de un falso fallo (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte a del troceo de TASK-210: regla unica de linea en `huella` (`misma_linea`, `faltan`, `con_lineas`, constantes `EXCLUDE_TAREAS` y `EXCLUDE_WORKTREES`); `tc2 actualizar` escribe todas las `LINEAS_*` de exclude y gitignore como `init`; `versionar` distingue `sin-versionar` (confirmado por `git status`, arreglo el commit) de `cambia-al-iniciar` (arreglo `tc2-init`); el marcador de la migracion gana `exclude_worktrees` (serde default, sin subir version) para que la vuelta atras quite solo lo que anadio. Resultado: `tc2 doctor` da ok tras una migracion nueva, y un proyecto migrado antes del arreglo (Topoplanet, comprobado en solo lectura: exclude y .gitignore solo con `/tareas/`) recibe avisos con `arreglo=tc2-init`, sin relajar avisos ciertos (decision de Carlos).

Revision por pares (opus, independiente, reproduciendo en clon):
- Ronda 1 (abc10239): 0-2-2. I1 ningun test cubria un `sin-versionar` real; I2 ningun test fijaba `exclude_worktrees` (una vuelta atras podia borrar una linea de la persona); N1 las instrucciones de deshacer a mano no nombraban la linea de worktrees; N2 `excluir_worktrees` de `tc2 start` no usaba la regla unica. Corregidos en f2e2e641.
- Ronda 2 (f2e2e641): los cuatro cerrados, sin hallazgos nuevos; mutantes del revisor M1, M2 y M2' mueren.

Verificacion rapida en verde en abc10239 (2389 s) y f2e2e641 (2475 s). Mutantes: 4 + 3 del implementador y 3 del revisor, todos en rojo.

## Autorrevision

- 4D — abc10239: helper buscado, usos buscados, criterios citados, 4 tests mutados
- 4D ronda 2 — f2e2e641: helper buscado, usos buscados, criterios citados, 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 59 | 14 | 0.24 | 0.76 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 81 | 45 | 0.56 | 0.44 |
| total | 95 | 141 | 46 | 0.33 | 0.67 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:28Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:05:26Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T06:33:43Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T07:33:03Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T09:03:38Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T09:03:38Z | implementacion | agente:a1593d38dcdff571f | 140 | 340644 | 9047651 | 46481 | - | 9434916 | - | - |
| 2026-12-20T09:03:38Z | revision | agente:affab9448341ca009 | 128 | 321696 | 8046756 | 35769 | - | 8404349 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a1593d38dcdff571f | claude-sonnet-5-5 |
| agente:affab9448341ca009 | claude-opus-5-5 |
