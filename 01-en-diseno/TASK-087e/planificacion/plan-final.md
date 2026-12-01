# Plan — TASK-087e: Informe del lote (parte e de TASK-087)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 55 min

Senales: un modulo nuevo y puro (`lote/informe.rs`), dos costuras pequenas (`final_` y `--informe`) y una extraccion en `metricas::fuente`; no toca el diario, `paso` ni la plataforma; las partes b-d llevaron varias rondas en este modulo.

1. **Extraer la lista de `revision/`** (`metricas/fuente.rs:163-169`) a `pub(crate) fn informes_de<'r>(rutas: &'r [String], carpeta: &str) -> Vec<&'r str>`; `filas` la usa sin cambiar lo que hace (pendiente de la parte d).
2. **`lote/informe.rs`** (nuevo, `pub mod informe` en `mod.rs:79-82`): `pub fn informe(diario: &Diario, fuera: &[(String, &str)], filas: &[Fila]) -> String`, sin E/S y sin `ahora`; todo de `diario.eventos`, `Plan.fuera` (`planificar.rs:18`) y `Fila.{rondas,tokens}` (`fila.rs:52-54`). Secciones: cabecera con recuentos (tareas, integradas, apartadas, fuera, pendientes); terminadas (rondas, PR/sha, tokens; de los `integrada` con `pr`); apartadas (cada apartada con motivo distinto de `depende-de-apartada`, seguida de sus dependientes: los `apartada` consecutivos con `depende-de-apartada` de la transaccion unica de `apartar_o_parar`, `mod.rs:756-764`); las que no entraron (`fuera`); paradas (`parada`; `presupuesto-de-lote` no aparece, D-d5); reanudaciones (`reanudado`) y reconciliadas (`integrada` con `motivo: reconciliada`); totales (tokens = suma de `filas`; tiempo de `lanzado_en`, `diario.rs:226`, a la fecha del ultimo evento); cuatro lineas «no disponible» (D4): hallazgos sin corregir → TASK-058b, contra develop → F2-6, interferencias, `ajeno-aceptado`.
3. **`Lote::filas_del_lote(&self) -> Vec<Fila>`** en `mod.rs`: una llamada a `self.vista.rutas()` y `metricas::fila("", &Documento::Formato2(..), &informes_de(&rutas, &t.id))` por tarea de `diario.tareas`.
4. **PR final**: `final_` (`mod.rs:916-928`) cambia la lista `- {id}` por `informe(diario, &self.plan.fuera, &self.filas_del_lote())` (revoca la Dc3 de TASK-087b, D-e1); el titulo no cambia. Compone sobre una copia del diario con las reconciliadas de la misma llamada anadidas en memoria (patron de `integradas_con`, `mod.rs:290`).
5. **`tc2 lote --informe`**: `Pedido.informe` (lo lee `pedido_de`, `mod.rs:123`); `pub fn informe_en(e, p) -> (Informe, Option<String>)` hace `Lote::nuevo` y nada mas (ni `paso()`, ni `con_progreso`, ni `conectar`); sin diario, `rechazada motivo=sin-diario`. En `lib.rs`, el despacho de `lote::NOMBRE` (linea 201) desvia `--informe` a `orden_lote_informe` con el patron de `orden_estimar` (`lib.rs:701-720`): linea de contrato y, sin `--json` y con exito, el texto a stdout.

Orden: 1 → 2 → 3 y 4 → 5. Dependencias: `lote::informe` → `lote::diario` y `metricas::Fila`; `metricas` no conoce `lote`. Coste: `filas_del_lote` solo en `final` y `--informe` (≤100 filas, un `rutas()` en memoria); nunca `fuente::filas`.

## Reutilizacion (Regla 4D)

- `metricas::{fila, Fila}` (rondas via `ronda_de_informe`, tokens); no se reparsea ningun nombre de informe.
- `metricas::fuente::filas`: se extrae `informes_de` y lo comparten las dos llamadas (buscado `revision/` en `metricas/` y `lote/`: no hay tercera lista).
- `Diario::{apartadas, lanzado_en}`, constantes `INTEGRADA`, `PARADA`, `REANUDADO`, `APARTADA`, `crate::fecha::segundos_de`.
- `Plan.fuera` tal cual (no `fuera_con_apartadas`, `mod.rs:300`, que las mezcla).
- Despacho con texto tras la linea: patron de `orden_estimar`.
- Doble `Ci::abrir_pr` de `tests/lote.rs:89`: se guarda el cuerpo.
- Nuevo: `informe.rs` (nada compone el informe del ADR; en `metricas` lo acoplaria al diario) y `Fila::tokens_total()` (la suma de las 3 fases, `mod.rs:344-348`, solo vive dentro de `gasto_del_lote`; se saca a `fila.rs` y la usan los dos sitios).

## Lo que el rol no cubrio

- C1: formato exacto del texto (titulos, orden de secciones, mencion del evento `presupuesto`) es de dominio; atribuir dependientes por contiguidad es lectura del codigo de la parte b, no regla verificada.
- C2: texto en español fijo o por i18n (D-e3).
- Sin roles de riesgos ni testing.

## Riesgos aceptados y que los contiene

- **Reconciliadas de la misma llamada** (arquitectura): `final_` compone sobre una copia del diario con esos eventos en memoria.
- **El PR final no sale en su propio cuerpo** (arquitectura): `pr-final` se anota despues de abrirlo; `--informe` si lo muestra.
- **`--informe` se salta la guarda D2a** (arquitectura): solo lectura, nunca `conectar` ni escribe; el test de C2 comprueba el diario sin cambios (D-e2).
- **Dependientes por contiguidad** (arquitectura): el diario solo lo escribe la transaccion del CLI.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- **C1**: `informe::tests::secciones_y_cifras` (2 integradas, 1 apartada con 1 dependiente, 1 parada, 1 reanudado, 1 reconciliada, un `fuera` y filas; mut.: omitir dependientes, sumar solo `tokens[2]`); `informe::tests::reconciliada_y_no_disponible` (mut.: listar la reconciliada entre las terminadas con PR, quitar la linea «no disponible» de TASK-058b); `fuente::tests` existentes sin cambios (mut.: `informes_de` sin el filtro `!n.contains('/')`).
- **C2**: `tests/lote.rs::pr_final_lleva_informe` (el doble guarda el cuerpo; mut.: `final_` con la lista `- {id}`); `tests/lote.rs::informe_sin_dar_paso` (mut.: `informe_en` llama a `paso()`: aparece `empezada` o se crea `lote/<nombre>`); ampliar `pedido_y_guarda_de_persona` (mut.: `--informe` cae en `resto` y da `id-invalido`).
- **C3**: `informe::tests::puro_e_idempotente` (dos llamadas iguales, y filas en otro orden dan el mismo texto; mut.: `fecha::ahora()` en el total, o recorrer las filas en su orden en vez del de `diario.tareas`).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decididas con la opcion recomendada (consigna de Carlos para la cadena):
- D-e1 (a): el cuerpo del PR final lista tambien apartadas y las que no entraron, en sus secciones (revoca la Dc3 de TASK-087b).
- D-e2 (a): `tc2 lote --informe` no pasa la guarda de credencial de la persona (solo lectura, sin plataforma).
- D-e3 (a): el texto del informe en español fijo, como el `final_` de hoy.
