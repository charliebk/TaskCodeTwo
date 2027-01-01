---
formato: 2
id: "TASK-239"
titulo: "doctor da ok a la status line si ya esta en la configuracion de Claude"
tipo: "fix"
sprint: 0
etiquetas: []
complejidad: "simple"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-239-doctor-da-ok-a-la-status-line-si-ya-esta"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M02", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-21T08:01:38Z"
  nivel: "carril"
  n: 9
  por_fase: {implementacion: [65, 107], rondas: [0, 0], cierre: [67, 85]}
  total: [141, 178]
  agente: null
tokens_diseno: 353977
tokens_implementacion: 5531262
tokens_revision: 1378667
creado: "2026-12-21"
actualizado: "2026-12-21"
dependencias: []
---
## Objetivo

Que tc2 doctor deje de decir status-line pegar-a-mano cuando la status line ya esta puesta (friccion 4 de la TASK-225).

## Criterios de aceptacion

- [ ] Con la status line de tc2 en .claude/settings.json o settings.local.json, doctor da ok en ese hallazgo; sin ella sigue dando pegar-a-mano con el texto exacto.
- [ ] Un settings ilegible o ajeno no hace fallar doctor: da no-comprobado con su motivo.

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Implementado (PR #18, commits 46f2d3f8 y ce7a4896):

- `tc2 doctor` deja de pedir `status-line pegar-a-mano` cuando la status line de tc2 ya esta puesta (friccion 4 de la TASK-225). `status_line_puesta` (doctor/estado.rs) lee `.claude/settings.json` y `.claude/settings.local.json` del proyecto (nunca `~/.claude`) con la precedencia de Claude Code: la efectiva es la del ultimo ajuste que define `statusLine`. Si es `distribucion::STATUS_LINE` recortada: `instalacion status-line ok ruta=<fichero>`. Si no: el `aviso motivo=pegar-a-mano` de siempre. Si el ajuste que podria ganar no se lee o no es un objeto: `no-comprobado motivo=json-invalido|no-se-lee|ajustes-ajenos ruta=<fichero>`. doctor no falla en ningun caso; `init` no cambia (solo su comentario).
- Reutilizacion: `inventario::leer_json` extraido de `json_de`, e `inventario::status_line_de` compartido entre `ajustes()` y doctor (sin tercer recorrido).
- Tests: 12 unitarios en `doctor::estado::tests` y uno de integracion en tests/doctor.rs (sin ajustes, con tc2, con ajuste roto; `init --json` sigue dando `pendiente pegar-a-mano`). 10 mutantes en rojo.

Revision independiente (sonnet, rust-wasm-reviewer):

- Ronda 1: 1 IMPORTANTE y 2 MENOR. H1: `ok` falso sin precedencia (tc2 en settings.json y otra orden en settings.local.json); corregido. H2 MENOR: tercer recorrido de los ajustes; corregido con `status_line_de`. H3 MENOR (rechazado por `validar`, linea fuera del diff): faltaba el caso inverso; anadido.
- Ronda 2: sin hallazgos (dos mutantes de precedencia detectados).

No corregido: `"statusLine": null` cuenta como definida y anula la de tc2, igual que en el inventario; no se ha comprobado como lo trata Claude Code.

Verificacion: `tc2 verificar --perfil rapida` en rojo la primera vez por un test fragil ajeno (tests/soporte.rs `en_el_puerto_cerrado_no_escucha_nadie`, puerto reutilizado por otro proceso), y en verde despues (2725 s y 3141 s).

## Autorrevision

- 4D — 46f2d3f8: helper buscado (inventario::json_de extraido a leer_json, distribucion::STATUS_LINE), usos buscados (status-line, pegar-a-mano, statusLine), criterios citados, 7 tests mutados
- 4D ronda 2 — ce7a4896: helper buscado (status_line_de extraido de inventario::ajustes), usos buscados (statusLine en inventario y doctor), criterios citados, 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 65 | 90 | 25 | 0.28 | 0.72 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 67 | 90 | 23 | 0.26 | 0.74 |
| total | 141 | 180 | 39 | 0.22 | 0.78 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-21T03:45:04Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T03:49:01Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-21T08:01:38Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T10:23:09Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-21T12:14:46Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-21T12:14:46Z | diseno | agente:a3c2e610aaeb6aa03 | 20 | 43550 | 302536 | 7871 | - | 353977 | - | - |
| 2026-12-21T12:14:46Z | implementacion | agente:a4861aaa0f8f89595 | 106 | 372535 | 5129361 | 29260 | - | 5531262 | - | - |
| 2026-12-21T12:14:46Z | revision | agente:a33f892cb4806819c | 36 | 188875 | 1180778 | 8978 | - | 1378667 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a33f892cb4806819c | claude-sonnet-5-5 |
| agente:a3c2e610aaeb6aa03 | claude-sonnet-5-5 |
| agente:a4861aaa0f8f89595 | claude-sonnet-5-5 |
