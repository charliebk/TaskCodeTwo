# Plan — TASK-189: hooks del proyecto en guardar y en el push de codigo

(Sin brainstorm: la complejidad resuelve cero roles; plan redactado a partir
del enunciado.)

## Decision de la persona

Carlos (2026-12-13, pregunta en la sesion): **si, solo en guardar y push**.
Motivo: son las operaciones que equivalen al propio git de la persona (su
pre-commit de lint, el pre-push de Git LFS, que sin el sube punteros sin
objetos). El resto de operaciones de tc2 (estado, aprobaciones, worktrees,
fetch, tags) siguen sin hooks: F9-5 no se reabre.

## Enfoque propuesto

Duracion estimada: 55 min

De la rama abierta al cierre con merge; senales: 3 ficheros de codigo
(`git/puerto.rs`, `git/guardar.rs`, `git/remoto.rs`), tests unitario e
integracion, adenda en F1-8, 2 criterios.

1. **Puerto** (`git/puerto.rs`): un guardia `Git::hooks_de_la_persona()`
   que, mientras vive, deja a `commit` y `push` sin el `-c core.hooksPath`
   de [`sin_hooks`]. Cualquier otro subcomando sigue sin hooks aunque el
   guardia viva. Un puerto `derivado` (entorno del agente, con su token:
   `review` y `lote`) **nunca** ejecuta hooks: un hook versionado no ve el
   token del bot.
2. **guardar** (`git/guardar.rs`): los dos `commit` (guardar y
   guardar_todo de la pausa) bajo el guardia.
3. **push** (`git/remoto.rs`): `push` de la rama de la tarea y la
   publicacion de `actualizar-rama` (la misma rama) bajo el guardia. Los
   tags y la rama de estado no.
4. **Adenda** en F1-8 (TASK-189) con la decision y el limite.

## Reutilizacion (Regla 4D)

- `Git::comando` ya decide el `-c`; se anade una condicion, no otro camino.
- Tests: `git::prueba` para el unitario; `Fixture`, `remoto_y_clon`,
  `crear_rama_y_worktree` y el `tc2()` de `tests/git_binario.rs`.

## Riesgos aceptados y que los contiene

- Un hook versionado malicioso corre en guardar/push de la persona: es lo
  mismo que haria su git; nunca con el token del agente (puerto derivado).
- Un hook que falla hace fallar guardar/push: es lo que espera la persona.

## Plan de pruebas

- Criterio 1: la decision esta arriba y en la adenda.
- Criterio 2 (2 tests): unitario en `git/puerto.rs` (con el guardia,
  commit y push sin el `-c`; otros subcomandos y un `derivado` con el `-c`);
  integracion en `tests/git_binario.rs`: un `pre-commit` y un `pre-push`
  (equivalente al de LFS) en `.git/hooks` dejan su testigo con
  `tc2 guardar` y `tc2 push`. `tests/seguridad.rs` sigue en verde.
- Mutacion: sin guardia en guardar o en push, rojo el de integracion;
  guardia que no mira `derivado`, rojo el unitario.

## Lo que necesita decision de una persona

- Ya decidido por Carlos (arriba).
