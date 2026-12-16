# Salida — brainstorm arquitectura (ronda 1), TASK-202

## Enfoque

Las cinco revisoras se copian tal cual de la 0.23 local a `plugin/skills/<n>-reviewer/SKILL.md`. El prefijo de sus ids pasa a `taskcodetwo:` solo en las revisoras, y en el ADR F1-15 solo cambian las filas S08 y S09: la tabla del binario sale de ese ADR (`seleccion/tabla.rs:13`, `include_str!`). El workflow quita el checkout `plugin` y las cuatro entradas `plugin-*`, y apunta `--plugin` a `tc2-src/plugin`, ya fijado al mismo SHA que el `tc2` compilado.

## Piezas y limites

- `plugin/skills/{angular-vue,code-quality,csharp-autocad-ifc,java-spring,rust-wasm}-reviewer/SKILL.md`: nuevas, copia de `~/.claude/plugins/cache/taskcode-marketplace/taskcode-plugin/0.23.0/skills/`. Comprobado: el bloque yaml de las cinco (rol, patrones, fallback, umbral 3) es identico al de los fixtures de la 0.16.2, la seleccion no cambia; la 0.23 solo cambia la prosa de «Que se revisa». Se usa la 0.23 porque es la unica copia legible.
- ADR F1-15: S08 y S09 (lineas 525-526) pasan a `taskcodetwo:*-reviewer`; si no, `generica-del-plugin` (`seleccion/mod.rs:569-572`) no encuentra la generica. S02-S07 siguen en `taskcode-plugin:` (no se mueven; renombrarlas seria diluvio). Adenda a la decision 4 (lineas 806-811): el plugin sigue fijado por el workflow, ahora al SHA de `tc2-src`.
- `.github/workflows/revision-ia.yml`: fuera `plugin-repo`, `plugin-sha`, `plugin-ruta` y `plugin-nombre` (106-121) y el checkout (173-178); se borran (una entrada muerta es disfraz; el llamador documentado no las pasa). `PLUGIN=${{ github.workspace }}/tc2-src/plugin` (360); `PLUGIN_NOMBRE` con `jq -r .name tc2-src/plugin/.claude-plugin/plugin.json` (361), una sola fuente. Comentarios de las lineas 13 y 449.
- Fixtures `crates/tc2/tests/fixtures/revisoras/skills/*`: se eliminan y los tests apuntan a `plugin/skills` (4D, duplicacion): `seleccion/mod.rs:661-698`, `tests/revisoras.rs:22`, `tests/hallazgos.rs`.
- Ids `taskcode-plugin:*-reviewer` a renombrar (solo revisoras): `seleccion/mod.rs` (tests, 685-798), `hallazgos/prompt.rs:150,174`, `tests/revisoras.rs`, `tests/hallazgos.rs`, `docs/ci/revision-ia.md:191,213`; sin revisar: `metricas/acierto.rs`, `metricas/fila.rs`.
- `xtask/src/workflows.rs`: el lint no nombra `plugin-*`; solo el comentario de la linea 737.

## Orden de construccion

1. Copiar las cinco skills y pasar `claude plugin validate plugin`.
2. S08/S09 y la adenda en el ADR F1-15, y a la vez tests y fixtures a `plugin/skills` con `taskcodetwo:` (mismo commit: la tabla sale del ADR).
3. Workflow: quitar entradas y checkout, `PLUGIN` en `tc2-src/plugin`, nombre por `jq`; tabla de `docs/ci/revision-ia.md` y comentario del lint.
4. Fijar el llamador del E2E al SHA nuevo y citar el run de `preparar`.

## Alternativa descartada

- Mantener `plugin-nombre=taskcode-plugin` apuntando a `tc2-src/plugin`: incumple el criterio 3 y el id mentiria sobre el origen.
- Skills en el binario con `include_str!` o fuera de `plugin/skills`: `--plugin` lee `<carpeta>/skills` (`catalogo::de_carpeta`) y la persona decidio el plugin.

## Desacuerdos previstos

- Con riesgos: las cinco skills visibles para quien instale `taskcodetwo` y coexistiendo con las de `taskcode-plugin`; se aceptan (criterio 1); S08/S09 nombran un solo prefijo.
- Con riesgos: borrar las entradas `plugin-*` y no dejarlas sin uso.
- Con testing: una sola fuente en `plugin/skills`, sin fixtures congelados.

## Suposiciones no verificadas

- Persona: copiar tal cual o adaptar (la 0.23 enlaza `../task-workflow/revision.md` y habla de `taskctl review`/`finish`; el enlace quedaria colgando y el texto entra en el prompt de CI).
- Persona: licencia y origen (contenido de `taskcode-labs/TaskCode`, privado, en TaskCodeTwo MIT) y version (0.23 o la 0.16.2 del ADR).
- Usos de `taskcode-plugin` en `metricas/acierto.rs`, `metricas/fila.rs`, `recursos.rs` y `plan/operacion.rs`: leer antes de renombrar.
- Que el lint no exija un numero fijo de checkouts en `preparar`.
- Que el SHA de `tc2-src` sea siempre el del propio reutilizable.
