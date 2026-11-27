# Plan — TASK-158: Regla 4D: Soporte de tests unitarios

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 60 min

Señales: solo hay código de tests (módulos `#[cfg(test)]`). Toca unos 22 ficheros de `src`, con un cambio pequeño en cada uno, más `git/prueba.rs`, `estado/prueba.rs`, `plataforma/prueba.rs` y `tests/comun/plataforma.rs`. Una capa (soporte de tests) y 3 criterios. **No se trocea**: la ola viene dimensionada de la auditoría (`docs/auditoria-4d-2026-11-25.md`, ola 8) y no cambia código de producción. Un commit por ID.

1. **4D-29: un solo doble de `Plataforma`.**
   - `Parcial`, `inesperada` y `Doble`, copiados entre `src/plataforma/prueba.rs` y `tests/comun/plataforma.rs`, quedan en una sola copia: `tests/comun/plataforma.rs`, que pasa a ser el fichero fuente.
   - `src/plataforma/prueba.rs` la incluye con `#[path = "../../tests/comun/plataforma.rs"]`, siguiendo el precedente de `github.rs:1006`, que ya incluye `tests/comun/http_mock.rs`.
   - Si las rutas de import no compilan igual en los dos crates (`crate::` frente a `tc2::`), el fichero común se escribe con un `use` de alias que los dos contextos resuelven (por ejemplo, un `mod raiz` que cada lado define), o se usa la alternativa de una feature de pruebas que expone `plataforma::prueba` a los tests de integración.
   - El implementador elige la forma que compile en los dos sitios con menos maquinaria y lo anota. Lo que no se admite es dejar dos copias.
2. **4D-30: un solo ayudante de carpeta temporal para los tests unitarios.**
   - Se crea en `git/prueba.rs` (el soporte común de los tests unitarios, A8-20) `carpeta(nombre) -> Carpeta`: crea `temp_dir/tc2-tests/<nombre>-<pid>` limpia, y `Carpeta` la borra en `Drop`.
   - La usan los 20 ficheros de `src` que hoy repiten `join("tc2-tests")` con su `remove_dir_all` (`git grep tc2-tests -- src`).
   - Se borran las dos `struct Carpeta` locales con `Drop`, idénticas, de `ciclo/mod.rs:382` y `plan/mod.rs:480`, y su `sin_catalogo` duplicado pasa a un solo sitio (`git/prueba.rs` o `estado::prueba`).
   - Donde un test necesite conservar la carpeta tras el `Drop` (por ejemplo, para inspeccionarla), se anota y se deja.
3. **4D-31: `AHORA` y `ana()` de test en un solo sitio.**
   - `AHORA = 1_794_910_830` y `fn ana()`, el `Quien::Agente` de GitHub 7 `ana`, pasan de `ciclo/prueba.rs` a `estado/prueba.rs`.
   - Los usan `ciclo`, `plan/operacion.rs`, `plan/guardar.rs`, `revision/operacion.rs`, `toma/operacion.rs` y `estado/dueno.rs`, que deja de importar `ciclo::prueba`.
   - Los `AHORA` con otro valor (`identidad.rs:645`, `plan/aprobar.rs:567`) son otros instantes que piden sus tests y se quedan como están.

## Reutilizacion (Regla 4D)

- Se reutilizan `git/prueba.rs` (soporte común de los unitarios) y `estado/prueba.rs`.
- El doble de plataforma queda en una copia.
- La carpeta temporal sustituye a 20 copias y a dos `struct Carpeta`.
- `AHORA` y `ana` quedan en una definición.
- Buscado con `git grep`: `tc2-tests`, `struct Carpeta`, `fn sin_catalogo`, `const AHORA`, `fn ana()`, `trait Parcial` y `struct Doble`.

## Riesgos aceptados y que los contiene

- **Nombres de carpeta que choquen entre tests que corren en paralelo.** El nombre lleva el del test y el pid, como hoy. Lo contiene la suite completa, que corre en paralelo.
- **Compilación del doble común en los dos crates.** Lo contiene compilar `--lib` y `--tests`; si no hay forma limpia, se anota la alternativa elegida.

## Plan de pruebas

Tests nuevos por criterio:

- **4D-30 (1 test):** `carpeta` crea la ruta vacía y `Drop` la borra. Mutante: no borrar en `Drop` → rojo.
- **4D-29 y 4D-31:** sin tests nuevos. Es soporte de tests; lo cubren todos los tests que lo usan, y un mutante que rompa `Doble` (no hacer `panic!` en una operación inesperada) lo detecta el test que exista para ello. Si no existe ninguno, se añade 1.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. El doble de plataforma queda en una sola copia, con `#[path]` o con una feature de pruebas, a elección del implementador por la forma con menos maquinaria: sí (opción recomendada).
2. El ayudante de carpeta temporal va en `git/prueba.rs`: sí.
