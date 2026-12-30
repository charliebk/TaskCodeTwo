---
formato: 2
id: "TASK-288"
titulo: "PoC N6b: contencion de permisos de la consola del agente"
tipo: "feature"
sprint: 0
etiquetas: ["consola"]
complejidad: "simple"
carril: "funcionalidad"
estado: "en-revision"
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
tokens_diseno: null
tokens_implementacion: null
tokens_revision: null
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

<obligatoria al cerrar: que se hizo, divergencias con el plan, hallazgos no corregidos y por que>

## Autorrevision

- 4D — d8f53e4c: helper buscado (banderas, JSON de contencion, lista blanca del entorno y formato de informe de la N6 reutilizados; lanzar.ps1 de la N6 ya borrado), usos buscados (adendas TASK-269 y TASK-285 de F11-2 pieza 4), criterios citados (tres variantes, sin herencia con hash, veredicto en adenda), 0 tests mutados (sin codigo Rust; medicion con control positivo V0)
- 4D ronda 2 — e73e0eae: helper buscado (Get-Paso corregido en su sitio, sin duplicar), usos buscados (pasos 1, 2 y 3 y regla D5), criterios citados (R1, R2, R3 de la ronda 1), 1 test mutado (jsonl sintetico del borde R1 da a=False; la evidencia real reclasificada da resumen identico)

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T19:28:59Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:35:29Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-30T19:36:59Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T19:46:39Z | review | automatico | agente | 0.1.0-rc.1 |
