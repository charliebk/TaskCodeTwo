---
formato: 2
id: "TASK-297"
titulo: "T-B confirmacion remota: verificacion D4 pura y claves Confirmacion reservadas"
tipo: "feature"
sprint: 0
etiquetas: ["seguridad"]
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-297-t-b-confirmacion-remota-verificacion-d4"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcodetwo:brainstorm-arquitectura", "taskcodetwo:brainstorm-riesgos", "taskcodetwo:brainstorm-unificador"], reglas: ["M04", "S02", "S03", "S05", "S14"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["no-instalado:taskcodetwo:brainstorm-arquitectura", "no-instalado:taskcodetwo:brainstorm-riesgos", "no-instalado:taskcodetwo:brainstorm-unificador"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], senales: ["puertas-seguridad:etiqueta:seguridad"], inventario: "0e6141515b5d", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: ["taskcodetwo:code-quality-reviewer"], regla: null, reglas: ["M04", "S09", "S11", "S12", "S14", "S16"], senales: ["puertas-seguridad:etiqueta:seguridad"], avisos: ["dominio-sin-revisora:puertas-seguridad", "no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-31T02:42:12Z"
  nivel: "carril+complejidad+tamano"
  n: 12
  por_fase: {implementacion: [64, 83], rondas: [0, 0], cierre: [16, 59]}
  total: [85, 141]
  agente: null
tokens_diseno: 3831168
tokens_implementacion: 10987666
tokens_revision: 3226465
creado: "2026-12-30"
actualizado: "2026-12-31"
dependencias: []
---
## Objetivo

ADR F11-3 (TASK-295), D1 y D4: modulo confirmacion_remota con la funcion pura que deriva titulo, cuerpo y S del desafio y verifica una review (persona de la lista, APPROVED, commit_id == S, igualdad byte a byte, base tc2/confirmaciones, sin eventos renamed, S de un solo uso, submitted_at posterior a la ultima decision). ReviewApi lee submitted_at. Claves Confirmacion, Confirmacion-Pr y Confirmacion-Commit reservadas en fijo_valido. Incluye R295-N2: fijar el commit canonico de taskcodetwo/tareas del enlace al plan (p. ej. el primero que introduce el blob) o declararlo como dato de fuera.

## Criterios de aceptacion

- [ ] verificar acepta el caso positivo y rechaza cada condicion de D4 por separado (tests con mutantes)
- [ ] Commit canonico del enlace definido y probado (R295-N2)

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

T-B de la confirmacion remota (ADR F11-3, decision B1): la parte pura que comparten el PC (T-C, TASK-299) y la CI (T-D, TASK-298).

**Implementado** (c0ddb1f2):

- `confirmacion_remota` (modulo puro, sin red, git ni i18n): constantes, `TareaRemota`, `Derivado`, `PrLeido`, `CommitS`, `Entrada`, `Verificada`, `Rechazo` con `motivo()` en kebab.
  - `derivar`: titulo, cuerpo y mensaje de S con el formato exacto de D2 y las validaciones de D3 (verbo, lote de 1 a `MAX_LOTE`, finish de una sola tarea y sin enlace, version y nonce hex, repo valido, titulo saneado).
  - `verificar`: los 12 pasos de D4 en orden; umbral estricto sobre el maximo de `ultima_decision`; tolerancia de un solo `\n` final en S; devuelve todos los aprobadores validos, ordenados.
  - `MarcaConfirmacion` con `trailers()` y `leer()`.
- `Aprobador` pasa a struct `{usuario, commit, enviada}`; `ReviewApi` lee `submitted_at`. Usos ajustados en `estado-puertas` y `puerta_d6a` sin cambiar la regla.
- `fijo_valido` reserva las claves `Confirmacion*` sin distinguir mayusculas.
- `git::estado::plan_canonico`: primer commit que introduce el blob del plan (`--find-object --reverse -- <ruta>`), con titulo del `tarea.md` de ese commit; exige 40 hex antes de llamar a git. Lleva `expect(dead_code)` fuera de tests hasta que lo consuman T-C y T-D.
- Nota TASK-297 en D4 del ADR F11-3.

Tests: 6 nuevos (`t297_*`), 32 mutantes muertos en la implementacion y 3 mas en la ronda 2. `tc2 verificar --perfil rapida` en verde en las dos rondas (2606 s y 2492 s); clippy y fmt sin avisos.

**Revision.**

- Ronda 1 (c0ddb1f2): rojo. Sin fallos de seguridad en la verificacion; cuatro mutantes vivos en los tests.
  - I1 IMPORTANTE (disfraz): el test de reservas recorria la propia constante `CLAVES`. Corregido en 7321c4f1: el test escribe las claves a mano.
  - M1 MENOR: sin test del caso sin decision previa. Corregido en 7321c4f1.
  - M2 MENOR: sin test de finish con enlace. Corregido en 7321c4f1.
  - M3 MENOR, no corregido: con varios candidatos, `any` frente a `all` solo cambia el motivo del rechazo (`FechaIlegible` o `AprobacionAnterior`), no si se acepta. Se acepta (ciclo corto).
- Ronda 2 (7321c4f1): verde. I1 cerrado con evidencia (el mutante que quita `Confirmacion-Pr` pone el test en rojo); M1 y M2 comprobados con sus mutantes; sin hallazgos nuevos.

**Observaciones del revisor para T-C y T-D**: `verificar` no comprueba que S sea la cabeza del PR (le toca a quien llama); `plan_canonico` devuelve `Err` y no `None` si falta `tarea.md` (falla cerrado); la comprobacion `objeto_de` en `plan_canonico` es defensiva y ningun test la distingue.

## Autorrevision

- 4D — c0ddb1f2: helper buscado (distribucion::hex_minuscula y github::repo_valido reutilizados; es_hex nuevo por falta de longitud), usos buscados (Aprobador en estado-puertas y puerta_d6a), criterios citados (D1-D12 del plan y criterios 1 y 2), 32 tests mutados
- 4D ronda 2 — 7321c4f1: helper buscado (sin helpers nuevos, solo tests), usos buscados (fijo_valido es el unico consumidor de CLAVES), criterios citados (I1, M1 y M2 de la ronda 1), 3 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 64 | 70 | 6 | 0.09 | 0.91 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 16 | 53 | 37 | 0.70 | 0.30 |
| total | 85 | 123 | 38 | 0.31 | 0.69 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-30T23:24:50Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-30T23:35:46Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-31T02:42:12Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-31T03:52:27Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-31T04:46:30Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-31T04:46:30Z | diseno | agente:ad6bcc7001832f116 | 68 | 154419 | 3629038 | 47643 | - | 3831168 | - | - |
| 2026-12-31T04:46:30Z | implementacion | agente:a73ef790cdd11a4ec | 140 | 217015 | 10707775 | 62736 | - | 10987666 | - | - |
| 2026-12-31T04:46:30Z | revision | agente:ac92fb30b3987ffe0 | 46 | 145344 | 2369450 | 17722 | - | 2532562 | - | - |
| 2026-12-31T04:46:30Z | revision | agente:a86d72030d0fc4c33 | 18 | 83667 | 605144 | 5074 | - | 693903 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a73ef790cdd11a4ec | claude-opus-5-5 |
| agente:a86d72030d0fc4c33 | claude-opus-5-5 |
| agente:ac92fb30b3987ffe0 | claude-opus-5-5 |
| agente:ad6bcc7001832f116 | claude-opus-5-5 |
