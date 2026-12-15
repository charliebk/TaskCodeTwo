# Informe de revision — TASK-193a (ronda 1)

- Commit revisado: b420b4c9518fb1cb8e5caa88b4f5d5bbcdfed103
- Revisor: code-quality-reviewer (agente independiente)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | tareas/00-planificadas/TASK-193b/tarea.md (criterios) y .claude-plugin/marketplace.json | especificacion |
| MEN-2 | MENOR | corregido | .claude-plugin/marketplace.json y crates/tc2/tests/plugin.rs | plan |
| MEN-3 | MENOR | corregido | tareas/03-en-revision/TASK-193a/tarea.md (criterios 2 y 3) | especificacion |
| MEN-4 | MENOR | aceptado | plugin/.claude-plugin/plugin.json | implementacion |
| MEN-5 | MENOR | aceptado | .github/scripts/probar-lanzador.sh:74-80 | implementacion |

**IMP-1.** El razonamiento del tag `plugin-v` frente a `v*` se sostiene:

- el `cli.lock` lleva los sha256 de los builds del propio `v*`, asi que ese tag no puede contenerlo;
- `plugin-v*` no casa con `tags: ["v*"]`;
- `./plugin` serviria la punta de `develop`.

El hueco esta en la TASK-193b, que no pide:

- crear y empujar `plugin-v<version>` sobre el commit que ya lleva `plugin/cli.lock`;
- subir a esa version `plugin.json`, `marketplace.json` y el workspace;
- comprobar con `git ls-remote` que el tag existe.

Sin esos pasos, su criterio 3 no puede pasar. Reproducido: `gh api .../git/refs/tags` da 404, asi que hoy no existe ningun tag.

**MEN-2.** El test ata el `ref` a la version del workspace. Cuando `develop` suba la version, el marketplace apuntara a un tag que aun no existe. Hay que dejar escrito el orden: `v*`, el lock por PR, `plugin-v*` y, solo despues, subir la version de `develop`.

**MEN-3.** Los criterios 2 y 3 ya no describen lo hecho: `xtask`, «`cli.lock` opcional» y el «ver Resultado» sin seccion Resultado.

**MEN-4.** `claude plugin validate plugin` da el aviso `ICON_MISSING`. Es informativo: la validacion pasa.

**MEN-5.** `plugin_de` solo comprueba que existe `plugin.json` y el +x de `bin/tc2`; no valida el JSON ni `skills/`. Es aceptable, porque lo valida `claude plugin validate`.

Reproducciones:

- `claude plugin validate .` pasa.
- `cargo test --test plugin`: 2/2.
- Mutaciones de `ref` a `develop` y del `name`: rojo.
- `plugin_de` aislada, 4 casos: forma real OK; sin `.claude-plugin`, rojo; un lock previo se sobrescribe; sin `#!`, rojo con +x.
- El run 49430111783 pasa, con `lanzador-ensayo` en las 3 plataformas.
- `recursos.rs:25` y `desinstalar/maquina.rs:448` usan `huella::NOMBRE` antes de `@`; el nombre del marketplace no lo usa el CLI.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/plugin.rs`.
- `release.yml` (filtro de tags y `lanzador-ensayo`).
- `recursos.rs` y `desinstalar/maquina.rs`.
- `tareas/00-planificadas/TASK-193b/tarea.md`.
- Los tags remotos y el run, con `gh` en solo lectura.
