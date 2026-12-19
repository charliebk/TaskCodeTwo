# Plan — TASK-183: unificar los comparadores de globs

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 45 min (de la rama abierta al cierre con merge; senales: 7 ficheros de codigo previstos (`glob.rs` nuevo, `lib.rs`, `confianza/cierre.rs`, `carril.rs`, `seleccion/mod.rs`, `seleccion/dominios.rs`, `revision/operacion.rs`, mas `config/validar.rs` que llama al de confianza), 1 capa, 2 criterios)

Hoy hay dos comparadores:
- `confianza::cierre::compilar_glob`:
  - quita los `./` iniciales;
  - `*` no cruza `/`;
  - sin mayusculas en Windows y macOS.
  
  Ya lo usan carril, `revision::operacion` (el metodo de revision) y `config::validar`.
- `seleccion::globs`:
  - sin mayusculas siempre (F1-15 decision 3);
  - `*` no cruza `/`;
  - un patron invalido no casa con nada;
  - todo como un `GlobSet`.

Ademas, carril y `revision::operacion` repiten la misma closure: «casa con alguno; un glob que no compila casa con todo, falla cerrado».

Cambios:
1. Modulo nuevo `crate::glob` con el unico comparador:
   - `compilar(glob, Mayusculas) -> Result<GlobMatcher, String>`. Es el cuerpo de `compilar_glob`, con `Mayusculas::SegunSistema` (lo de confianza) o `Mayusculas::Iguales` (la decision 3 de seleccion).
   - `casa_alguno(&[Option<GlobMatcher>], ruta)`: la regla de falla cerrado.
2. confianza, `config::validar`, carril y `revision::operacion` llaman a `glob::compilar(.., SegunSistema)`; carril y operacion, ademas, a `casa_alguno`. `compilar_glob` desaparece.
3. seleccion (`casar` y `dominios`) compila con `glob::compilar(.., Iguales)`, se queda con los que compilan y casa con `any`. El `GlobSet` desaparece.

Diferencia de comportamiento en seleccion: un patron con `./` delante ahora casa, como en confianza (las rutas ya se normalizan sin `./`). Antes no casaba con nada. No hay patrones asi en el catalogo.

## Reutilizacion (Regla 4D)

- `compilar_glob` se mueve, no se copia. `GlobSet` sale de seleccion. La closure repetida de carril y operacion pasa a `casa_alguno`.
- Usos buscados: `compilar_glob`, `GlobBuilder`, `GlobSet` e `is_none_or(|g| g.is_match` en todo el crate y en `tests/`.

## Riesgos aceptados y que los contiene

- Que seleccion pierda la insensibilidad a mayusculas en Linux: lo contiene un test de unidad de `glob::compilar` con `Iguales` (casa `SRC/A.RS` con `src/*.rs` en cualquier sistema).
- Cambiar la regla de falla cerrado: un test de `casa_alguno` con un glob invalido.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1: un test de unidad en `glob.rs` que cubre:
  - `./` quitado;
  - `*` sin cruzar `/`;
  - `Iguales` sin mayusculas;
  - `casa_alguno` con un glob invalido, que casa con todo.
- Criterio 2: sin tests nuevos; los tests de seleccion, carril y confianza siguen en verde, y la verificacion rapida tambien.
- Ninguno es pesado.

## Lo que necesita decision de una persona

Nada.
