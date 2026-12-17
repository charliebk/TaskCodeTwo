# Plan — TASK-203: Revisoras duplicadas en local con taskcode-plugin y taskcodetwo instalados a la vez

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 50 min (de la rama abierta al cierre con merge; senales: 1 fichero de codigo, `seleccion/catalogo.rs`, y 1 de tests, `tests/revisoras.rs`; una capa; 2 criterios)

**Causa (verificada en el codigo).** Sin `--plugin`, `seleccion::orden` (`orden.rs:129-140`) llama a `catalogo::de_instalados(&inventario)`, que recorre todos los plugins habilitados y prefija cada id con su plugin (`catalogo.rs:244-258`: `taskcode-plugin:rust-wasm-reviewer` y `taskcodetwo:rust-wasm-reviewer`). `Catalogo::nuevo` (`catalogo.rs:70-75`) solo deduplica por id completo, asi que la misma revisora entra dos veces; con dos dominios `n=4>3` y S09 cambia las especificas por la generica.

**Cambio.** En `de_instalados`, deduplicar por el nombre de la skill (lo que va tras `plugin:`), con preferencia por el plugin `taskcodetwo`: si el mismo nombre llega de varios plugins, se queda el de `taskcodetwo`; si ninguno es `taskcodetwo`, se queda el primero por orden de id, para que el resultado no dependa del orden de lectura (igual que `Catalogo::nuevo`). El camino con `--plugin` (CI) y los recursos de la base y de `recursos:` no cambian. Se usa una constante para el nombre del plugin si ya existe (buscar en `inventario.rs` y `desinstalar/`); si no, se crea una sola en `seleccion/catalogo.rs`.

## Reutilizacion (Regla 4D)

Lo que ya existe y se usa (helpers, funciones, fixtures, tests), buscado en el repo antes de disenar; y lo que se crea nuevo, con el motivo de no reutilizar:

- `catalogo::de_instalados` y `de_carpeta`: el cambio va dentro de `de_instalados`, el unico sitio que junta varios plugins (usos: `orden.rs:132` e `inventario.rs:1370`; los dos se benefician).
- `Catalogo::nuevo`: sigue deduplicando por id; no se toca para no mezclar revisoras de la base del proyecto con las de plugin.
- Fixtures de `tests/revisoras.rs` que ya montan un plugin instalado: se amplian para dos plugins.
- Nuevo: la deduplicacion por nombre con preferencia, porque nada en el catalogo conoce hoy «la misma revisora en dos plugins».

## Riesgos aceptados y que los contiene

- Otro sitio que dependa de que esten las dos copias (p. ej. `inventario.rs:1370` al listar ids): se revisa el uso y su test.
- Dos plugins de terceros con skills del mismo nombre pasan a quedarse con una: es lo deseado para revisoras (no se puede lanzar dos con el mismo nombre de dominio); el orden por id lo hace determinista.
- La huella del catalogo cambia con los dos plugins instalados: es correcto (antes era la de un catalogo duplicado).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1 (dos plugins): 1 test en `tests/revisoras.rs` con un fixture con `taskcode-plugin` y `taskcodetwo` habilitados, cada uno con `rust-wasm-reviewer` y otra revisora de dominio; un diff de dos dominios: `tc2 revisoras` da cada revisora una vez, con el id `taskcodetwo:` y `n` cuenta las distintas (sin caer en la generica). Mas 1 unitario en `catalogo.rs` de la preferencia y del orden (sin `taskcodetwo`, gana el primer id). Mutaciones: no deduplicar, preferir el otro plugin, depender del orden de lectura.
- Criterio 2 (un plugin): sin test nuevo; los tests de seleccion y de `revisoras.rs` existentes en verde.

## Lo que necesita decision de una persona

- Ninguna: la preferencia por `taskcodetwo` ya la fija el criterio y el plan no pasa de 60 min.
