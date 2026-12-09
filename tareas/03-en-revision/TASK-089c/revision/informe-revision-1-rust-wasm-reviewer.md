# Informe de revision — TASK-089c (ronda 1)

- Commit revisado: 8f45b48a91a61976160bd3416e11509b42e00cf2
- Revisor: rust-wasm-reviewer
- Veredicto: cambios-solicitados

Veredicto propuesto por el revisor: aprobada-con-correcciones.

## Hallazgos

| ID | Severidad | Clase | Origen | fichero:linea | Descripcion | Estado |
|----|-----------|-------|--------|---------------|-------------|--------|
| IMP-1 | IMPORTANTE | test que seguiria verde con el comportamiento revertido | implementacion | crates/tc2/src/metricas/mod.rs (`orden`: `let de_version = de_version(&filas, v);`) | El criterio 1 solo se prueba sobre el helper. El cableado `orden` -> `salida_informe` no lo cubre ningun test: con `filas.clone()` en vez de `de_version(..)` (M3), lib (45) e integracion (6) siguen en verde. El plan prometia comprobarlo en el test de integracion de `--informe`. | corregido |
| MEN-1 | MENOR | test debil | implementacion | mod.rs (`bloque_acierto`, `"total": total`) | M9 (`"total": 0` fijo) sobrevive: ningun test usa escapados distintos de 0. | corregido |
| MEN-2 | MENOR | test debil | implementacion | mod.rs (`salida_informe`, `push('\n')` antes del bloque) | M8 (sin el salto de linea) sobrevive; solo afecta al formato. | aceptado |

## Estado de los hallazgos

- IMP-1: corregido en fa75fad2. El filtro de version pasa dentro de `salida_informe`, que recibe las tareas de todas las versiones, y `acierto_del_informe_solo_con_su_version` pasa por ella; M3 (sin el filtro) sale en rojo.
- MEN-1: corregido en fa75fad2. El mismo test usa escapados distintos de 0 en las dos versiones; M9 sale en rojo.
- MEN-2: aceptado (MENOR, solo formato): la linea en blanco separa las tablas en GFM; no compensa un test de formato.

## Reproduccion

- Clon en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-089c-r1-rust` con `CARGO_TARGET_DIR` propio; borrado al terminar.
- Tests: lib `metricas` 45 passed; `--test metricas` 6 passed. fmt y clippy limpios.
- Binario sobre el repo:
  - `--informe 0.20.0`: `peor=revisora:rust-wasm-reviewer:revision:016/fix/-`, n=21 frente a 82 en `--acierto`.
  - `--informe 0.19.0`: `sin-datos-suficientes`.
  - `--json`: `acierto` con 24 conjuntos.
  - `9.9.9`: rechazada, codigo 3.
  - `--informe --acierto`: uso.
- Mutantes:
  - muertos: M1, M2, M4, M5, M6, M7 y M10;
  - sobreviven: M3 (IMP-1), M8 (MEN-2) y M9 (MEN-1).

## Revisado sin hallazgos

- La extraccion a `bloque_acierto` no cambia la salida de `--acierto`.
- El filtro de version coincide con el de `informes_de`.
- Sin `unwrap`.
- Los tests nuevos distinguen el comportamiento.

## Regla 4D

- Duplicacion, Desviacion y Diluvio: cumplen.
- Disfraz: IMP-1.

## Lecturas fuera del contexto permitido

`crates/tc2/tests/metricas.rs` (caso `--informe`), para comprobar el plan de pruebas.
