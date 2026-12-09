# Informe de revision — TASK-180a (ronda 1)

- Commit revisado: 28aa5f5552f0c34327fc314f84f31ef2c268d8ca
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | aceptado | .github/workflows/carril-llamador.yml:1 | plan |
| MEN-1 | MENOR | corregido | crates/tc2/tests/carril.rs:136 | implementacion |
| MEN-2 | MENOR | corregido | xtask/src/workflows.rs:3292 | plan |
| MEN-3 | MENOR | aceptado | crates/tc2/src/seleccion/carril.rs:58 | implementacion |
| MEN-4 | MENOR | corregido | .github/workflows/carril.yml:45 | implementacion |

### IMP-1 — Ningun workflow del repo publica el check (criterio C1)

`carril.yml` es solo `workflow_call` y ningun workflow lo llama: los PR de TaskCodeTwo siguen sin `carril`. Correccion: anadir el llamador `pull_request_target` de `docs/ci/carril.md` con un perfil de lint como `LLAMADOR_REVISION`, o decir de forma explicita que C1 es solo el reutilizable.

### MEN-1 — Mutante vivo en los argumentos de `tc2 carril`

`if !crate::tarea::id_valido(&v)` -> `if false` deja los tres tests en verde: ningun test cubre los usos (`--tarea` invalido, argumento desconocido, `sin-rutas`, `--rutas` repetido).

### MEN-2 — La logica del workflow solo tiene lint, sin pruebas de comportamiento

De 10 mutantes sobre `carril.yml` sobreviven 8: quitar `if: always()`, `&&` -> `||` en la condicion de verde, `conclusion=success` en la rama de fallo, quitar `-z`, `--literal-pathspecs`, `--nul` o `fetch-depth: 0`, y sacar tc2 del repo del PR.

### MEN-3 — Duplicacion del parseo de argumentos

`carril::args` repite el trozo `--rutas`/`--nul`/`--tarea` de `seleccion::orden::args`. Es corto y los demas argumentos de `revisoras` no se comparten.

### MEN-4 — La politica sale siempre de `origin/develop`

`config::BASE` es `origin/develop`; el input `base` dice «de la que sale la politica de carriles». La descripcion y la guia deberian decirlo.

## Reproduccion

- Clon con `CARGO_TARGET_DIR` propio: `--test carril` 3/3, `--test revisoras` 10/10, `--test plataforma carril_verde` y `xtask el_workflow_del_carril` en verde; `fmt --check` y `clippy -p tc2 -p xtask --all-targets --locked -D warnings` limpios.
- 12 mutantes en `carril.rs`: 11 muertos, 1 vivo (MEN-1). `carril_verde_de_actions_no_deja_esperando` ejerce codigo que ya existia: vale como contrato de C2.
- Carpeta borrada.

## Revisado sin hallazgos

- Fallo cerrado con politica invalida y con ruta `..`; sin `unwrap` ni `panic` en produccion; la extraccion de `rutas_de` y `tarea_de_estado` conserva `revisoras`; `efectivo` es el maximo y sin nada da funcionalidad; i18n con es y en; `head-sha` validado; `publicar` sin checkout y solo `checks: write`.

## Regla 4D

- Duplicacion: MEN-3 (los `uso`/`orden`/`paso`/`Entorno` son el patron de cada orden)
- Desviacion: IMP-1
- Diluvio: cumple
- Disfraz: cumple en `carril.rs` salvo el hueco de MEN-1

## Lecturas fuera del contexto permitido

- `crates/tc2/src/carril.rs`, `config/mod.rs`, `plataforma/puertas.rs`, `seleccion/orden.rs`, `.github/workflows/carril.yml`, `ci.yml` y `docs/ci/carril.md`: semantica, fallo cerrado, MEN-3, MEN-4 e IMP-1.

## Estado de los hallazgos

- IMP-1, aceptado por decision de Carlos (2026-12-09). El mismo motivo que IMP-3 de code-quality-reviewer: el criterio se cumple con el reutilizable que llaman los proyectos. TaskCodeTwo no exige `carril` (sin rulesets) y su config es de la 0.16. El llamador de este repo va con su migracion a la 2.0, anotado en el Resultado y en TASK-180b.
- MEN-1, corregido en 3e879095 (test `usos_de_carril`): el mutante de `id_valido` queda muerto.
- MEN-2, corregido en dc6e2912 y f92569db: el test `el_check_carril_falla_cerrado` ejecuta los `run:` y mata los mutantes de `if: always()`, `&&`/`||` y `conclusion=success`. Los de las opciones de `git diff` y de `fetch-depth` siguen sin test: cambian como se listan las rutas y solo se ven contra un repo real.
- MEN-3, aceptado: son tres opciones de una linea cada una; un parseo comun ataria `carril` a los argumentos de `revisoras`.
- MEN-4, corregido en 3e879095: la descripcion del input `base`, la guia y el doc del modulo dicen que la politica es siempre la de `origin/develop`.
