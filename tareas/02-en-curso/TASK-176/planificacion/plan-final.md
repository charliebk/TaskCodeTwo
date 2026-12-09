# Plan — TASK-176: avisos de desviacion y diluvio de la Regla 4D

(Esta tarea no lanza brainstorm: su complejidad resuelve cero roles.
El plan se redacta directamente a partir del enunciado.)

## Enfoque propuesto

Duracion estimada: 75 min (de la rama abierta al cierre con merge; senales: 3 ficheros de codigo — `crates/tc2/src/regla4d/alcance.rs` nuevo, `crates/tc2/src/git/diff.rs`, `crates/tc2/src/revision/mod.rs` —, una capa, 3 criterios)

Parte 4 de TASK-170 (decision de Carlos, 2026-12-02): desviacion y diluvio solo avisan; nunca rechazan ni cambian el codigo de salida.

1. `crates/tc2/src/regla4d/alcance.rs` (nuevo, puro, sin git):
   - `rutas_del_plan(plan) -> Vec<String>`: los textos entre comillas invertidas del `plan-final.md` que parecen ruta (llevan `/` o una extension), sin el sufijo `:linea`.
   - `desviadas(diff, citadas) -> Vec<String>`: las rutas del diff que no casan con ninguna citada. Casan si son iguales, si la ruta del diff acaba en `/<citada>`, o si la citada es una carpeta (acaba en `/`) que contiene la ruta. No cuentan `tareas/`, ninguna carpeta `tests/`, `CHANGELOG.md`, `Cargo.lock` ni la referencia generada (`docs/referencia.md`, `docs/referencia.en.md`).
   - `duracion_estimada(plan) -> Option<u32>`: los minutos de la linea `Duracion estimada: N min`.
   - `diluvio(numstat, minutos) -> Option<(u64, u64)>`: las lineas cambiadas (anadidas mas borradas), sin `tareas/`, `docs/`, tests, `CHANGELOG.md` ni `Cargo.lock`. Devuelve `(lineas, umbral)` si pasan del umbral: 10 por minuto estimado, o 600 si el plan no trae duracion (decision de Carlos, 2026-12-09, con las 9 ultimas tareas medidas: entre 1 y 7 lineas por minuto, y 11 la 180a).
2. `crates/tc2/src/git/diff.rs`: se extrae el parseo de `--numstat -z` de `diff_paso` a `pub fn numstat(git, dir, op, rango) -> Result<Vec<(String, u64, u64)>, Informe>`. Lo usan `diff_paso` (sin cambio de salida) y `review`.
3. `crates/tc2/src/revision/mod.rs`, en `paso`, solo con el plan aprobado (`t.plan_aprobado`; el criterio habla del plan aprobado): lee `TASK-NNN/planificacion/plan-final.md` de la vista del estado y el numstat de `origin/<base>...<rama>` (el mismo rango que `ficheros_de_rama`). Despues anade a `sel.avisos`, que ya salen en la linea y se anotan en `roles.revision`:
   - `desviacion:<ruta>`, una por fichero, como mucho 5, y `desviacion-mas:<n>` con el resto;
   - `plan-sin-rutas` si el plan no cita ninguna;
   - `diluvio:<lineas>/<umbral>`;
   - `plan-no-leido` o `numstat-no-leido` si no se puede leer.
   Ningun aviso cambia el resultado ni el codigo de salida.

## Reutilizacion (Regla 4D)

- `git::ficheros_de_rama` (`crates/tc2/src/git/diff.rs:26`): el rango `origin/<base>...<rama>` ya lo calcula `paso`; el numstat usa ese mismo rango.
- El parseo de numstat de `diff_paso` (`crates/tc2/src/git/diff.rs:128-146`) se extrae a una funcion y se reutiliza: hoy es su unico uso (buscado con `numstat` en `crates/`).
- `seleccion_de` y `sel.avisos` (`crates/tc2/src/revision/mod.rs:508-548`): los avisos ya llegan a la linea (`con_seleccion`) y a `roles.revision.avisos`. No hay clave nueva ni cambia el esquema.
- `estado::Vista::leer` y `p::ruta_plan_final` (como en `crates/tc2/src/plan/aprobar.rs:186`): la lectura del plan.
- `crate::regla4d` (`crates/tc2/src/regla4d/mod.rs`): el modulo de la Regla 4D. `duplicacion.rs` es su hermano: lo nuevo va al lado.
- Lo que se crea nuevo: no hay parseo de rutas citadas ni de `Duracion estimada` en tc2. `rtk proxy grep "Duracion estimada"` solo encuentra la plantilla y un test de `aprobar.rs`.

## Riesgos aceptados y que los contiene

- El casado por sufijo es laxo: `lib.rs` citado casa con cualquier `lib.rs`. Es aceptable en un aviso: el criterio es no dar falsos positivos que entierren el aviso.
- Planes que citan rutas sin prefijo (TASK-055c): el sufijo las casa.
- Sin plan aprobado (tareas antiguas o fixtures), no hay avisos 4D; las lineas de review existentes no cambian.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 (desviacion): test unitario en `alcance.rs`, `desviadas_por_sufijo_carpeta_y_excluidas`; test de integracion en `crates/tc2/tests/revision.rs`, `review_avisa_de_desviacion_y_diluvio_sin_bloquear`, con el plan aprobado y una ruta no citada.
- C2 (diluvio): test unitario en `alcance.rs`, `diluvio_por_duracion_y_por_defecto`, mas la parte de diluvio del test de integracion.
- C3 (codigo de salida): en el mismo test de integracion, `Resultado::Ok`, el PR abierto y la tarea en `en-revision`.
- Mutantes: quitar las exclusiones, cambiar `>` por `>=` en el umbral, quitar la puerta de `plan_aprobado`, y 600 por defecto en vez de 10 × minutos.
- Ninguno pesado.

## Lo que necesita decision de una persona

Decidido por Carlos (2026-12-09):
- Diluvio: 10 lineas por minuto de la `Duracion estimada`; 600 sin duracion.
- Desviacion: contra las rutas citadas en el plan, con aviso `plan-sin-rutas` si no cita ninguna.
- Entera, sin trocear: las dos partes leen el mismo plan y el mismo diff.

## Troceo

No se trocea (decision de Carlos): pasa poco de la hora y las dos partes comparten la lectura.
