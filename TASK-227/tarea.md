---
formato: 2
id: "TASK-227"
titulo: "F9-3 parte b: aplicar y deshacer la cadena 2.x y prueba 2.0 a 2.1 (troceo de TASK-065)"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: "media"
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-227-f9-3-parte-b-aplicar-y-deshacer-la"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "opus", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura", "taskcode-plugin:brainstorm-riesgos", "taskcode-plugin:brainstorm-unificador"], reglas: ["M05", "S02", "S05", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura", "no-instalado:taskcode-plugin:brainstorm-riesgos", "no-instalado:taskcode-plugin:brainstorm-unificador"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M05"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "opus", skills: [], regla: null, reglas: ["M05", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer", "desviacion:crates/tc2/src/huella.rs", "diluvio:1023/750"]}
estimacion:
  calculada: "2026-12-20T03:14:33Z"
  nivel: "repo"
  n: 241
  por_fase: {implementacion: [45, 65], rondas: [0, 45], cierre: [36, 57]}
  total: [95, 144]
  agente: null
tokens_diseno: null
tokens_implementacion: 19244589
tokens_revision: 7913446
creado: "2026-12-20"
actualizado: "2026-12-20"
dependencias: ["TASK-226"]
---
## Objetivo

Segunda parte de TASK-065 (F9-3), troceada por decision de Carlos (2026-12-19). Aplicar la cadena con --plan <hash> por la transaccion existente, marcador y deshacer, y paso 2 a 3 de prueba solo bajo cfg(test) con prueba de extremo a extremo. Plan de referencia: el plan-final de TASK-065, seccion Parte b.

## Criterios de aceptacion

- [ ] Un proyecto en formato 2 llega a la 2.1 de prueba con --simular y --plan <hash>, sin otra intervencion, con tareas e IDs intactos (test)
- [ ] Deshacer devuelve config y tareas al estado previo byte a byte y un fallo a mitad de cadena no deja nada a medias (test)
- [ ] Una segunda aplicacion dice nada que hacer y no crea commits (test)
- [ ] El paso de prueba solo existe en tests; la tabla real queda vacia

## Escenarios

<opcional: 1. **Dado** <estado>, **cuando** <accion>, **entonces** <resultado>>

## Resultado

Parte b de F9-3 (troceo de TASK-065): `tc2 actualizar --plan <hash>` aplica la cadena de formatos 2.x en un commit de codigo en la rama local `actualizar/cadena` (sin push; el PR lo abre la persona), todo o nada, con trailers `Plan`, `Actualizado-desde` y `Config-sha256`; `--deshacer` antes del merge vuelve byte a byte y rechaza (`cadena-con-cambios`, `cadena-mergeada`, `rama-en-uso`, `arbol-sucio`, `rama-previa-ausente`) cualquier caso en que borraria trabajo de la persona; con una migracion 0.16 pendiente sale `migracion-pendiente` sin tocar su marcador, y con una 0.16 terminada (`completa: true`) la cadena sigue. Prueba 2.0 -> 2.1 sintetica bajo cfg(test); tabla real vacia. Cierra los 3 MENOR de la TASK-226 (hash y formato de `config-formato`, frontera 0.16/cadena, `tabla-mal-formada`). Referencia (es/en) regenerada con la cadena y sus motivos.

Revision por pares (opus, independiente, reproduciendo en clon):
- Ronda 1 (484966c3): 0-2-2. H1 IMPORTANTE `--deshacer` borraba un amend con fichero nuevo; H2 IMPORTANTE cualquier `previo.json` (tambien el `completa: true` de toda migracion terminada) bloqueaba la cadena; H3 MENOR vuelta atras decia `hecha` con la config borrada del arbol por un smudge roto; H4 MENOR faltaba documentar. Corregidos en ad0e2e01 (H3: salida veraz `vuelta-atras=parada paso=arbol` con el arreglo, porque `restore` no esta en la lista de subcomandos de `git/puerto.rs`).
- Ronda 2 (ad0e2e01): H1-H4 cerrados; H5 IMPORTANTE nuevo: un amend de solo la config se perdia. Corregido en cd67c8dc con el trailer `Config-sha256`.
- Ronda 3 (cd67c8dc): H5 cerrado, sin hallazgos nuevos (probado tambien con autocrlf y eol=crlf).

Riesgo residual aceptado: con un filtro smudge roto la vuelta atras deja ` D .taskcode/config.yml` en el arbol (esta en HEAD, no se pierde) y lo dice.

Verificacion rapida en verde en 484966c3 (2562 s), ad0e2e01 (2304 s) y cd67c8dc (2419 s). 21 mutantes de la implementacion y 4+ del revisor, todos en rojo.

## Autorrevision

- 4D — 484966c3: helper buscado, usos buscados, criterios citados, 19 tests mutados
- 4D ronda 2 — ad0e2e01: helper buscado, usos buscados, criterios citados, 6 tests mutados
- 4D ronda 3 — cd67c8dc: helper buscado, usos buscados, criterios citados, 2 tests mutados

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 74 | 29 | 0.40 | 0.60 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 110 | 74 | 0.67 | 0.33 |
| total | 95 | 184 | 89 | 0.48 | 0.52 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-20T00:48:22Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T01:07:04Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-20T03:14:33Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T04:29:02Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-20T06:33:03Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-20T06:33:03Z | implementacion | agente:ab4ad839542a8437b | 190 | 779912 | 18371064 | 93423 | - | 19244589 | - | - |
| 2026-12-20T06:33:03Z | revision | agente:a578355bf7fccf5f8 | 106 | 554247 | 7316170 | 42923 | - | 7913446 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a578355bf7fccf5f8 | claude-opus-5-5 |
| agente:ab4ad839542a8437b | claude-sonnet-5-5 |
