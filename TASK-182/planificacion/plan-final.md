# Plan — TASK-182: helper de test para convertir listas de str en Vec de String

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 35 min (de la rama abierta al cierre con merge; senales: un modulo nuevo `crates/tc2/src/prueba.rs` y unas 23 sustituciones en los modulos de test de la libreria, 1 capa, 2 criterios)

El MEN-3 de TASK-057a cita el helper de test `fn(&[&str]) -> Vec<String>`, repetido en los tests unitarios de `tc2`. Hoy hay:
- 14 funciones identicas: `alta` (2), `grafo`, `hallazgos/ronda`, `importar`, `lote`, `metricas`, `plan/heuristica`, `plan/roles`, `progreso/lote`, `regla4d/alcance`, `release/changelog`, `seleccion/dominios` y `regla4d/duplicacion`.
- 9 closures `|v: &[&str]| v.iter().map(..).collect()`: `actualizar_cli`, `desinstalar`, `doctor/plataforma`, `init`, `instalacion`, `lote/paso` (2), `metricas/informe` y `tarea/modelo`.

Pasos:
1. Modulo comun de test `crate::prueba` (`#[cfg(test)]`, declarado en `lib.rs`) con `pub(crate) fn cadenas(v: &[&str]) -> Vec<String>`.
2. Cada funcion se sustituye por `use crate::prueba::cadenas as <nombre>;`, y cada closure por `let <nombre> = crate::prueba::cadenas;`. Las llamadas no cambian, asi que ningun test cambia de cuerpo.

Fuera de alcance, otros crates que no pueden ver un helper `#[cfg(test)]` de la libreria:
- `tests/` (un crate por fichero): las conversiones van dentro de expresiones mayores (campos de structs, un `sort` en `estado_concurrencia`), no como helper repetido.
- `xtask`: una sola copia.

## Reutilizacion (Regla 4D)

- Busque un modulo comun de test: `git::prueba` es soporte de git (carpetas, configuracion aislada) y no encaja; por eso se crea `crate::prueba`, generico.
- Usos buscados: `fn \w+\(\w+: &\[&str\]\) -> Vec<String>` y las closures `|x: &[&str]| x.iter().map(..)`.

## Riesgos aceptados y que los contiene

- Que una sustitucion cambie un tipo inferido (`Vec<_>`): lo contiene la compilacion, y la suite de la libreria tiene que dar el mismo numero de tests en verde.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1: ningun test nuevo. El helper es la expresion que ya ejercitan los tests que lo usan; una busqueda tras el cambio confirma que no queda ninguna copia en la libreria.
- Criterio 2: la libreria sigue dando 700 tests pasados y 2 ignorados, igual que antes, y la verificacion rapida esta en verde.
- Ninguno es pesado.

## Lo que necesita decision de una persona

Nada.
