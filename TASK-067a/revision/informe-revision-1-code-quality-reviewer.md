# Informe de revision — TASK-067a (ronda 1)

- Commit revisado: 149a037c588bde981ae83d755bb16554e5e5ccb7
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| M1 | MENOR | aceptado | crates/tc2/tests/seguridad.rs | implementacion |
| M2 | MENOR | aceptado (verificado con red por la implementacion) | crates/tc2/tests/agente_git/equipo.rs | implementacion |
| M3 | MENOR | aceptado | crates/tc2/tests/actualizar_proyecto.rs | implementacion |
| M4 | MENOR | aceptado | crates/tc2/src/git/estado.rs (tests_stdin) | implementacion |

**M1.** `seguridad.rs` escribe a mano un YAML con el esqueleto de `verificacion.perfiles` de `comun::verificacion::config_con`, que no admite `huella_local`, `derivados` ni `modo_flujo`; si cambia el esquema de `perfiles` hay que tocar dos sitios. `Caso::sobre` repite las rutas `datos` y `testigo` de `Caso::nuevo`.

**M2.** Sin el `sleep 2` del hook, la carrera del E2E de equipo depende del tiempo natural y podria volverse intermitente; no reproducido (red).

**M3.** `reanuda_con_head_en_formato_2` hace fallar el paso posterior al montaje con `.git/info/exclude` de solo lectura; como root en Linux el permiso no impide escribir.

**M4.** El git falso de `tests_stdin` fija el subcomando en el septimo argumento en 3 sitios; se rompe en silencio con otro `-c` global (mismo hallazgo que R1-1 de la otra revisora).

## Reproduccion

`actualizar_proyecto` 25, `inyeccion` 4, `seguridad` 3 (63 s), `verificar` 16 y 1 ignorado. Mutacion A (`verificar` lanza con `Nunca`): rojo en 3 tests de `verificar.rs`; `seguridad.rs` verde (solo ejerce `Cambiado`, coherente). Mutacion B (sin `SIN_HOOKS` en `Push`, `Fetch` y `Worktree`): rojo en SEG-05. Traslados literales; el barrido no pasa en vacio (controles positivos y `Some(0)` en cada orden); formato de `GIT_TRACE` comprobado.

## Regla 4D

- Duplicacion: M1 (residuo, no IMPORTANTE)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (observacion: `seguridad.rs` no ejerce `Nunca`, cubierto por `verificar.rs`)

## Lecturas fuera del contexto permitido

`tests/equipo.rs` (ssh que registra en el equipo local) y `src/verificacion/ejecutar.rs` (para la mutacion A).
