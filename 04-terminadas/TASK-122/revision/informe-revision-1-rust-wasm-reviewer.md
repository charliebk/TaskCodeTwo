# Informe de revision — TASK-122 (ronda 1)

- Tarea: TASK-122 — tc2 roadmap --grafo: grafo completo de tareas (RF-04)
- Revisor: rust-wasm-reviewer
- Commit revisado: 61817ff53104dc1934c4913bb975c1d5de3d2772
- Veredicto: aprobada

## Hallazgos

| # | Severidad | Estado | Hallazgo |
|---|---|---|---|
| 1 | MENOR | aceptado | `generar::grafo` descarta las dependencias inexistentes (`if d.fichas.contains_key(dep) \|\| d.ilegibles.contains(dep)`), pero ningun test lo ejerce: con el mutante `if true` (dibuja tambien aristas a tareas que no existen) `roadmap_grafo_imprime_todas_sin_escribir` sigue verde. Caso: tarea con `dependencias: [TASK-999]` inexistente; sin el filtro Mermaid crearia un nodo implicito `T999` sin etiqueta. Falta un caso en el juego de prueba. |

## Alcance

Ficheros del diff que casan: `crates/tc2/src/i18n/catalogo/roadmap.rs`, `crates/tc2/src/roadmap/{generar,mermaid,mod}.rs`, `crates/tc2/tests/roadmap.rs`. Sin `#[wasm_bindgen]`, sin `unsafe`, sin cambios de `Cargo.toml`/`Cargo.lock`: no hay limite JS-WASM ni objetivo `wasm32` que revisar (CLI nativo).

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-122-r1`, rama de la tarea (HEAD 839eabe; el codigo es el de 61817ff), `CARGO_TARGET_DIR` dentro; clon borrado al terminar.
- `cargo fmt --all --check`: ok. `cargo clippy --workspace --all-targets --locked -- -D warnings`: ok.
- Tests (no la suite entera; la peticion trae la verificacion de la autora): `cargo test -p tc2 --test roadmap` 17 pasan, 0 fallan; lib: `grafo_grande_sale_entero_y_se_avisa` y `salida_de_referencia` ok. `salida_de_referencia` compara contra `tests/fixtures/roadmap/referencia.md` sin `TC2_REESCRIBIR`: el ROADMAP publicado no cambia un byte con la extraccion `bloque` = `dibujo` + `demasiado_grande`.
- Comprobado en `roadmap_grafo_imprime_todas_sin_escribir`: refs, worktree principal y `tareas/` iguales antes y despues, sin commit; `--json` da `ok` con `texto=` y `aristas=4`. `roadmap_grafo_sigue_el_orden_de_next`: nodos `lista`/`marcha` en el orden de `listas=`/`en-marcha=`. `roadmap_uso`: `--grafo` con `--escribir` o `--comparar` da uso (codigo 2). Aviso por stderr: `grafo_grande_sale_entero_y_se_avisa` (501 nodos / 500 aristas, salida entera, texto del aviso exacto; sin aviso por debajo del tope).
- No se ejecuto el binario sobre un fixture real adicional: el repo aun usa `tareas/` de la 0.16 (sin rama de estado) y los tests de integracion ya montan remoto y clon reales.
- Mutantes (aplicar, test, restaurar reescribiendo el fichero; `git status` limpio):
  1. `clase: clase(f)` siempre en `grafo()` -> ROJO (`roadmap_grafo_sigue_el_orden_de_next`).
  2. `informe_del_grafo` sin aviso nunca (`if false`) -> ROJO (`grafo_grande_sale_entero_y_se_avisa`).
  3. Sin filtro de dependencias inexistentes (`if true`) -> VERDE (hallazgo 1).

## Revisado sin hallazgos

- `Modo::Grafo` en `orden`: lee con `situacion_en` como `Imprimir`, sin `estado::transaccion` ni commit; `--json` quitado antes en `lib.rs`; combinaciones con otras acciones caen en uso.
- `mermaid::bloque`/`dibujo`/`demasiado_grande`: se conserva el `>=` en aristas y caracteres; comportamiento del bloque por hito idéntico.
- Extracciones `abierta`, `clase`, `ilegible`: misma logica que antes; sin `unwrap`/`panic`/indexado nuevos.
- `Personas::default()` en `grafo()`: no usada por la ruta del grafo.
- Aviso `AVISO_GRAFO_GRANDE` en es y en, con nodos y aristas.

## Regla 4D

Sin hallazgos. Candidatos del peticion comprobados: `abierta`/`clase`/`ilegible` nuevos son extracciones usadas por `grafo_del_hito` y `grafo` (reducen duplicacion, no la crean); `Grafo`/`grafo` son estructura y funcion de dos capas distintas, no copias.

## Lecturas fuera del contexto permitido

- `crates/tc2/src/roadmap/generar.rs` (`Datos::estado`, `abiertas`) y `roadmap/mod.rs` (`orden`, `situacion_en`): para ver el cableado alrededor del diff; sin hallazgos.
- Clon usado con `origin/develop` como base (no hay `develop` local en el clon).

## Estado de los hallazgos (ronda 1)

- 1 (MENOR): aceptado. Ciclo corto (consigna de Carlos 2026-11-29): hueco de cobertura, no defecto; el filtro sigue el mismo criterio que `grafo_del_hito` y el codigo actual es correcto. Se cubre en una tarea de seguimiento de tests.
