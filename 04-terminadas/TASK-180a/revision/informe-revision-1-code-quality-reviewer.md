# Informe de revision — TASK-180a (ronda 1)

- Commit revisado: 28aa5f5552f0c34327fc314f84f31ef2c268d8ca
- Revisor: code-quality-reviewer (agente general-purpose, sonnet)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | xtask/src/workflows.rs:3241 | implementacion |
| IMP-2 | IMPORTANTE | corregido | xtask/src/workflows.rs:618 | implementacion |
| IMP-3 | IMPORTANTE | aceptado | .github/workflows/carril.yml:1 | plan |
| MEN-1 | MENOR | corregido | .github/workflows/carril.yml:227 | implementacion |
| MEN-2 | MENOR | corregido | .github/workflows/carril.yml:194 | implementacion |
| MEN-3 | MENOR | aceptado | .github/workflows/carril.yml:146 | implementacion |

### IMP-1 — La propiedad «falla cerrado» no tiene ningun test que la proteja

`el_workflow_del_carril_pasa_el_lint` solo mira la estructura. Los mutantes M1 (`conclusion=failure` -> `success`), M2 (`&&` -> `||` en la decision de `publicar`) y M3 (quitar `if: always()`) sobreviven. Correccion: ejecutar los `run:` con `gh` y `tc2` de pega, o al menos asertar `if: always()` y la comprobacion `RESULTADO = success && CONCLUSION = success`.

### IMP-2 — El lint del perfil `carril` no prohibe `needs.*`/`steps.*` dentro de `run`

`lint_con` solo veta `github.event.`, `inputs.` y similares en `run`. El mutante M10 mete `needs.calcular.outputs.resumen` (datos del PR) en el `run` de `publicar` y el lint lo deja pasar: inyeccion de scripts sin red de regresion. Correccion: vetar `needs.` y `steps.` en `run` cuando `sin_head`.

### IMP-3 — Ningun llamador publica el check en TaskCodeTwo, y su base es de formato 0.16

Solo se entrega el reutilizable `workflow_call`; ningun workflow del repo lo llama y el `.taskcode/config.yml` de este repo es de la 0.16 (el check saldria siempre en rojo hasta migrarlo). Hay que decidir y anotar si el llamador y la migracion son de esta tarea, de 180b o de otra.

### MEN-1 — Delimitador fijo en el heredoc de `GITHUB_OUTPUT`

`resumen<<FIN_CARRIL` con texto del PR; hoy lo protege que `tc2` sanea los saltos de linea. Practica recomendada: delimitador aleatorio.

### MEN-2 — Una tarea no leida da verde con el carril por rutas

Si la rama nombra `task-NNN` y la tarea no se lee (rama de estado sin traer, tarea inexistente), sale `ok` con aviso y el check en verde con el carril por rutas: un fallo transitorio bajaria en silencio el carril. Reproducido con `fix/task-999-a`.

### MEN-3 — Cuarta copia de la resolucion de la version del reutilizable

El paso «Version de tc2» repite el de `revision-ia.yml` y `verificacion.yml` cambiando solo la ruta del `startswith`. Extraer a una accion compuesta, o documentarlo como duplicacion aceptada.

## Reproducciones y verificaciones

- `cargo test -p xtask el_workflow_del_carril` 1 passed; `comprobar-repo.sh` sin fallos; `tc2` del clon compilado.
- Script de «Carril efectivo» ejecutado en bash contra repos locales: base 0.16 -> rojo con el diagnostico; base de `tc2 init` con `src/a.rs` -> `carril: fix` en verde; rama `fix/task-001-$(touch /tmp/pwn)";x` sin inyeccion (`RAMA` solo por `env:`); ruta con saltos y `FIN_CARRIL` saneada por `tc2`; `head-sha` o base inexistentes -> `calcular` en `failure`.
- Script de «Publicar» con `gh` de pega: solo success/success da verde; `calcular` en failure, skipped o cancelled da «carril: incompleto»; `head-sha` no hexadecimal no llama a `gh`.
- Mutantes del lint: muertos los de `inputs.` en `run`, checkout del head, checkout o escritura extra, `git checkout` y `pull_request` en `on`; vivos M1, M2, M3 y M10.

## Regla 4D

- Duplicacion: MEN-3. El lado Rust extrae `rutas_de` y `tarea_de_estado`; los candidatos `uso`/`orden`/`args` son el patron de cada orden.
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1 (el test del lint pasa con la logica de rojo o verde invertida)

## Lecturas fuera del contexto permitido

- `xtask/src/workflows.rs` (el lint pedido), `crates/tc2/src/carril.rs` (grep de `rutas_carril`), `ci.yml`, `verificacion.yml` y `revision-ia.yml` (grep, para IMP-3 y MEN-3), y la salida de `tc2 init` y `tc2 ayuda` en un repo de prueba.

## Estado de los hallazgos

- IMP-1, corregido en dc6e2912 y f92569db: test `el_check_carril_falla_cerrado`, que ejecuta con bash «Carril efectivo» (con `git` y `tc2` de pega) y «Publicar» (con `gh` de pega) y comprueba `if: always()`. M1, M2, M3 y M10 quedan muertos.
- IMP-2, corregido en dc6e2912: el perfil con `sin_head` veta `inputs.`, `needs.` y `steps.` en `run`; el test del lint lo comprueba con M10.
- IMP-3, aceptado por decision de Carlos (2026-12-09). El criterio se cumple con el reutilizable que llaman los proyectos (la guia trae el llamador). En TaskCodeTwo nadie exige `carril` hoy (`develop` sin rulesets) y su config es de la 0.16. El llamador de este repo va con la migracion de su config a la 2.0. Anotado en el Resultado y en TASK-180b.
- MEN-1, corregido en f92569db: delimitador `FIN_<16 hex de /dev/urandom>`.
- MEN-2, corregido en f92569db: si la rama nombra `task-NNN` y sale `tarea-no-leida`, el check sale en rojo («carril: sin la tarea»). Lo prueba `el_check_carril_falla_cerrado`, y el mutante M11 queda muerto.
- MEN-3, aceptado: GitHub no deja compartir un paso entre reutilizables sin una accion compuesta, que el lint de lista blanca no admite (solo `checkout` y `upload-artifact`). Queda como duplicacion conocida de tres workflows.
