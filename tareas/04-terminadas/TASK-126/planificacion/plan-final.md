# Plan — TASK-126: Seguimiento de F3-13: historia=sin-log en new e import y generador de la paridad

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 160 min (de la rama abierta al merge; ~40 min `historia=sin-log`, ~90 min generador, ~30 revision y cierre). El generador `t083-paridad.py` se perdio (`tareas/04-terminadas/TASK-083/tarea.md:75`): hay que reconstruirlo. Trocear: no; dos commits en la misma rama.

1. **`historia=sin-log` en `new` e `import`**:
   - `Alta` (`alta.rs:316`) gana `pub fn commits(&self) -> &Commits` (estilo de `op.id()`, `op.rama()`, `op.estimacion()` en `lib.rs:653-665`).
   - `orden_new` (`lib.rs:665`), tras `estimacion::con_claves(...)` en la rama `Ok`: `i = estimacion::con_historia(i, op.commits());` (misma posicion que `start`, `toma/mod.rs:187-190`).
   - `importar_en` (`importar/mod.rs:324-328`), tras `con_plan` y en exito: `con_historia(i, &op.commits)`.
   - `simular` (`importar/mod.rs:358-382`), rama `Ok`, tambien.
   - `con_historia` (`estimacion/mod.rs:62`) no cambia: unico punto que decide la clave.
   - D2: `toma/mod.rs:188-190` pasa a `con_historia` con `Tomar::commits()`.
2. **Generador de la paridad**: `crates/tc2/tests/fixtures/estimacion/generar-paridad.py` junto al fixture.
   - Carga `tareas/04-terminadas/TASK-075/poc/poc-f1-17.py` con `importlib.util.spec_from_file_location` (no ejecuta `main`).
   - Datos de entrada literales: los 6 casos (`c1` y `corpus`) con sus `tarea.md`, transiciones y commits.
   - Repos con `poc.git()` y fechas fijas (`GIT_AUTHOR_DATE`, `GIT_COMMITTER_DATE`) para SHA deterministas; lee con `poc.Repo`, `leer_historico`, `muestras_agrupadas`, `estimar`.
   - JSON con `json.dumps(indent=1, sort_keys=True)` y `newline="\n"` (deducido del fixture; verificar).
   - `--comprobar`: regenera en memoria y compara byte a byte; sale 1 si difieren.
   - Carpeta de trabajo `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\paridad-f1-17`, borrada al terminar.
   - `.gitattributes`: `crates/tc2/tests/fixtures/estimacion/* text eol=lf` (precedente `crates/tc2/esquemas/*.json`).
   - Comentario de cabecera de `crates/tc2/tests/estimacion.rs:1-6` (hoy cita `t083-paridad.py`).
   - Ni `cargo test` ni el binario necesitan Python (`include_str!`).

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `estimacion::con_historia(i, &Commits)` y `SIN_LOG` (`estimacion/mod.rs:57-68`); `Commits::leido()` (`estimacion/historico.rs:147`).
- Patron de accesores de las operaciones (`lib.rs:653-665`).
- La PoC entera (`poc-f1-17.py`): `git`, `Repo`, `leer_historico`, `muestras_agrupadas`, `estimar`, `real`, `UMBRAL`, `N_MIN`, `PCT`; no se copia ninguna funcion.
- Tests: `Fixture::preparar`, `terminada`, `valor`, `llamadas` (`tests/estimacion.rs:644-704`), `comun::correr`/`comun::lanzar`.
- Duplicacion existente: `toma/mod.rs:178,188-190` repite a mano `con_historia` (D2 a: se unifica).
- Nuevo: `Alta::commits()` (campo privado, `orden_new` en `lib.rs`) y `Tomar::commits()`; `generar-paridad.py` (no hay otro `.py` fuera de `tareas/`).

## Lo que el rol no cubrio

- C1: riesgos de rotura; si la clave debe salir tambien en `rechazada`/`error` (dominio, D4); mecanismo real para hacer fallar `git log` en un E2E (S1).
- C2: que los SHA del `log` del fixture actual se puedan reproducir; formato exacto del JSON y salto final (S2).
- Reglas de negocio de la estimacion: el generador solo reproduce la PoC.

## Riesgos aceptados y que los contiene

- Los SHA del `log` no salen iguales: `tests/estimacion.rs` no fija ningun SHA (solo parsea `c["log"]`, linea 64); las cifras (`estimaciones`, `reales`, `grupos`, `descartes`, `c1`) no pueden cambiar; diff del JSON ignorando `log` (D1).
- La regeneracion depende de la PoC de `tareas/`: tarea terminada, ruta explicita con error claro si se mueve.
- Inyectar el fallo de `git log` afecta a otros subcomandos: la prueba exige tambien `ok` y `estimacion=`.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 `sin_log_en_new_e_import` (E2E con remoto bare como `r1_05`): `git log` falla desde el entorno (S1); `new` -> `ok`, `estimacion=` y `historia=sin-log`; `import` y `import --simular` -> `historia=sin-log`. Mutantes: quitar cada llamada a `con_historia` (asercion por separado).
- C1 `con_log_new_e_import_sin_clave_historia`: con `log` sano, sin clave `historia`. Mutante: `con_historia` que anada la clave sin mirar `leido()`.
- D2: `start` con `sin-log` cubierto (test existente o se anade al primero). Mutante: invertir la condicion en `toma`.
- C2 (sin `cargo test`, Python no es dependencia): `python -I -B crates/tc2/tests/fixtures/estimacion/generar-paridad.py --comprobar` -> 0 (mutante: `"implementacion": 85.0` -> `86.0` en el fixture); dos ejecuciones dan el mismo sha256 y `cargo test --test estimacion c2_paridad` sigue verde (mutante: quitar las fechas fijas).
- `r1_05`, `r1_01`, `c2_paridad_exacta_con_la_poc` siguen verdes sin tocarlos.

## Lo que necesita decision de una persona

- D1 «regenerarlo da el mismo fichero»: (a) byte a byte con el actual; (b) intentar (a) 20 min como maximo y, si no, subir una vez el fixture regenerado (solo cambian los valores de `log`, con diff que lo demuestre) y desde ahi `--comprobar` exige igualdad [recomendada]; (c) directamente (b).
- D2 unificar `toma`: (a) si, `Tomar::commits()` y `con_historia` [recomendada]; (b) no.
- D3 prueba del generador: (a) `--comprobar` como evidencia en la revision [recomendada]; (b) `cargo test` que lance Python.
- D4 `historia=sin-log` solo en exito (como `start`) [recomendada] o siempre que se estimo.
- S1: hacer fallar solo `git log` (`GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=log.date`, `GIT_CONFIG_VALUE_0=no-valido`, o `origin/develop` a un commit con padre inexistente): comprobar al implementar.

## Respuestas de la persona (consigna 2026-11-28: «terminamos todas las de H0», opcion recomendada; 2026-11-29: ciclo corto)

- D1: b. D2: a. D3: a. D4: solo en exito.
- Trocear: no.
- Ciclo corto: los MENOR de revision se aceptan o pasan a tarea nueva salvo correccion trivial; solo la CI `ci`.
