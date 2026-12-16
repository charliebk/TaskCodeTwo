# Plan — TASK-192: core.hooksPath que no se pueda crear en Windows (F9-6 N3)

(Sin brainstorm: la complejidad resuelve cero roles; plan redactado a partir
del enunciado.)

## Enfoque propuesto

Duracion estimada: 50 min

De la rama abierta al cierre con merge; senales: 1 fichero de codigo
(`git/puerto.rs`), un test de integracion nuevo, la adenda en F1-8, 3
criterios.

1. **Valor nuevo de `core.hooksPath`**: un **fichero** que ya existe y que
   solo puede cambiar quien ya controla `tc2`. Git busca el hook en
   `<hooksPath>/<hook>`; bajo un fichero no puede existir nada.
   - Windows: el propio ejecutable de `tc2` (`std::env::current_exe`). Quien
     pueda crear `<tc2.exe>\pre-commit` tendria que convertir `tc2.exe` en
     carpeta, es decir, sustituir `tc2`. Si `current_exe` falla, se usa
     `%SystemRoot%\System32\ntdll.dll` (fichero del sistema, solo
     administradores).
   - Resto: `/dev/null`, que alli es un fichero (sin cambio).
   El valor se calcula una vez (`OnceLock`) y se pasa con `-c` como hoy;
   `SIN_HOOKS` pasa de constante a funcion. El registro de llamadas no
   cambia (no incluye los `-c`).
2. **Adenda** en la de F9-5 de `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`.

## Reutilizacion (Regla 4D)

- `Git::comando` ya pone el `-c`: se cambia solo el valor.
- Los tests de seguridad (`tests/seguridad.rs`, SEG-05) ya prueban que los
  hooks versionados no corren; el nuevo test reutiliza `comun::Fixture`,
  `ejecutable` y el patron de testigo de SEG-05.
- Nuevo: un guardia `Drop` para `subst` en el test (no existe helper).

## Riesgos aceptados y que los contiene

- `subst` cambia el estado de la sesion de Windows: el test busca una letra
  libre, la mapea a su carpeta temporal y la quita en `Drop`, tambien si el
  test falla. Solo corre en Windows.
- Si alguien sustituye `tc2.exe` por una carpeta ya controla `tc2`: fuera
  del modelo.

## Plan de pruebas

- Criterio 1 (1 unitario en `git/puerto.rs`): en un repo temporal,
  `git -c core.hooksPath=<valor> rev-parse --git-path hooks/pre-commit` da
  una ruta cuyo padre es un fichero que existe.
- Criterio 2 (1 de integracion, solo Windows): `subst` de una letra libre a
  la carpeta temporal; repo en `<letra>:\repo` y un `pre-commit` que deja
  un testigo en `<letra>:\dev\null\pre-commit` (la ruta que resolvia
  `/dev/null`). Control positivo: `git -c core.hooksPath=/dev/null commit`
  lo ejecuta. Despues `tc2 guardar` no deja el testigo.
- Mutacion: volver a `/dev/null` pone rojos los dos.

## Lo que necesita decision de una persona

- Valor en Windows: el ejecutable de `tc2` (recomendado: no hay que crear
  nada y nadie mas puede cambiarlo) frente a una carpeta vacia dentro de
  `.git` (hay que crearla en cada repo y en cada worktree). Decidido por la
  regla de la cadena de Carlos (lo recomendado, sin preguntar).
