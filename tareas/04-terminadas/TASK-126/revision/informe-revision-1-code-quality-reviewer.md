# Informe de revision — TASK-126 (ronda 1)

- Commit revisado: 3ce1c1749b98e69625f810dc6607abb14fd36db9
- Revisor: code-quality-reviewer
- Veredicto: aprobada

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| MEN-1 | MENOR | aceptado | crates/tc2/tests/fixtures/estimacion/generar-paridad.py:32 | implementacion |

MEN-1 (no reproducido, razonado desde el codigo): la carpeta de trabajo es fija
(`.../TaskCodeTwo/paridad-f1-17`) y `contenido()` la borra al empezar y al terminar. Dos
ejecuciones simultaneas (dos clones o worktrees, revisores en paralelo) se borran el corpus
mutuamente y pueden dar un `--comprobar` falso (rc 1 o error de git). Basta, si se quiere,
sufijar la carpeta con el PID o usar `tempfile.mkdtemp` bajo `pruebas-claude`. No bloquea.

## Reproduccion de lo pedido (clon en %LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-126-r1-calidad\repo)

- `python -I -B <clon>\crates\tc2\tests\fixtures\estimacion\generar-paridad.py --comprobar` -> "igual", rc=0
  (tambien lanzado desde `/`, cualquier carpeta).
- Fixture mutado ("implementacion": 85.0 -> 86.0, 4 lineas) -> "DISTINTO", rc=1.
- Restaurado (git checkout + touch) -> rc=0.
- Fixture con CRLF -> rc=1 (la regla `.gitattributes` `crates/tc2/tests/fixtures/estimacion/* text eol=lf`
  es necesaria y suficiente para que un checkout en Windows siga dando 0; el clon la aplico y dio 0).
- Argumento desconocido (`--x`) -> mensaje de uso, rc=1.
- Carga de la PoC por importlib sin copiar funciones: correcto; la PoC reutiliza `poc.git`, `poc.real`,
  `poc.estimar`, etc. y el generador solo anade autor/fechas fijos. Fechas y autor fijos: los SHA salen
  iguales entre ejecuciones (comprobado por el rc=0 repetido).
- Tras cada ejecucion la carpeta de trabajo desaparece (solo queda mi clon en pruebas-claude).
- Cabecera de tests/estimacion.rs: describe fielmente el generador y `--comprobar`, y aclara que
  cargo test no necesita Python. Sin desajustes.
- No he corrido `cargo test` (fuera de mi foco; la peticion no lo exige para este dominio).

## Regla 4D

- Duplicacion: cumple (los `commits` de alta.rs y toma/operacion.rs son de otro dominio; en el generador no
  se copian funciones de la PoC)
- Desviacion: cumple
- Diluvio: cumple
- Disfraz: cumple (el `--comprobar` discrimina: la mutacion de un valor y el CRLF lo ponen en rojo)

## Lecturas fuera del contexto permitido

- crates/tc2/tests/estimacion.rs (cabecera, 40 primeras lineas): lo pidio expresamente el foco del encargo.
- tareas/04-terminadas/TASK-075/poc/poc-f1-17.py (funcion `git`): para comprobar que el entorno
  del generador se mezcla con `os.environ` y no lo sustituye.

## Estado de los hallazgos (ronda 1)

- MEN-1: aceptado. Ciclo corto (consigna de Carlos 2026-11-29): el generador se lanza a mano y de uno en uno (D3=a, fuera de la CI); dos ejecuciones simultaneas no son un caso de uso.
