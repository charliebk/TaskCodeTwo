# Informe de revision — TASK-202a (ronda 1)

- Commit revisado: ad8bcf96147a2b97c78be30e3c20d034fd7826ce
- Revisor: code-quality-reviewer
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | .gitattributes; plugin/skills/*-reviewer/SKILL.md | implementacion |
| MEN-2 | MENOR | corregido | plugin/skills/*-reviewer/SKILL.md (ref. duplicacion.md) | implementacion |
| MEN-3 | MENOR | corregido | plugin/skills/*-reviewer/SKILL.md (lo que traen las instrucciones) | implementacion |
| MEN-4 | MENOR | corregido | plugin/skills/*-reviewer/SKILL.md (redaccion repetida) | implementacion |
| MEN-5 | MENOR | aceptado | plugin/skills/*-reviewer/SKILL.md vs hallazgos/prompt.rs:74 | especificacion |
| MEN-6 | MENOR | aceptado | docs/ci/revision-ia.md:191 | plan |
| MEN-7 | MENOR | aceptado | crates/tc2/src/metricas/fila.rs:510,550 | implementacion |

- IMP-1: en un clon nuevo con `core.autocrlf=true` los SKILL.md salen con CRLF y `las_revisoras_del_adr_estan_en_el_plugin` falla (`taskcodetwo:angular-vue-reviewer: name`, plugin.rs:117); con LF pasa 3/3. `.gitattributes` no fija LF para `plugin/skills/**`. `git ls-files --eol`: `i/lf w/crlf`.
- MEN-2: queda «los patrones de duplicacion, en duplicacion.md», fichero que no existe en el plugin ni en la CI (`grep -rn duplicacion.md plugin/skills`: 5).
- MEN-3: el texto atribuye a «las instrucciones de la peticion» (`tc2 hallazgos instrucciones`, hallazgos/mod.rs:1178) cosas que no traen (Lo que lees, Contexto permitido, puerta, plantilla con `- Revisor:`); la lista de lo comun omite la puerta y la suite una vez por ronda. Ningun criterio ni severidad cambia.
- MEN-4: prosa repetida («...que piden las instrucciones de la peticion (...), como dicen las instrucciones de la peticion»).
- MEN-5: las skills mandan clonar y ejecutar la suite; el prompt de CI dice que no hay herramientas. Viene de la 0.23 y de la decision de no tocar criterios.
- MEN-6: la tabla de entradas aun lista `plugin-repo`/`plugin-sha`; lo sustituye TASK-202b.
- MEN-7: ejemplo y test de metricas con `taskcode-plugin:code-quality-reviewer`; dato historico, no afecta a la seleccion.

Reproduccion: clon fresco de la rama, `CARGO_TARGET_DIR` propio, `cargo test -p tc2 --locked --test plugin`: 1 de 3 en rojo; tras `sed -i 's/\r$//'` en los cinco SKILL.md, 3 de 3. Criterios, severidades, ejemplos 4D y bloque yaml identicos a la 0.23 (`diff --strip-trailing-cr`, md5 del bloque). LICENSE en las cinco, identicos a la propietaria de la 0.23. `claude plugin validate plugin`: pasa.

## Regla 4D

- Duplicacion: cumple (copia deliberada por decision de la persona)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el test discrimina: fallo en el clon)

## Lecturas fuera del contexto permitido

- cache del plugin 0.23.0 (las cinco skills y LICENSE): fuente de la comparacion.
- crates/tc2/src/hallazgos/mod.rs, hallazgos/prompt.rs, tests/plugin.rs: que traen las instrucciones y por que falla el test.
- .gitattributes y plugin/.claude-plugin/plugin.json.
