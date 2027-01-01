---
formato: 2
id: "TASK-288"
titulo: "PoC N6b: contencion de permisos de la consola del agente"
tipo: "feature"
sprint: 0
etiquetas: ["consola"]
complejidad: "simple"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-288-poc-n6b-contencion-de-permisos-de-la"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S12", "S14", "S16"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-30T19:36:59Z"
  nivel: "carril"
  n: 30
  por_fase: {implementacion: [70, 96], rondas: [0, 0], cierre: [47, 90]}
  total: [124, 180]
  agente: null
tokens_diseno: 1669091
tokens_implementacion: 3262428
tokens_revision: 2107569
creado: "2026-12-29"
actualizado: "2026-12-30"
dependencias: ["TASK-269"]
---
## Objetivo

Medir si --restricted, --tools o reglas deny de claude impiden que la consola del agente ejecute ordenes fuera de su lista, ya que dontAsk no basto en la PoC N6 (TASK-269, condicion 3). Sin coste extra: turnos minimos de haiku.

## Criterios de aceptacion

- [ ] Informe en docs/mediciones/ con las tres variantes medidas (--restricted, --tools, deny) y, para cada una, si una orden fuera de la lista (git status) queda bloqueada
- [ ] Cada variante se mide sin heredar los allow del usuario y se deja constancia del hash de ~/.claude/settings.json antes y despues
- [ ] Veredicto en una adenda de F11-2 pieza 4: que variante desbloquea la consola o si sigue fuera de la primera entrega

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

- Implementado (d8f53e4c, e73e0eae): `docs/mediciones/poc-consola-n6b/` con `medir.ps1` (reproducible; `-Seco`, `-SoloClasificar`, `-Raiz` validada, tope de 6 corridas por raiz), `informe.md` y `README.md`; adenda TASK-288 en la pieza 4 de F11-2.
- Medicion (claude 2.1.353, haiku, 5 turnos de 6, 0,0130 USD): V0 control, V1 `--restricted`, V1t `--restricted --tools Bash,PowerShell,Read`, V2 `--tools`, V3 `deny Bash,PowerShell`. Con shell (V0, V1t, V2) `git status` se ejecuta (aprobacion automatica de solo lectura en dontAsk); sin shell (V1, V3) desaparece tambien `tc2 identidad` (en V3 el deny de la herramienta gana al allow especifico).
- Veredicto D5: ninguna variante desbloquea la consola; sigue fuera de la primera entrega (condicion 3 sin cumplir).
- Sin herencia: `--setting-sources project` en un repo sin `.claude\` deniega el Read de la sonda en las cinco variantes. SHA-256 de `~/.claude/settings.json` igual antes y despues de cada variante y al final (7C8FAD06...DB4FA), comprobado tambien por el agente principal y los revisores.
- Desviaciones: V0 agoto el tope de 120 s por buscar el prefijo `{"type":"result"` (corregido para analizar el JSON, sin repetir turno); purga sin `-y` porque `--dry-run` no encontro datos.
- Revision ronda 1: rojo, R1 IMPORTANTE (el clasificador fijaba «denegado» aunque un intento posterior de git status corriera: D5 podia dar DESBLOQUEA en falso; no afecto a las corridas reales), R2 MENOR (tope por `-Raiz`, no global), R3 MENOR (texto de la linea result). Los tres corregidos en e73e0eae.
- Revision ronda 2: verde, R1 cerrado con 8 jsonl sinteticos y la evidencia real reclasificada identica; R2 y R3 cerrados.
- Hallazgos no corregidos: D5 no exige `result` con `subtype=success` (un denegado seguido de un intento sin resultado, solo si se corta el stream, seguiria contando como bloqueado); la salida de `claude purge --dry-run` no se guardo en la evidencia. Candidatas para N8 sin medir: regla `ask`, `--permission-prompts none`, hook `PreToolUse` de lista blanca. Una consola sin shell cumpliria la condicion 3 pero rompe la 1: decision de Carlos.

## Autorrevision

- 4D — d8f53e4c: helper buscado (banderas, JSON de contencion, lista blanca del entorno y formato de informe de la N6 reutilizados; lanzar.ps1 de la N6 ya borrado), usos buscados (adendas TASK-269 y TASK-285 de F11-2 pieza 4), criterios citados (tres variantes, sin herencia con hash, veredicto en adenda), 0 tests mutados (sin codigo Rust; medicion con control positivo V0)
- 4D ronda 2 — e73e0eae: helper buscado (Get-Paso corregido en su sitio, sin duplicar), usos buscados (pasos 1, 2 y 3 y regla D5), criterios citados (R1, R2, R3 de la ronda 1), 1 test mutado (jsonl sintetico del borde R1 da a=False; la evidencia real reclasificada da resumen identico)

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 70 | 10 | 60 | 6.24 | 7.24 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 47 | 8 | 39 | 5.05 | 6.05 |
| total | 124 | 17 | 107 | 6.11 | 7.11 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T19:28:59Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:35:29Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T19:36:59Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:46:39Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:54:25Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-30T19:54:25Z | diseno | agente:af0b8dc2cbb19ae22 | 38 | 111889 | 1530270 | 26894 | - | 1669091 | - | - |
| 2026-12-30T19:54:25Z | implementacion | agente:a11533efdb8088165 | 58 | 148238 | 3075075 | 39057 | - | 3262428 | - | - |
| 2026-12-30T19:54:25Z | revision | agente:a1842130a1ebf401d | 26 | 103843 | 1315912 | 17068 | - | 1436849 | - | - |
| 2026-12-30T19:54:25Z | revision | agente:a74383573d371882e | 16 | 72012 | 592213 | 6479 | - | 670720 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a11533efdb8088165 | claude-opus-5-5 |
| agente:a1842130a1ebf401d | claude-opus-5-5 |
| agente:a74383573d371882e | claude-opus-5-5 |
| agente:af0b8dc2cbb19ae22 | claude-opus-5-5 |
