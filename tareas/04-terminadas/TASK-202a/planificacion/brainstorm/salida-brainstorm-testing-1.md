# Salida — brainstorm testing (ronda 1), TASK-202

## Comprobabilidad del enfoque

Hoy no: si `$skill` no existe, el paso «Seleccion y prompts» (revision-ia.yml:451-455) compone el prompt sin SKILL.md y sin avisar, y si las revisoras no estan instaladas `quitar-no-instalado` deja `n=0` y preparar sale en verde. Que preparar pase no demuestra nada; hace falta una senal visible desde fuera.

## Pruebas que hacen falta

- Cada id de las filas S08/S09 del ADR (`tabla::seleccion`, embebida con include_str) tiene su `plugin/skills/<n>/SKILL.md`, el `name` del frontmatter coincide con `<n>`, lleva `rol: revisor` y `patrones_archivo`, y el prefijo es `huella::NOMBRE` ("taskcodetwo"); contra el repo real. Rojo si se renombra una carpeta, se cambia el prefijo del ADR o se borra el bloque yaml.
- Cada SKILL.md tiene la seccion «Que se revisa» no vacia. Rojo si se vacia o se borra la de una sola skill.
- `tc2 revisoras --plugin taskcodetwo=<repo>/plugin` con rutas .rs+.vue elige `taskcodetwo:rust-wasm-reviewer` y `taskcodetwo:angular-vue-reviewer` (con README.md, la generica), sin `no-instalado:`, y la `skill` de detalle.json existe bajo plugin/skills; binario real, como tests/revisoras.rs. Rojo si se quita una carpeta o se vuelve a pasar `taskcode-plugin=`.
- xtask: revision-ia.yml no declara `plugin-repo`/`plugin-sha`/`plugin-ruta`, ningun checkout tiene `repository` distinto de charliebk/TaskCodeTwo, y el PLUGIN del paso apunta a `tc2-src/plugin`; mutacion en `cada_mutacion_del_revisor_da_su_error`. Rojo si vuelve el checkout `path: plugin` o `repository: ${{ inputs.plugin-repo }}`.
- E2E una vez (suscripcion): PR con un .rs en el repo E2E, ronda completa; del artefacto `revision-ia-prompts` (`gh run download`), `resumen.txt` trae `revisoras=taskcodetwo:...` sin `avisos=no-instalado` y cada `prompts/<i>.md` contiene «Tu SKILL.md, de la rama base» y «Que se revisa». «preparar en verde» no basta.
- Opcional, si se cierra el fallback silencioso: un paso que falle en modo completa si una revisora del plugin no tiene SKILL.md, probado con run_del_paso+bash.

## Lo que se rompe de lo existente

- seleccion/mod.rs (unas 30 apariciones de `taskcode-plugin:`), tests/revisoras.rs (13), fixtures/seleccion-taskcodetwo/tabla.md (10), seleccion.rs `diez_tareas_de_taskcodetwo`, hallazgos/prompt.rs:150-174: cambian de prefijo; legitimo solo si el ADR F1-15 cambia S08/S09 en el mismo commit, por sustitucion literal, sin relajar asserts.
- `el_workflow_del_revisor_pasa_el_lint` / `cada_mutacion_del_revisor_da_su_error`: se quitan checkout y entradas; ningun caso actual cubre `plugin-*`.
- `llamador_de_revision_ia_hereda_solo_hacia_revision_ia` lee el yaml de docs/ci/revision-ia.md: si la guia cambia, lo vuelve a leer.
- recursos.rs `PLUGIN_016 = "taskcode-plugin"` NO cambia (plugin de la 0.16).

## No cubierto a proposito

- Que el contenido de las skills revise bien (dominio).
- `claude plugin validate plugin` en CI (exige el CLI): a mano, citado en el Resultado.
- Ronda incremental en E2E: la cierra TASK-196b.

## Coste de mantenimiento

fixtures/revisoras/skills duplicaria las skills reales: que los tests de seleccion lean plugin/ y borrar la fixture. El prefijo vive en el ADR, plugin.json y el `--plugin` del workflow: el primer test lo ata a `huella::NOMBRE`.

## Desacuerdos previstos

- Con arquitectura: cambiar el prefijo solo de S08/S09; S02-S07 (brainstorm-*, task-workflow) siguen siendo de la 0.16 y no estan en plugin/.
- Con arquitectura/riesgos: el fallback silencioso hace que preparar en verde no sea evidencia; fallar en cerrado o al menos la asercion E2E.
- No aceptar «preparar en verde» como evidencia unica.

## Suposiciones no verificadas

- Que inventario resuelve `--plugin n=ruta` como `ruta/skills/<x>/SKILL.md` con id `n:x` (inventario.rs:486-510, `skills_de`).
- Que las SKILL.md de la 0.16.2 tienen «Que se revisa» (la fixture no la tiene).
- Que el llamador del repo E2E no pasa `plugin-*` (comprobado por quien orquesta: no los pasa).
- Que `tabla.md` dorada se regenera como dice seleccion.rs:14.
