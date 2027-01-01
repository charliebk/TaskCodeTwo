---
formato: 2
id: "TASK-218"
titulo: "Ocultar la migracion desde TaskCode de la referencia y las guias"
tipo: "feature"
sprint: 9
etiquetas: []
complejidad: null
carril: "funcionalidad"
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-218-ocultar-la-migracion-desde-taskcode-de-l"
asignado_a: {id: 11063961, login: "charliebk"}
roles:
  diseno: {modelo: "sonnet", skills: [], regla: null, agentes: ["taskcode-plugin:brainstorm-arquitectura"], reglas: ["M04", "S02", "S14"], avisos: ["no-instalado:taskcode-plugin:brainstorm-arquitectura"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  implementacion: {modelo: "sonnet", skills: [], regla: null, reglas: ["M04"], inventario: "4ae8a71a30bc", catalogo: "4f53cda18c2b"}
  revision: {agente: "general-purpose", modelo: "sonnet", skills: [], regla: null, reglas: ["M04", "S09", "S12", "S14"], avisos: ["no-instalado:taskcodetwo:code-quality-reviewer"]}
estimacion:
  calculada: "2026-12-19T22:25:47Z"
  nivel: "repo"
  n: 238
  por_fase: {implementacion: [45, 66], rondas: [0, 45], cierre: [36, 59]}
  total: [95, 144]
  agente: null
tokens_diseno: 531028
tokens_implementacion: 1828044
tokens_revision: 2127259
creado: "2026-12-18"
actualizado: "2026-12-19"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

Decision de Carlos (2026-12-18): la migracion desde TaskCode legacy (actualizar desde TaskCode y desinstalar --taskcode) es solo para sus proyectos, no para los usuarios de tc2. Se queda en el binario pero no aparece en la referencia ni en las guias publicas; se borrara cuando todos sus proyectos esten migrados.

## Criterios de aceptacion
- [ ] actualizar desde TaskCode y desinstalar --taskcode no aparecen en docs/referencia*.md ni en las guias publicas, y siguen funcionando igual, con test
- [ ] La referencia generada sigue coincidiendo con la publicada (referencia_publicada_es_la_generada en verde)

## Autorrevision

- 4D — 6d049712: helper buscado, usos buscados, criterios citados, 3 tests mutados

## Resultado

La migracion desde TaskCode (`actualizar --simular|--plan|--deshacer|--informe|--desde` y `desinstalar --taskcode`) ya no aparece en la referencia, la ayuda ni las guias publicas, y sigue funcionando igual (decision de Carlos 2026-12-18).

### Commits

- `ef9285f1`: catalogo (`i18n/catalogo/actualizar.rs` y `desinstalar.rs`): `USO_ACTUALIZAR`, `QUE_ACTUALIZAR` y `USO_DESINSTALAR` solo con lo publico; el texto completo pasa a `MIGRACION_USO_ACTUALIZAR` y `MIGRACION_USO_DESINSTALAR` (es y en), que `catalogo::usos()` no recoge por no empezar por `USO_`. `migrar.rs` y `desinstalar/mod.rs` eligen el uso completo si los argumentos traen opciones de migracion; motivo y codigo de salida iguales. `docs/referencia.md` y `.en.md` regeneradas; `docs/distribucion/instalar.md` sin el ejemplo `--taskcode` ni el bloque de F9-10.
- `6d049712`: tests `migracion_legado_no_sale_en_referencia_ni_guias` y `migracion_legado_sigue_en_el_binario` en `tests/referencia.rs`.

### Evidencia

- Mutaciones: `actualizar --simular` en el uso publico -> rojo; uso publico siempre en `migrar.rs` -> rojo; deriva del texto duplicado de desinstalar -> rojo (tras endurecer la comprobacion a prefijo mas espacio).
- Tests afectados: `referencia` 9/9, `desinstalar` 46/46, `actualizar_proyecto` 28/28, `--lib i18n` 7/7, `--lib migrar` 63/63; fmt y clippy limpios.
- `tc2 verificar --perfil rapida`: verde, 2287 s.

### Revision por pares (local, ronda 1, `6d049712`)

Revisora `taskcode-plugin:rust-wasm-reviewer` (opus, agente independiente): veredicto verde, 0 CRITICO, 0 IMPORTANTE. Superficies publicas buscadas (README, docs, distribucion, plugin): sin menciones. Ingles revisado.

MENOR aceptados sin corregir (ciclo corto):
- M1: de las cinco opciones que eligen la ayuda completa en `migrar.rs`, solo `--simular` tiene test (tc2 rechazo el hallazgo por `mutante-no-coincide` al anclarlo, pero el revisor lo ejecuto: quitar las otras sigue en verde).
- M2: `--desde` sin `--taskcode` en `desinstalar` no tiene test.
- M3: la comprobacion de prefijo contra la deriva solo corre en espanol.

Observaciones fuera del diff, sin cambio: `init::ARREGLO_016` sigue proponiendo `tc2 actualizar --simular` en proyectos 0.16 (es su publico); `docs/distribucion/instalar.md:125` remite a F9-2.

## Duracion

| fase | estimado_min | real_min | error_min | relativo | razon |
|---|---|---|---|---|---|
| implementacion | 45 | 49 | 4 | 0.09 | 0.91 |
| rondas | 0 | 0 | 0 | 0.00 | 0.00 |
| cierre | 36 | 5 | 31 | 5.63 | 6.63 |
| total | 95 | 55 | 40 | 0.74 | 1.74 |

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-12-19T22:21:55Z | plan | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T22:25:40Z | approve | automatico | persona | 0.1.0-rc.1 |
| 2026-12-19T22:25:47Z | start | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T23:14:58Z | review | automatico | agente | 0.1.0-rc.1 |
| 2026-12-19T23:20:24Z | finish | automatico | persona | 0.1.0-rc.1 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-12-19T23:20:24Z | diseno | agente:a5077a9be51be07e3 | 30 | 47938 | 467261 | 15799 | - | 531028 | - | - |
| 2026-12-19T23:20:24Z | implementacion | agente:a89c3dcb4439568f6 | 42 | 105116 | 1709469 | 13417 | - | 1828044 | - | - |
| 2026-12-19T23:20:24Z | revision | agente:a7096239e262e24a0 | 48 | 115541 | 1996313 | 15357 | - | 2127259 | - | - |

## Modelos

| fuente | modelo |
|---|---|
| agente:a5077a9be51be07e3 | claude-sonnet-5-5 |
| agente:a7096239e262e24a0 | claude-opus-5-5 |
| agente:a89c3dcb4439568f6 | claude-sonnet-5-5 |
