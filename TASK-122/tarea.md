---
formato: 2
id: "TASK-122"
titulo: "tc2 roadmap --grafo: grafo completo de tareas (RF-04)"
tipo: "feature"
sprint: 0
etiquetas: ["roadmap", "grafo"]
complejidad: "media"
carril: null
estado: "terminada"
motivo: null
plan_aprobado: true
rama: "feature/task-122-tc2-roadmap-grafo-grafo-completo-de-tare"
asignado_a: "charlie.bk@gmail.com"
roles:
  diseno: {modelo: null, skills: [], regla: null}
  implementacion: {modelo: "sonnet", skills: [], regla: null}
  revision: {agente: "general-purpose", modelo: null, skills: [], regla: null}
estimacion: null
tokens_diseno: 712342
tokens_implementacion: 10698211
tokens_revision: null
creado: "2026-11-17"
actualizado: "2026-11-30"
dependencias: []
legado:
  ultimo_commit_revisado: null
  revision_codex: false
---
## Objetivo

TASK-031 (F3-4) deja fuera el grafo completo de RF-04. Esta tarea anade tc2 roadmap --grafo, que imprime el grafo completo (sin commitearlo, ADR F1-1) con el mismo nucleo situacion/grafo.

## Criterios de aceptacion
- [x] tc2 roadmap --grafo imprime el grafo completo en Mermaid sin escribir nada (test) — `tests/roadmap.rs::roadmap_grafo_imprime_todas_sin_escribir` (todas las tareas, refs, principal y `tareas/` iguales; `--json` con `texto=`), `roadmap::tests::grafo_grande_sale_entero_y_se_avisa` (501 nodos y 500 aristas enteros, aviso por stderr) y `tests/roadmap.rs::roadmap_uso` (`--grafo` con `--escribir`/`--comparar` da uso)
- [x] Coincide con el orden de tc2 next (test) — `tests/roadmap.rs::roadmap_grafo_sigue_el_orden_de_next` (nodos `lista` en el orden de `listas=` y `marcha` en el de `en-marcha=`)

## Resultado

Un commit de codigo, `6c0f79e`; D1 = a, D2 = a, D3 = a, D4 = a, sin trocear.

- **Orden.** `roadmap [--comparar | --escribir | --grafo] [--json]`:
  `Modo::Grafo` lee con el mismo `situacion_en` que `Imprimir` (un solo
  `Situacion`), sin `estado::transaccion` ni commit. Escribe lo mismo que
  `roadmap` sin opciones (la ref `origin/taskcodetwo/tareas` y la marca de
  sincronizacion del `fetch`, D3 = a); la frescura va a stderr. No exige la
  zona manual: rota, el grafo sale igual.
- **Mermaid.** `mermaid::bloque` = `dibujo` (sin limite) + `demasiado_grande`
  + la nota de siempre. `salida_de_referencia` sigue verde contra
  `tests/fixtures/roadmap/referencia.md` sin regenerarla (sin `TC2_REESCRIBIR`).
- **Grafo.** `generar::grafo(s) -> Grafo { texto, nodos, aristas }`: abiertas
  con `Datos::abiertas` (orden de `next`, atascadas detras por numero), luego
  terminadas y descartadas por numero, al final las ilegibles sin ficha;
  inexistentes sin dibujar. Se extraen `clase` (funcion libre, no metodo de
  `Datos`: no usa `self`), `ilegible` y `abierta`, que comparten
  `grafo_del_hito` y `Datos::abiertas`.
- **Aviso.** Si pasa de 500 aristas o 50 000 caracteres sale entero y avisa
  `avisos=grafo-grande` (stderr en es/en con nodos y aristas).
- **Suposiciones del plan, verificadas.** `lib.rs::con_json` quita `--json`
  en cualquier posicion antes de `roadmap::orden` (asi `--grafo --json` da
  `ok` con `texto=`, probado). `Personas` solo la usa `Datos::con_quien`, que
  el grafo no llama: `Personas::default()` basta. RF-04 (`REQUISITOS-FUNCIONALES.md:121`)
  solo pide «el grafo bajo demanda, no se commitea»: no define el orden;
  manda D1 = a.
- **Medida en este repo.** El repo aun usa `tareas/` de la 0.16, sin rama de
  estado (`roadmap --grafo` da `sin-rama-de-estado`); se copiaron sus 158
  `tarea.md` a una rama de estado en un remoto temporal: 158 nodos, 217
  aristas, 17 251 caracteres, codigo 0 y sin aviso (lejos de 500 / 50 000).
- **Verificacion.** `cargo fmt --all --check` ok; `cargo clippy --workspace
  --all-targets --locked -- -D warnings` ok; `cargo test --workspace --locked
  --no-fail-fast`: 999 pasan, 0 fallan, 13 ignorados, 51 resultados (con
  doc-tests).
- **No verificado.** `--grafo` sobre la rama de estado real de un proyecto
  2.0 (solo la copia de este repo y fixtures); el render en GitHub de un
  grafo por encima del tope.
- **Revision ronda 1 (rust-wasm-reviewer): aprobada.** MENOR-1 aceptado
  (ciclo corto): ningun test ejerce el descarte de aristas a dependencias
  inexistentes en `generar::grafo` (mutante `if true` sigue verde); el
  codigo es correcto y sigue el criterio de `grafo_del_hito`. Queda para una
  tarea de seguimiento de tests.

## Autorrevision

- 4D — 6c0f79e: helper buscado, usos buscados, criterios citados, 4 tests mutados
- **Detalle 4D:** helper buscado (`mermaid::bloque`/`id_de`/`Nodo`,
  `Datos::abiertas`/`estado`, `deps`, `situacion_en`, `con_avisos`,
  `texto_de_avisos`, helpers de `tests/roadmap.rs`: `refs`, `principal`,
  `lista`, `con_codigo`; el montaje del juego de `next` se extrae a
  `con_juego_de_next` y lo usa tambien el test existente), usos buscados
  (`bloque` solo en `grafo_del_hito`; texto de uso en el catalogo y en
  `roadmap_uso`; los ADR no se tocan), criterios citados (C1, C2, D1-D4).
- **Mutantes** (aplicar, test concreto, restaurar reescribiendo el fichero y
  `git diff` sin restos; 4, todos ROJO): `bloque` en vez de `dibujo` en
  `generar::grafo` → `grafo_grande_sale_entero_y_se_avisa`; quitar terminadas
  y descartadas → `roadmap_grafo_imprime_todas_sin_escribir`; abiertas por
  numero en vez del orden de trabajo → `roadmap_grafo_sigue_el_orden_de_next`;
  aceptar un segundo argumento con `--grafo` → `roadmap_uso`.

## Transiciones

| fecha | fase | modo | decidido_por | version |
|---|---|---|---|---|
| 2026-11-29T18:18:39Z | plan | automatico | persona | 0.20.0 |
| 2026-11-30T01:22:36Z | approve | automatico | persona | 0.20.0 |
| 2026-11-30T01:22:38Z | start | automatico | persona | 0.20.0 |
| 2026-11-30T02:33:55Z | review | automatico | persona | 0.20.0 |
| 2026-11-30T03:01:49Z | finish | automatico | persona | 0.20.0 |

## Coste

| fecha | fase | fuente | entrada | cache_escritura | cache_lectura | salida | lecturas | total | ronda | revisor |
|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-29T18:31:00Z | diseno | agente:adee5151a2ec5ad9f | 20 | 42008 | 253806 | 6408 | 11 | 302242 | - | - |
| 2026-11-29T18:31:01Z | diseno | agente:a40a0288346bce4a6 | 18 | 47761 | 239665 | 6144 | 11 | 293588 | - | - |
| 2026-11-29T18:31:02Z | diseno | agente:a39a7bae24ddb25e7 | 10 | 28914 | 80248 | 7340 | 5 | 116512 | - | - |
| 2026-11-30T02:33:55Z | implementacion | sesion:a3bd0e5a-84a6-493e-88fc-1ee15fd41bce | 22 | 9755 | 1345468 | 3306 | 1 | 1358551 | - | - |
| 2026-11-30T02:33:55Z | implementacion | agente:aac344532496605d2 | 134 | 533506 | 8760579 | 45441 | 7 | 9339660 | - | - |

## Duracion

- Estimada: 150 min
- Real (de la rama abierta al cierre con merge, sin pausas): 99 min
- Paso de la hora: 99 min reales frente a 150 estimados
- Cierre (finish): 1272 s, de 2026-11-30T02:40:37Z a 2026-11-30T03:01:49Z
