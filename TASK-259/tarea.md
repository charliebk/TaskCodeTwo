---
formato: 2
id: "TASK-259"
titulo: "Trailers Origen y Lote en los commits del lote de approve"
tipo: "feature"
sprint: 11
etiquetas: ["panel", "seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-259-trailers-origen-y-lote-en-los-commits"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:aprobacion"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:aprobacion"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad", "puertas-seguridad:palabra:aprobacion"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/i18n/catalogo/git.rs"]}
estimacion:
  calculada: "2026-12-29T18:08:52Z"
  nivel: "carril+complejidad+tamano"
  n: 9
  por_fase: {implementacion: [60, 96], rondas: [0, 0], cierre: [13, 60]}
  total: [84, 163]
  agente: null
tokens_diseno: 4963273
tokens_implementacion: 20668780
tokens_revision: 2693558
creado: "2026-12-25"
actualizado: "2026-12-29"
dependencias: ["TASK-246"]
---
## Objetivo

Seguimiento de la TASK-246: los commits de un lote de approve llevan trailers Origen y Lote para que board y doctor avisen de aprobaciones recientes por lote; comprobar antes que los binarios actuales ignoran trailers desconocidos.

## Criterios de aceptacion

- [ ] Cada commit del lote lleva Origen y Lote (test)
- [ ] tc2 board avisa de aprobaciones por lote recientes (test)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

**Implementado** (commit 6d919f28, PR 53):
- Los commits de `aprobar_lote_confirmado` llevan, tras `Plan-Blob` y dentro del mensaje firmado, `Origen: panel|cli` y `Lote: <nonce del desafio> k/N` (D1, D2). `Origen` es declarativo: `panel` solo con `--origen panel`, que pasa el panel (D3).
- Trailers literales en `Sello::Firmado { fijos }`, validados antes de firmar (`error motivo=trailer-invalido`, D4). `MarcaLote`/`OrigenLote` definen el formato una sola vez; `sacar_valor` extraido de `sacar_vistas`; `trailer_de` movido a `git/estado.rs`.
- Lectura: `lotes_desde` + `lotes_a_avisar` (72 h, N >= 2) compartidos por `tc2 board` (aviso en stderr y `lotes-recientes=`) y `tc2 doctor` (hallazgo `estado lotes`) (D5-D7).
- i18n: `AVISO_LOTES_RECIENTES`, `TRAILER_INVALIDO`, `LOTE_ORIGEN` (es/en). ADR: adenda TASK-259 en F11-1; seguimiento de TASK-246 hecho.
- Comprobacion previa: `lectores_ignoran_trailers_desconocidos` en verde sobre develop antes de escribir; inventario de lectores (incluido el binario v0.1.0-rc.1) en el plan.

**Divergencias con el plan**: `--origen panel` hasta el commit se prueba por la biblioteca (el binario no puede escribir sin gesto real); `--origen cli` explicito se rechaza (D3 solo admite panel); `aprobar_lote_confirmado` gana el parametro `origen`; lector compartido `lotes_recientes`; doctor sin rama de estado da `no-comprobado motivo=sin-rama-de-estado`; `tests/doctor.rs` admite `git log` como lectura; dos tests de mas (uno necesario para matar el mutante «sin --origen da panel»).

**Verificacion**: `tc2 verificar --perfil rapida` en verde (2881 s); 17 mutantes del implementador, todos en rojo.

**Revision** (ronda 1, code-quality-reviewer, independiente): VERDE, 0 CRITICO, 0 IMPORTANTE, 3 MENOR, aceptados sin corregir por ciclo corto y llevados a la tarea de seguimiento TASK-290:
- H1: ningun test fija que el instante del lote sea el del commit mas nuevo (sobrevive el mutante `min`).
- H2: la deduplicacion por k no tiene test (una k repetida solo puede venir de un commit forjado sin firmar).
- H3: `fijo_valido` no rechaza claves reservadas (`Plan-Blob`, `Operacion`); hoy no explotable porque las claves son `&'static str`, pero el ADR promete mas de lo que valida el punto de firma.

**Limites aceptados**: Origen declarativo, avisos falsos por commits sin firmar con `Lote:` (ruido), falsos negativos de binarios anteriores (TASK-257, A5).

## Autorrevision

- 4D — 6d919f28: helper buscado (Sello::Firmado, construir_commit_sellado, Desafio::nonce, sacar_vistas->sacar_valor, trailer_de movido, aprobacion_vigente, patron ya_no_tuyas y hallazgo worktree), usos buscados (constructores de Sello, lectores de mensajes de la rama de estado, aprobar_lote_confirmado), criterios citados (seguimiento adenda TASK-246 de F11-1), 17 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 60 | 83 | 23 | 0.27 | 0.73 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 13 | 14 | 1 | 0.07 | 0.93 |
| total | 84 | 96 | 12 | 0.13 | 0.87 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-29T17:59:38Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T18:08:15Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-29T18:08:52Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T19:35:14Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-29T19:49:12Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-29T19:49:12Z | diseno | agente:a8d285f4a76c559c7 | 76 | 196741 | 4727124 | 39332 | - | 4963273 | - | - |
| 2026-12-29T19:49:12Z | implementacion | agente:af3f5be4ca4fdc93d | 206 | 288651 | 20307736 | 72187 | - | 20668780 | - | - |
| 2026-12-29T19:49:12Z | revision | agente:acc9287dbf95be9e3 | 50 | 136621 | 2541807 | 15080 | - | 2693558 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a8d285f4a76c559c7 | claude-opus-5-5 |
| agente:acc9287dbf95be9e3 | claude-opus-5-5 |
| agente:af3f5be4ca4fdc93d | claude-opus-5-5 |
