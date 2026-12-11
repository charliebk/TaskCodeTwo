# Informe de revision — TASK-064a (ronda 1)

- Commit revisado: afbe8be2c8c25b6382539569efe28fb5e2f39e43
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, independiente)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:49 | especificacion |
| IMP-2 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:67 | implementacion |
| IMP-3 | IMPORTANTE | corregido | crates/tc2/src/migrar/formato2.rs:240 | implementacion |
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar/formato2.rs:77 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar/formato2.rs:94 | implementacion |
| MEN-3 | MENOR | corregido | crates/tc2/src/migrar.rs:322 | implementacion |

**IMP-1: una archivada sin `## Descartada` da un `tarea.md` que `tarea::leer` rechaza, y el plan lleva su hash igualmente.**
- `motivo: null` con `estado: descartada` da «motivo: obligatorio con estado: descartada». Reproducido con 4 cuerpos.
- El criterio 1 (que lo lea `tarea::leer`) y el 2 («o null») se contradicen.
- El test afirma `motivo: null` y no relee el resultado.
- Si la parte b escribiera ese fichero, la rama de estado quedaria con una tarea que la 2.0 no carga.

**IMP-2: `formato2::sin_comillas` es copia literal de `importar/fichero.rs:251`.** Arreglo: una sola version `pub(crate)` que usen las dos.

**IMP-3: hay mutantes de la conversion que sobreviven** (sobre 29 validos):
- `asignado_a: None` en `desde_v1`: el test no lo comprueba;
- `tokens_revision: None`: el fixture lo trae a null;
- el motivo fuera del hash en `movimientos`.

El codigo actual si conserva esos campos: en el corpus real de 200 tareas no hay ninguna diferencia. Es una carencia de la red de seguridad, no un fallo de comportamiento.

**MEN-1: `escalar` tipa despues de quitar las comillas.** `"true"` pasa a booleano y `config::leer` lo rechaza. Un comentario al final de la linea (`# nota`) acaba dentro del valor. En los dos casos el error es claro.

**MEN-2: `formato2::config` usa `serde_saphyr::from_str` sin `crate::yaml::opciones()`,** la politica comun que siguen `adopcion.rs` y el resto del crate (alias y anclas como error).

**MEN-3: `config_invalida` e `inventario_invalido` son casi iguales** (88 %). Se unifican con el motivo y el texto como parametros.

## Regla 4D

- Duplicacion: IMP-2, MEN-3
- Desviacion: MEN-2
- Diluvio: cumple
- Disfraz: IMP-1, IMP-3

## Lecturas fuera del contexto permitido

- `config/claves.rs`, `yaml.rs`, `migrar/adopcion.rs`, `importar/fichero.rs`, `seleccion/tabla.rs` y `tarea/modelo.rs`.
- Las 200 `tareas/**/tarea.md` y `.taskcode/config.yml`, como corpus real.
- `revision.md` y el `SKILL.md` del revisor.

## Reproduccion

En un clon propio (afbe8be2), con su propio `CARGO_TARGET_DIR`, ya borrado:
- build, fmt y clippy limpios;
- `--lib migrar`: 8 de 8;
- `--test actualizar_proyecto`: 9 de 9;
- `--lib` entera: 717 pasados y 2 ignorados.

Pruebas sobre datos reales:
- las 200 tareas reales del repo se convierten, se releen como formato 2 y el cuerpo queda byte a byte, sin ninguna diferencia;
- la config real del repo da una config de la 2.0 valida.

Mutantes: 30 aplicados a mano; 1 no compila. De los 29 validos mueren 25 y sobreviven 4: M12 (`u64` por `i64`, equivalente) y M18, M25 y M28, que son los de IMP-3.

## Estado de los hallazgos

Todos corregidos en 0fabe9a9:
- IMP-1: decision de Carlos, la precondicion bloquea. Una archivada sin `## Descartada` da `precondicion decision=bloquea motivo=sin-motivo` y no lleva hash. Ademas, una tarea solo lleva hash si `tarea::leer` relee la convertida (si no, `no-convertible`). Lo prueban el test unitario (relee y falla) y la integracion (TASK-004).
- IMP-2: `formato2` usa `importar::fichero::sin_comillas`, ahora `pub(crate)`.
- IMP-3: se comprueba `asignado_a` igual al de la tarea de la 0.16 y `tokens_revision: 30`. Y el motivo entra en el hash: sin el, TASK-003 no se relee y el test falla.
- MEN-1: un valor entre comillas es texto; ` #` sin comillas corta un comentario; `0123` es texto.
- MEN-2: `from_str_with_options(.., crate::yaml::opciones())`, con un test de alias.
- MEN-3: `declarado_invalido(motivo, texto, error)`.

Mutantes de las correcciones: 9 de 9 muertos.
