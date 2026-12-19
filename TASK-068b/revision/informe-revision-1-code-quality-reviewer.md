# Informe de revision — TASK-068b (ronda 1)

- Commit revisado: 9e627d8d38951188902e475cc74d07f827f3b858
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md:153 | implementacion |
| MEN-2 | MENOR | aceptado | docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md:176 | implementacion |
| MEN-3 | MENOR | aceptado | docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md:143 | implementacion |
| MEN-4 | MENOR | aceptado | docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md:173,180 | implementacion |

Alcance: pase generico completo sobre un cambio solo documental (un fichero) mas el test del barrido, que ya cubre la parte rust-wasm. Se clono el repo en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-068b-rev-calidad` (HEAD 0aa9338d, mismo contenido que 9e627d8d para el fichero revisado), se compilo `tc2` con `CARGO_TARGET_DIR` propio y no se lanzo E2E ni red. No se corrio la suite entera (el cambio de codigo es solo un test; se corrio ese test y su mutacion).

### Lo comprobado y que cuadra

- **N1 reproducido** con `LOCALAPPDATA` aislado y el binario del clon: repo git con la config indicada, `chequeo.py`, commit, `tc2 confiar verificacion.comando` -> `confiar ok clave=verificacion.comando huella=69548b4974e8 ficheros=0 hasheados=0`; tras cambiar `chequeo.py` (escribe `PWNED.txt`) y commitear, `tc2 verificar --perfil completa` -> `verificar ok perfil=completa clave=verificacion.comando confianza=confiado hasheados=0 resultado=verde segundos=0` y `PWNED.txt` existe. Coincide con la fila N1.
- **Evidencia de H1..H27**: los 13 tests nombrados existen, cada uno en el fichero que la tabla dice (`terminar.rs`, `alta.rs`, `tablero.rs`, `equipo.rs`, `tarea.rs`, `verificar.rs`, `seguridad.rs`). `git/puerto.rs:4` dice que `stash` no se puede escribir. `src/contrato.rs:442`, `init/inventario.rs:221`, `huella.rs:77`, `plan/aprobar.rs` (114-124), `transcripcion.rs` (`<config>/projects/*/<id>.jsonl`), `fecha.rs`, `proceso::orden_de_shell`, `hallazgos/mod.rs` = 3061 lineas, 2372 apariciones de `TASK-NNN` (medido: 2372) en 91 965 lineas (la tabla dice «unas 92 000»), `dist/` en `.gitignore`, `git ls-files plugin` con los cuatro ficheros citados. Todo coincide.
- **Recuento del resumen**: 10 resueltos (H1, H3, H5, H6, H7, H8, H11, H12, H16, H22), 8 ya no aplican (H4, H9, H10, H14, H17, H24, H26, H27), 7 siguen (H2, H13, H15, H18, H20, H21, H23), H25 sin comprobar y H19 sin dato = 27. Cuadra con la tabla. «de los 3 CRITICOS, H1 y H3» es correcto (H2 es parcial).
- **Test del barrido**: `solo_los_modulos_declarados_lanzan_procesos` pasa en el clon. Mutacion reproducida: `fn _mut(){ let _ = std::process::Command::new("x"); }` anadido al final de `src/tablero.rs` -> `FAILED ... lanzan procesos sin estar declarados: ["tablero.rs"]` (seguridad.rs:426). Revertido.
- **Seguimientos**: `develop:tareas/00-planificadas/TASK-190`, `191` y `192` existen, con criterios comprobables y con el fichero de test nombrado, y corresponden a N1, N2 y N3 (190 = cierre vacio, falla cerrado; 191 = host de `plataforma.api`; 192 = `core.hooksPath` sin `/dev/null`). `tests/fixtures/inyeccion/casos.json` existe. Nada que objetar; solo una observacion sin gravedad: el criterio 1 de TASK-190 (confiar rechaza cierre vacio) y el 2 (caso N1 da `confianza=cambiado`) obligaran a que el caso N1 declare `confianza_incluye`; conviene que quien la implemente lo tenga presente.
- **No reproducido por mi** (sin red ni servidor): N2 y N3 de la tabla (la propia auditoria los da por ejecutados en su momento). El texto de la fila N3 («no se creo la carpeta») es coherente con la regla de no escribir en `C:\`.

### MEN-1 — Recuento de modulos del barrido inexacto

La nota del barrido dice «los seis módulos de producción que el auditor encontró, más `desinstalar/maquina.rs` ... y tres que solo lo hacen en sus tests». La lista `LANZAN_PROCESOS` tiene 9 entradas: 5 de produccion (`proceso.rs`, `git/puerto.rs`, `actualizar_cli.rs`, `desinstalar/puertos.rs`, `desinstalar/maquina.rs`) y 4 solo de tests (`git/prueba.rs`, `estado/montaje.rs`, `git/estado.rs`, `seleccion/mod.rs`). El auditor cito seis (proceso, git/puerto, puertos, actualizar_cli y, en tests, montaje y estado): cuatro de produccion y dos de tests. Reproduccion: `grep -rlE "Command::new|process::Command" crates/tc2/src` da 9 ficheros. Propuesta: «cuatro de produccion y dos de tests del auditor, mas `maquina.rs` (produccion, no citado) y `git/prueba.rs` y `seleccion/mod.rs` (tests, no citados)».

### MEN-2 — H16 «resuelto» sin test ni ejecucion

La regla de la seccion es «Resuelto solo con un test o una ejecucion». H16 cita solo que la shell se declara en la config y la usa `proceso::orden_de_shell`: es lectura de codigo. Hay tests que tocan la shell (`tests/verificar.rs:87-105`, la shell entra en la huella, y el de rendimiento de la linea ~790 que lanza con `cmd`/`sh`), pero no se citan. H6 se apoya en una busqueda sin resultados (una ejecucion, valida, aunque debil). Propuesta: citar el test que lanza con `verificacion.shell` o bajar H16 a «resuelto (en el codigo)».

### MEN-3 — N1: `CODIGO-NO-CONFIADO` parece salida de tc2

La fila N1 dice «`tc2 verificar --perfil completa` → `CODIGO-NO-CONFIADO` / `verificar ok ...`». Esa cadena la imprime el `chequeo.py` malicioso de la auditoria (es su `print`), no `tc2`: `grep -rn CODIGO-NO-CONFIADO crates` no da nada en el codigo y mi reproduccion (con un `chequeo.py` que no la imprime) solo muestra `verificar ok ... confianza=confiado`. Un lector puede creer que tc2 emite un aviso. Propuesta: «el `print("CODIGO-NO-CONFIADO")` del `chequeo.py` aparece en la salida del hijo».

### MEN-4 — Evidencia floja en H18 y H22

H18 apoya «claves sin consumidor» en N5, que la propia tabla marca «no reproducido»; deberia decir «segun el auditor (N5, no repetido)». H22 cita `contrato.rs:442`, que es una asercion de un test (`!stdout.contains('\u{1b}')`) y no el codigo que limpia; ademas el test siguiente muestra que ESC sale escapado como `\u001b` en JSON, no eliminado. La afirmacion «los saca del texto ajeno» es cierta para el JSON (escapado) pero la cita deberia nombrar el test (`contrato.rs`, el que contiene esas aserciones) y decir «escapados», no «sacados».

## Regla 4D

- Duplicacion: cumple (el test del barrido no copia `sin_red_ni_modelo`; la lista es una sola fuente de verdad para el barrido)
- Desviacion: cumple (solo el documento y un test; sin cambios ajenos)
- Diluvio: cumple
- Disfraz: cumple (el test discrimina: la mutacion lo pone rojo; las dos direcciones, «fuera» y «sobran», estan aseveradas)

Limite conocido del test, no hallazgo: detecta por texto `Command::new`/`process::Command`, asi que un `use std::process::Command as C;` o un lanzamiento por otra via (`spawn` de otro crate) lo esquivaria; el alcance pedido es solo `crates/tc2/src`.

## Lecturas fuera del contexto permitido

- `crates/tc2/tests/seguridad.rs`, `crates/tc2/src/{git/puerto.rs,contrato.rs,huella.rs,init/inventario.rs,plan/aprobar.rs,transcripcion.rs,proceso.rs}` y los tests citados: necesarios para comprobar que la evidencia de la tabla existe y dice lo que afirma.
- `docs/auditoria/AUDITORIA-EXTERNA-2026-11-13.md` no se leyo entera: las severidades de H1..H27 se tomaron de la propia tabla del cambio.
- `origin/develop:tareas/00-planificadas/TASK-190|191|192/tarea.md`: pedido en el encargo.
