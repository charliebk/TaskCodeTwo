# Informe de revision — TASK-174 (ronda 1)

- Commit revisado: 41eea7810ebe99f4c1da28836160bb425c6783de
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/tests/prs_abiertos.rs:35 | implementacion |

### IMP-1: ningun test detecta que `base` se lea mal en GitHub o GitLab

Los fixtures de `tests/prs_abiertos.rs` traen siempre `develop` como base (`"base":{"ref":"develop"}` en la linea 35, `"target_branch":"develop"` en la 46) y las dos esperas tambien. El plan decia que esas aserciones comprueban el campo nuevo, pero con esos datos no distinguen leer la base del PR de ponerla a fuego.

Mutantes sobre un clon limpio con `cargo test -p tc2 --test prs_abiertos`: M3 (`base: p.base.nombre` -> `"develop".to_owned()` en `github.rs`) y M4 (`base: m.target_branch` -> `"develop".to_owned()` en `gitlab.rs`) dejan los 4 tests en verde. Con cualquiera, en una plataforma real todo PR pareceria ir contra `develop` y la comprobacion de TASK-174 no serviria; el test de `terminar.rs` usa el doble `Apuntes` y no pasa por los adaptadores.

Correccion: al menos un PR de cada plataforma contra otra base (p. ej. `main`) en el fixture, reflejado en `esperados()`.

## Reproduccion

- Clon limpio en el commit 41eea781 con `CARGO_TARGET_DIR` propio: `--test terminar` 16/16, `--test prs_abiertos` 4/4, `--test release` 6/6, `--lib plataforma::` 39/39; `fmt --check` y `clippy --all-targets --locked -D warnings` limpios.
- Mutantes en `terminar/mod.rs`: M1 quitar el filtro de base (`x.base == base || true`) deja rojo `finish_no_mergea_un_pr_contra_otra_base`; M2 comparacion invertida deja 7 tests rojos. Muertos.
- M3 y M4 sobreviven (IMP-1). Carpeta borrada.

## Revisado sin hallazgos

- `integrar_pr`: sin PR de la rama sigue en `sin_pr`; solo contra otra base da `rechazada motivo=base-distinta` antes de puertas y merge (el test comprueba que no hay modelos, merges ni escritura); con dos PR elige el de la base correcta aunque el otro vaya primero; sin `unwrap` ni `panic` nuevos.
- `release` y el hotfix (base `main`) siguen verdes.
- `target_branch` obligatorio al deserializar: la API real siempre lo trae.
- `BASE_DISTINTA` con `es` y `en` y los parametros que se le pasan.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1 (las aserciones de `prs_abiertos.rs` aparentan comprobar `base` con datos uniformes)

## Lecturas fuera del contexto permitido

ninguna

## Estado de los hallazgos

- IMP-1, corregido en 13efd4da: el PR 3 va contra `main` en los fixtures de GitHub y GitLab (`base_de`) y en `esperados()`; M3 y M4 (base fija `develop` en cada adaptador) quedan muertos.
