# Salida — brainstorm riesgos (ronda 1), TASK-202

## Riesgos, de mayor a menor dano

- **La revision generica desaparece sin ruido** si `plugin-nombre` pasa a `taskcodetwo` sin cambiar S09 del ADR F1-15 (linea 526, `taskcode-plugin:code-quality-reviewer`, en el binario por `include_str!`, tabla.rs:13): los PR sin dominio o con mas de 3 se quedan sin revisora (S14 `no-instalado`, `n=0`, sin modelo). Contencion: S08 y S09 en el mismo commit que el prefijo, y que «0 revisoras con modo completa» haga fallar el job.
- **Migracion de mas:** un reemplazo general de `taskcode-plugin:` cambia tambien S02-S05/S07 (`brainstorm-*`, `task-workflow`), que siguen solo en `taskcode-plugin`: el diseno local se queda sin roles. Contencion: renombrar solo los cinco `*-reviewer`, listando cada aparicion (ADR, docs/ci/revision-ia.md:191, tests de seleccion, revisoras, hallazgos, inyeccion y revision).
- **Revisoras duplicadas en local** con `taskcode-plugin` y `taskcodetwo` habilitados: sin `--plugin`, `de_instalados` (catalogo.rs:244) suma las dos y `casar` (mod.rs:159) no deduplica; `n` cuenta ids (mod.rs:330), con 2 dominios n=4>3 y S09 pone la generica sola. Contencion: deduplicar por nombre prefiriendo `taskcodetwo`, o al menos convertir el aviso `estorba` de recursos.rs:345 en prueba de esta situacion.
- **PR abierto durante el cambio:** ronda 1 con `taskcode-plugin:rust-wasm-reviewer`, ronda 2 con `taskcodetwo:rust-wasm-reviewer`; `repartir` se recupera por fichero (ronda.rs:306) pero el cierre exige `c.revisora == a.revisora` (hallazgos/mod.rs:1697): un abierto grave no se cierra nunca. Contencion: equivalencia `taskcode-plugin:X ≡ taskcodetwo:X` en la ronda anterior, o la regla escrita «tras el cambio, ronda completa».
- **Licencia:** la fuente 0.23.0 lleva LICENSE «Proprietary License — Source Available» (leido) y `plugin/.claude-plugin/plugin.json` de TC2 declara MIT: copiarla publica bajo MIT, de forma irrevocable, un texto que Carlos acaba de hacer privado. Contencion: autorizacion explicita de Carlos en el Resultado, o LICENSE propio en `plugin/skills/*-reviewer/`.
- **Divergencia 0.16.2/0.23:** los yaml de patrones coinciden; la prosa no. Cambia el revisor IA de la 2.0.0 sin medirlo. Contencion: decidir la version y dejar el diff de la prosa en el Resultado.
- **Referencias rotas y skills que se disparan solas:** las SKILL.md 0.23 piden leer `../task-workflow/revision.md` y hablan de `taskctl finish` (rust-wasm-reviewer:12-15); en CI el modelo recibe instrucciones de leer un fichero inexistente; en local, su `description` hara que Claude Code las cargue al implementar en TC2. Contencion: adaptar esas referencias y revisar la `description`.

## Puntos sin retorno

- Publicar en TaskCodeTwo bajo MIT el texto de la 0.23.
- Metricas e historial nuevos con `taskcodetwo:`: las filas escritas (fila.rs:510) no se reescriben; la serie de cada revisora queda partida salvo que se normalice por nombre.

## Descartado a proposito

- Seguridad de preparar: las skills vienen del mismo `tc2-src` fijado del que sale el binario; se elimina `plugin-repo`, que hoy deja leer prompts de cualquier repo. Reduce el riesgo.
- Ejecuciones simultaneas: sin estado compartido nuevo.

## Desacuerdos previstos

- Con arquitectura: el prefijo sale del `name` de plugin.json o va fijo, nunca como entrada configurable.
- Con arquitectura y dominio: el ADR es codigo (`include_str!`).

## Suposiciones no verificadas

- La licencia de la 0.16.2 (b044e75).
- Que el cierre guarda en `c.revisora` el id de quien cierra.
- Que los llamadores (E2E, Topoplanet) no pasan `plugin-*` (el del E2E, comprobado: no).
- Que charliebk/TaskCodeTwo sigue publico con ese dueno (filtro de revision-ia.yml:159).
- Que metricas/acierto.rs agrupa por id completo.
