---
formato: 2
id: "TASK-249"
titulo: "Aviso del hook y adenda F1-8 de quien confia (parte b de TASK-247)"
tipo: "fix"
sprint: 0
etiquetas: ["seguridad"]
complejidad: "simple"
carril: "fix"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "fix/task-249-aviso-del-hook-y-adenda-f1-8-de-quien"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M02", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M02"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M02", "S09", "S11", "S12", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/verificacion.rs", "desviacion:crates/tc2/src/verificacion/ejecutar.rs"]}
estimacion:
  calculada: "2026-12-23T00:08:39Z"
  nivel: "carril"
  n: 13
  por_fase: {implementacion: [90, 107], rondas: [0, 0], cierre: [67, 90]}
  total: [141, 180]
  agente: null
tokens_diseno: null
tokens_implementacion: 2449331
tokens_revision: 1260829
creado: "2026-12-22"
actualizado: "2026-12-23"
dependencias: ["TASK-248"]
---
## Objetivo

Parte b de TASK-247: verificar --hook con confianza=cambiado avisa de pedir la confianza a la persona y el ADR F1-8 recoge quien puede volver a confiar y sus limites

## Criterios de aceptacion

- [ ] tc2 verificar --hook con confianza=cambiado escribe en stderr un aviso propio que pide acudir a la persona en su terminal, sin bloquear (codigo 0)
- [ ] El ADR F1-8 recoge quien puede volver a confiar, con alternativas, motivo y las vias que siguen abiertas (freno al reflejo, no garantia)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte b de la TASK-247 (criterios C2 y C3), sobre la puerta de persona de la TASK-248.

- C2: `verificar --hook` sin confianza (nunca confiada o cambiada) sigue saliendo con 0, no ejecuta la orden y avisa con `HOOK_CAMBIADA` (es/en) de que la verificacion no se ha ejecutado y hay que pedirselo a la persona. `CAMBIADA` y `NUNCA_CONFIADA` dicen que solo la persona puede confiar; `QUE_CONFIAR` documenta el rechazo `motivo=identidad rol=persona`, codigo 3.
- C3: adenda TASK-247/248/249 en el ADR F1-8 (4 vias, decision, motivo, residuo A5/RN-06, las cuatro vias del agente); `docs/referencia.md` y `.en.md` regeneradas desde el catalogo.
- Commits 45b0a7bb y 35b34365 (ronda 1). Verificacion rapida verde sobre 45b0a7bb (2600 s); la correccion de ronda 1 (un assert y una linea del ADR) con `--test verificar` 25 ok y fmt limpio.

### Revision
- Ronda 1 (sonnet): 2 MENOR, los dos corregidos en 35b34365. M1: ningun test fijaba que una config ilegible no mande pedirselo a la persona (mutante `!= Some("rojo")` sobrevivia; ahora el test cae). M2: ruta de `rol_no_valido` en la adenda. El validador descarto M1 por `severidad-bajo-minimo-4d` (llevaba regla_4d disfraz en un MENOR; friccion 31), por eso se corrigio igualmente.
- Ronda 2 (sonnet): verde, 0-0-1. R2-1 MENOR aceptado: la adenda dice que `plataforma/credenciales.rs` repite el rechazo de persona y no lo hace (sobra en esa frase).

### Seguimiento
- Quitar `credenciales.rs` de la frase de la adenda F1-8 (R2-1).
- `docs/ci/verificacion-reutilizable.md` (lineas 471 y 522) sigue diciendo que el aviso manda ejecutar `tc2 confiar`.
- Comprobar en una sesion real de Claude Code que se ve el stderr del hook; si no, `systemMessage`.
- Unificar con `identidad::exigir_persona` las comprobaciones de `conexion.rs` y `espejo.rs`.

## Autorrevision

- 4D — 45b0a7bb: helper buscado (aviso_de_hook, Mensaje y textos! reutilizados; ninguno nuevo), usos buscados (CAMBIADA, NUNCA_CONFIADA, como_hook, referencia generada desde el catalogo), criterios citados C2 y C3 de TASK-247, 1 test mutado (2 mutaciones)
- 4D ronda 2 — 35b34365: helper buscado (ninguno nuevo), usos buscados (rol_no_valido en conexion.rs y operaciones.rs; M2 corregido), criterios citados C2 y C3, 1 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 90 | 53 | 37 | 0.68 | 1.68 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 67 | 10 | 57 | 5.72 | 6.72 |
| total | 141 | 63 | 78 | 1.22 | 2.22 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-23T00:06:28Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T00:07:50Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-23T00:08:39Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T01:02:05Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-23T01:12:03Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-23T01:12:03Z | implementacion | agente:a4e3ea5254450f71c | 52 | 129505 | 2302900 | 16874 | - | 2449331 | - | - |
| 2026-12-23T01:12:03Z | revision | agente:aa27f01168d948c6b | 30 | 102345 | 1146670 | 11784 | - | 1260829 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a4e3ea5254450f71c | claude-sonnet-5-5 |
| agente:aa27f01168d948c6b | claude-sonnet-5-5 |
