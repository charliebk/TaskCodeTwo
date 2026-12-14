# Informe de revision — TASK-196a (ronda 1)

- Commit revisado: 7feaf4749d0b149617c5dcda81aab14d57d0d6a8
- Revisor: rust-wasm-reviewer (agente independiente)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | xtask/src/workflows.rs:~499-515 (`sin_api_de_pago`) | implementacion |
| MEN-2 | MENOR | corregido | xtask/src/workflows.rs:~2836-2860 (`la_api_de_pago_no_vuelve_al_revisor`) | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/tests/lote.rs:~111-130 y ~593-610 | implementacion |

**MEN-1. El lint se esquiva con formas que el comentario dice cubrir («en cualquier forma»).** Estas lineas pasan `sin_api_de_pago`:

- `"ANTHROPIC_API_KEY": abc`
- `env: { ANTHROPIC_API_KEY: abc }`
- `export ANTHROPIC_API_KEY=sk-ant-x`
- `ANTHROPIC_API_KEY=... claude -p`
- `- ANTHROPIC_API_KEY: abc`
- `ANTHROPIC_AUTH_TOKEN` y `ANTHROPIC_BASE_URL`

Sobre el workflow real, `lint_revision` da `[]` con `"ANTHROPIC_API_KEY": ...`, `ANTHROPIC_AUTH_TOKEN: ...` o `ANTHROPIC_BASE_URL: ...` en el `env:` de `consultar`, y tambien con `export ANTHROPIC_API_KEY=...` en lugar del `unset`. El impacto es bajo: el lint protege de una regresion accidental, y el job ya hace `unset ANTHROPIC_API_KEY` antes de llamar al CLI.

**MEN-2. Dos de las tres clausulas del lint no tienen un test que las aisle.** Mutaciones sobre `sin_api_de_pago` (`cargo test -p xtask --locked workflows`):

| Mutacion | Resultado |
|---|---|
| M1: quitar `secrets.anthropic_api_key` | verde |
| M2: quitar `starts_with("anthropic_api_key:")` | verde |
| M3: quitar `api.anthropic.com` | rojo |
| M4: quitar el `extend` | rojo |
| M5: quitar el salto de comentarios | verde |
| M6: `to_ascii_lowercase` en lugar de `normalizar` | verde |

**MEN-3. El guard de `leer_revision` del doble es codigo muerto en el test.** En este escenario solo se llama a `estado_puertas`; quitar cualquiera de los dos guards por separado sobrevive. En produccion:

- `revision/mod.rs:341` (`revisor`): rojo.
- `revision/mod.rs:342` (`origen`): verde.
- `terminar/mod.rs:277`: verde.

La autorrevision afirma «rojo» para el origen, y eso solo es cierto para la linea 341. Control: con `publica = 99_001`, el test integra y sale rojo.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-2, MEN-3

## Lecturas fuera del contexto permitido

- `.github/workflows/revision-ia.yml` (paso `consultar`).
- `crates/tc2/src/revision/mod.rs`, `terminar/mod.rs` y `plataforma/puertas.rs`, para elegir los puntos de mutacion.
- `docs/ci/revision-ia.md` (grep).
