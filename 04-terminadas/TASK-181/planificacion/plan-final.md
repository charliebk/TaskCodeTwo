# Plan — TASK-181: helper comun del parseo del id de tarea en las ordenes

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 40 min (de la rama abierta al cierre con merge; senales: 6 ficheros de codigo previstos (`tarea/modelo.rs`, `revision/mod.rs`, `auto/mod.rs`, `toma/mod.rs`, `terminar/mod.rs`, `ciclo/mod.rs`), 1 capa, 2 criterios)

Hoy hay dos patrones repetidos de `match args`:
- **Solo `[id]`:** `review`, `auto`, `start` (toma), `finish` (terminar) y `liberar` (ciclo). Cada uno escribe `[id] if id_valido`, `[_] => id-invalido`, `[] => sin-id` y `_ => argumentos-de-mas`.
- **`[id]` mas otros argumentos:** `descartar`, `resultado`, `autorrevision`, `reasignar` (ciclo) y `plan guardar`. Cada uno escribe `[] => sin-id` e `[id, ..] if !id_valido => id-invalido` antes de lo suyo.

En `tarea/modelo.rs`, junto a `id_valido`, se crean dos funciones:
- `id_primero(args) -> Result<(&str, &[String]), &'static str>`: da `sin-id`, `id-invalido`, o el id con el resto de argumentos.
- `id_unico(args) -> Result<&str, &'static str>`, sobre `id_primero`: si el resto no esta vacio, da `argumentos-de-mas`.

Las cinco ordenes de `[id]` usan `id_unico`. Las de `[id]` mas otros argumentos que nombra el criterio (las de `ciclo`) usan `id_primero`, y tambien `plan guardar`, que repite lo mismo. Los motivos y el orden de comprobacion no cambian. El codigo que hoy pone `sin-id` antes que `id-invalido` sigue igual, porque un `args` vacio no tiene id.

## Reutilizacion (Regla 4D)

- Se reutiliza `id_valido`. Los helpers nuevos sustituyen a las diez copias del patron, no se añaden a ellas.
- Se buscaron todas las copias con `[] => .*"sin-id"`: las diez de arriba. Las de `estimacion`, `lote`, `seleccion` y `plataforma` usan otra forma (opciones con nombre) y no entran.

## Riesgos aceptados y que los contiene

- Cambiar el orden de los motivos en alguna orden. Lo contienen los tests de uso que ya existen (`lib.rs` y `tests/`), que comprueban cada motivo, y un test de unidad de los helpers.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1: test de unidad de `id_primero` e `id_unico` con:
  - vacio, que da `sin-id`;
  - `TASK-1`, que da `id-invalido`;
  - `TASK-001`, que da el id;
  - `TASK-001 x`, que da el resto o `argumentos-de-mas`.
- Criterio 2: sin tests nuevos; la suite rapida en verde con los tests de uso de cada orden sin tocar.
- Ninguno es pesado.

## Lo que necesita decision de una persona

Nada.
