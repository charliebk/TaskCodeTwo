# Informe de revision — TASK-064a (ronda 1)

- Commit revisado: afbe8be2c8c25b6382539569efe28fb5e2f39e43
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, independiente)
- Veredicto: aprobada con correcciones

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | corregido | crates/tc2/src/migrar.rs:249 | implementacion |
| MEN-2 | MENOR | corregido | crates/tc2/src/migrar.rs:326 | implementacion |
| MEN-3 | MENOR | aceptado | crates/tc2/src/migrar.rs:405 | implementacion |

**MEN-1: ninguna prueba exige que el motivo entre en el hash de una tarea descartada.** El mutante `formato2::tarea(v1, p.cuerpo, estado, None)` sobrevive: lib y la integracion siguen en verde. El hash de una archivada dejaria de describir el `tarea.md` que se escribe, que lleva `motivo`. Arreglo: comparar el hash de TASK-003 (con motivo) con el de otra descartada con otro motivo o con `a-pedir`.

**MEN-2: `config_invalida` e `inventario_invalido` se parecen en un 88 %** (aviso de taskctl). Es duplicacion de forma, no de decision: cada una expresa su propio contrato (`error motivo=config` y `error motivo=inventario`) y se prueba aparte. Se puede dejar o unificar en `invalido(motivo, texto, error)` en 3 lineas.

**MEN-3: con la config ya en formato 2, un `--config` invalido se ignora sin aviso.** `planificar` sale por `ya_migrado` antes de convertir lo declarado. Cumple C4, pero no avisa del fichero roto. Un fichero que no existe si da error, porque `orden` lo lee antes. NO VERIFICADO por ejecucion: deducido del codigo.

Comprobado sin hallazgos:
- `Tarea::desde_v1` cubre todos los campos de `TareaV1`, con el cuerpo byte a byte.
- `formato2::config` valida con `config::leer`. Lo declarado gana, las claves retiradas no pasan y `formato` no se duplica.
- `--simular` no escribe.
- `leer_opciones` rechaza las opciones repetidas o sin valor.
- La referencia esta en es y en.

## Regla 4D

- Duplicacion: cumple (MEN-2 es solo de forma)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: MEN-1

## Lecturas fuera del contexto permitido

- `migrar/formato2.rs`, `migrar.rs`, `tarea/modelo.rs`, `catalogo/actualizar.rs` y `tests/actualizar_proyecto.rs`, para reproducir y mutar.
- `config/claves.rs`, para buscar `CLAVES_016`.

## Reproduccion

En un clon propio en `pruebas-claude/TaskCodeTwo/task-064a-r1-calidad` (afbe8be2), con su propio `CARGO_TARGET_DIR`, ya borrado:
- `--lib formato2`: 7 pasados.
- `--test actualizar_proyecto`: 9 pasados.
- Mutantes: 15, de los que mueren 14. Sobrevive M8, el motivo fuera del hash (MEN-1).

## Estado de los hallazgos

- MEN-1: corregido en 0fabe9a9. El motivo forma parte del hash: si se pasa `None`, TASK-003 no se relee, pierde el hash y el test de integracion falla (el mutante muere).
- MEN-2: corregido en 0fabe9a9, con `declarado_invalido`.
- MEN-3: aceptado. Con `formato: 2` no hay nada que migrar y C4 pide el plan vacio. Un fichero que no existe si da error; el contenido de `--config` solo importa cuando se convierte.
