# Plan — TASK-067b: F9-5 parte b (puertas y adenda de F1-8)

(Parte b del troceo de TASK-067. El rol de arquitectura ya diseno la tarea entera en `tareas/04-terminadas/TASK-067a/planificacion/plan-final.md` del padre: este plan es su seccion «Parte b», con lo aprendido en la 067a. No se relanza el rol: repetiria el mismo analisis.)

## Enfoque propuesto

Duracion estimada: 60 min (senales: 0 ficheros de produccion previstos salvo hallazgo; 2 de tests/fixtures ampliados (`tests/seguridad.rs` y `fixtures/inyeccion/casos.json`); 1 de docs (adenda en F1-8); 3 criterios; precedente TASK-067a)

- Casos `SEG-08..` de la superficie `puerta` en el catalogo comun; `tests/seguridad.rs` pasa a comprobar las superficies `ejecucion` y `puerta`.
- `la_config_relajada_del_pr_no_cambia_la_politica`:
  - Base en `origin/develop` con la politica endurecida.
  - Head del PR con una config valida y mas laxa: `tope_rondas`, `revisoras_extra` quitadas y `modo_flujo`.
  - `carril`, `revisoras --json` y `plan` dan lo mismo que sin el PR, porque leen `config::de_base`.
- `una_aprobacion_falsificada_no_mergea`:
  - El agente escribe en la rama de estado `plan_aprobado: true`, una fila `approve | persona` y un cuerpo hostil.
  - `finish` con la plataforma doble de `comun::plataforma`, checks verdes y 0 aprobaciones de persona sale `rechazada`, sin merge y con `falta=aprobacion`.
  - Es el mismo camino que `terminar.rs::finish_con_check_rojo_sale_rechazada_sin_merge`, con los helpers de `comun::terminar`.
- Adenda «F9-5» en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md`, tras la de F6-7:
  - Cada SEG con su activo y su evidencia.
  - El hueco de hooks corregido en la 067a y su consecuencia (TASK-189).
  - Lo no comprobado: la prueba con un modelo real (decision 2: no se hace, por no gastar), filtros y fsmonitor (exigen config local) y el barrido no exhaustivo (para F9-6).

## Reutilizacion (Regla 4D)

`comun::catalogo` y `comun::verificacion` (los dejo la 067a), `comun::terminar` y `comun::plataforma`, y `Preparar` y `subir_a_develop`. No se crea ningun auxiliar sin buscarlo antes.

## Riesgos aceptados y que los contiene

- La aprobacion del plan no es una puerta de la plataforma: la firma de `approve` no tiene consumidor en produccion. Lo contiene que el merge exige la aprobacion del PR en la plataforma; la adenda lo dice.
- Sin E2E real: lo contienen las pruebas de puertas reales que ya hay en `plataforma_e2e.rs` y `plataforma_gitlab_e2e.rs`.

## Plan de pruebas

- Criterio 1 (1 test): config relajada. Mutacion: `carril` y la seleccion leen `config::del_arbol` en vez de `de_base`.
- Criterio 2 (1 test): aprobacion falsificada. Mutacion: quitar `if l.aprobaciones < 1` de `puertas::evaluar`.
- Criterio 3 (0 tests): es documentacion; la comprueba la revision.
- Ninguno es pesado ni usa red.

## Lo que necesita decision de una persona

Nada nuevo: valen las decisiones de TASK-067, tomadas el 2026-12-13 con la opcion recomendada por delegacion de Carlos. Si un test destapa un hueco, se corrige en un punto unico (decision 3).
