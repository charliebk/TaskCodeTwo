# Informe de revision — TASK-186 (ronda 1)

- Commit revisado: 11563d768c3cac2c4ee294cf7cd761b83c152a8d
- Revisor: rust-wasm-reviewer (agente general-purpose, sonnet, independiente; revision completa)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| IMP-1 | IMPORTANTE | corregido (3a4e3dac) | crates/tc2/src/migrar/historia.rs:600 | implementacion |
| IMP-2 | IMPORTANTE | corregido (3a4e3dac) | crates/tc2/src/git/estado.rs:146 | implementacion |
| IMP-3 | IMPORTANTE | pasa a TASK-187 | crates/tc2/src/migrar.rs | plan |
| MEN-1 | MENOR | corregido (3a4e3dac; el filtro equivalente se deja) | crates/tc2/src/migrar/historia.rs:502 | implementacion |
| MEN-2 | MENOR | pasa a TASK-187 | crates/tc2/src/migrar/historia.rs:689 | plan |
| MEN-3 | MENOR | pasa a TASK-187 | crates/tc2/src/migrar/historia.rs:605 | plan |

- **IMP-1: nada comprueba que la historia quede encadenada.** El mutante que quita el padre del aplanado (`Some(&split)` → `None`) sobrevive: la rama de estado perderia la historia del split. Faltan `aplanado^ == split` y `formato2^ == aplanado`, con un repo que tenga mas de un commit en `tareas/`.
- **IMP-2: una ruta no UTF-8 se renombra en silencio.** `entradas_de_arbol` lee `ls-tree -z` con perdida (`from_utf8_lossy`), y `src/latin\xe9.rs` sale como `src/latin\u{FFFD}.rs` en `actualizar/formato-2`, sin aviso.
- **IMP-3: un submodulo (gitlink) en la base hace fallar `planificar`** con `error motivo=lectura` (`CAT_FILE_INCOMPLETO`). El codigo es de TASK-064b, fuera del diff, y bloquea la aplicacion.
- **MEN-1: dos mutantes sobreviven y uno es equivalente.** Sobreviven el rechazo de `actualizar/formato-2` previa y un `.gitignore` que ya ignora `tareas/`. El filtro de entradas pisadas es redundante, porque en `update-index` gana la ultima linea.
- **MEN-2:** si `adelantar` falla, queda `actualizar/formato-2` creada, sin vuelta atras.
- **MEN-3:** `git subtree split` deja `.git/subtree-cache/<pid>/`.

## Regla 4D

- Duplicacion: cumple
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: IMP-1

## Lecturas fuera del contexto permitido

- `git/mod.rs`, `git/puerto.rs` y `git/prueba.rs`.
- `git/estado.rs` fuera de las lineas del diff.
- `migrar.rs`: `planificar` y `Vista`.
- La plantilla del informe.

## Reproduccion

En un clon propio en 90b2fd30, ya borrado:
- `--lib historia`: 4;
- `--lib estado`: 48;
- clippy y fmt limpios;
- `--lib` entera: 722;
- 14 binarios de integracion en verde.

Los tests de `doctor` se colgaron en esa maquina, sin relacion con el diff.

Repo de prueba con rutas raras: los espacios, el Unicode y los enlaces simbolicos pasan; el `\xe9` se corrompe y el gitlink rompe `planificar`.

Mutantes: 6 de 10 muertos.
