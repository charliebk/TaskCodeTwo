# Informe de revision — TASK-067b (ronda 1)

- Commit revisado: b49a8e6036be2060c85f73c707378540e835c044
- Revisor: code-quality-reviewer (agente general-purpose, sonnet, clon propio)
- Veredicto: cambios-solicitados

## Hallazgos

| ID | Severidad | Estado | Fichero | Origen |
|---|---|---|---|---|
| H-1 | IMPORTANTE | corregido | crates/tc2/tests/seguridad.rs, adenda, casos.json | implementacion |
| H-2 | MENOR | corregido | docs/adr/F1-8-seguridad-modelo-de-amenazas.md (fila SEG-04) | implementacion |
| H-3 | MENOR | corregido | crates/tc2/tests/terminar.rs | implementacion |
| H-4 | MENOR | corregido | tareas/.../TASK-067b/tarea.md (criterio 2) | especificacion |
| H-5 | MENOR | corregido | crates/tc2/tests/comun/catalogo.rs (ACTIVOS) | implementacion |

### H-1 — SEG-08 promete `revisoras` y `tope_rondas` y no los comprueba
Igual que H1 del revisor de Rust: corregido con `seleccion.dominios_extra` en la base (la mutacion de `revisoras` da rojo). `tope_rondas` no lo lee ninguna de las tres ordenes: la adenda lo dice en «lo no comprobado».

### H-2 — la fila SEG-04 decia «`verificar` no lee la config»
Corregido: `verificar` rechaza la config del PR por la clave 0.16, sale con codigo distinto de 0 y nombra `comando_sincronizacion`.

### H-3 — SEG-09 verifica poco
Asercion `falta=aprobacion` exacta y comprobacion del cuerpo falso escrito. Que la falsificacion no influya queda anotado en la adenda.

### H-4 — criterio 2
Corregido a «sale esperando».

### H-5 — `ACTIVOS` perdia `A6` y `A7`
Restaurados; solo se anade `A8`.

## Reproduccion
Clon propio en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-067b-rev-calidad`, borrado. Tests verdes; mutaciones de `carril`, `plan` y `evaluar` en rojo; la de `revisoras` sobrevivia (H-1). Sin E2E de red.

## Regla 4D
- Duplicacion: sin hallazgo.
- Desviacion: H-5 (borde).
- Diluvio: sin hallazgo.
- Disfraz: H-1 y H-3.
