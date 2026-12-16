# Plan — TASK-091b: lote real de 4 tareas en el E2E (parte b de TASK-091)

(Respuesta del unico rol de brainstorm, arquitectura, volcada por quien orquesta. Con un rol no hay unificador; el plan senala lo que el rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 55 min
(de la rama abierta al cierre con merge; senales: 1 fichero de pruebas, 0 de produccion, 1 criterio; el lote real tarda unos 25-30 min por 4 revisiones IA en serie)

**Premisa corregida (verificado en el codigo):** la roja no se aparta por `sin-verde`/`verificacion-en-rojo`. `auto` solo emite `merge-pr` con `hallazgos=verde` (`auto/mod.rs:405`); con `rojo` delega `correccion` mientras `ronda+1 <= tope` (`auto/mod.rs:407`, `carril.rs:489`) y luego para con `tope-de-rondas` -> `Apartar("tope-con-bloqueantes")` (`lote/paso.rs:87`). La dependiente: `depende-de-apartada`.

**Rojo lo mas determinista posible:** `revision-ia` corre al terminar `verificacion`, en verde o en rojo; el informe de verificacion entra en el prompt y un hallazgo con `paso_rojo` no se cierra mientras el paso siga rojo (`hallazgos/mod.rs:1018`). La implementacion de R cambia `scripts/verificar.sh` (hoy un stub que escribe el informe en verde, comprobado con `gh api`) para que escriba `resultado: rojo` con un paso rojo y salga con error, y su correccion lo deja igual: ronda 1 y 2 en rojo, tope 2 (`config/mod.rs:351`), apartada. Lo no determinista: que el modelo levante el hallazgo en la ronda 1.

Orden:
1. Extraer de `lote_real_contra_github` (`plataforma_e2e.rs`) el preambulo, el conductor del lote y la comprobacion de merges y checks a helpers del mismo fichero; la prueba de 196b los llama sin cambiar lo que asevera (`cargo test --no-run`).
2. Prueba hermana `#[ignore]` `lote_real_aparta_roja_y_dependiente`: A y B verdes, R roja, D con `--dependencia R`; `tc2 lote A B R D --nombre e2e-<marca>`.
3. Asertos: PR final `lote/<n>` -> `develop`; 2 merges en el primer padre (A y B) con `revision-ia` de la App 5846307 `success` y titulo `revision-ia: verde (ronda=`; en el diario `lotes/<n>.yml` de la rama de estado, R `apartada` con `tope-con-bloqueantes` y D con `depende-de-apartada`, sin `integrada`; cuerpo del PR final con el informe (`integradas: 2`, apartadas 2).
4. Ejecutarla una vez contra el E2E, log en `evidencia/`, ids de check-runs en el Resultado. `Limpieza` cierra PR sin merge y borra ramas.

Rulesets y politica de Actions (TASK-205): el lote no necesita ninguno (`integrar-en-lote` hace su CAS; `verificacion` es `pull_request` y `revision-ia` `workflow_run`).

## Reutilizacion (Regla 4D)

- Tal cual: `Arnes`, `Limpieza`, `agente_app`, `agente_git::clonar` e `identificar`, `comun::{correr, hasta_no_agotada, valor}`.
- Se extrae, no se copia: el bucle que obedece a `tc2 lote` (`conducir_lote`, con un parametro para el contenido por tarea y fase), el recorrido del primer padre y el aserto del check (`merges_del_lote`, `revision_verde`) y el preambulo (`preparar_lote`).
- Diario: patron `fetch` de `tc2::estado::RAMA` + `show FETCH_HEAD:<ruta>` de `tests/agente_git/equipo.rs:89`.
- Nuevo: solo la prueba hermana y el contenido de la roja. Produccion intacta.

## Lo que el rol no cubrio

- Que el modelo de verde a A y B y rojo a R en la ronda 1 (riesgos).
- Modos de fallo de `tras_auto`/`tras_review`; flakiness de GitHub y de la suscripcion.

## Riesgos aceptados y que los contiene

- El modelo da verde a R: el aserto `merges == 2` falla, sin falso verde; un relanzamiento como mucho (D3).
- El modelo da rojo a A o B: le queda una ronda; si se aparta, falla y se documenta.
- La extraccion cambia lo que comprueba la prueba de 196b: la hermana ejercita los mismos helpers con asertos mas estrictos; la de 196b no se relanza (coste).
- Coste: unas 4 revisiones de la suscripcion; sin API de pago.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1: 1 test, `lote_real_aparta_roja_y_dependiente` (`#[ignore]`, E2E real, pesado). Mutaciones que lo pondrian rojo (`efecto("tope-de-rondas")` -> `Parar`; sin `arrastrar`; `rojo` -> `merge-pr`) no se corren contra el E2E por coste; las mata el doble de 091a.
- Regresion de la extraccion: `cargo test -p tc2 --test plataforma_e2e --no-run` y clippy `-D warnings` (con `rtk proxy` y su codigo de salida).

## Lo que necesita decision de una persona

1. Inyeccion del rojo: (a) R rompe `scripts/verificar.sh` en su rama e incumple su criterio (recomendada); (b) solo incumplir el criterio.
2. Tope de rondas: mantener 2 (recomendada).
3. Si el modelo no da el rojo esperado: un unico relanzamiento; si vuelve a fallar, se documenta (recomendada).
4. Motivo `tope-con-bloqueantes` en vez de `verificacion-en-rojo` (recomendada; `sin-verde` queda como defensa).

## Decidido (2026-12-16, modo automatico)

Las cuatro con la opcion recomendada, por la regla de la cadena («escoge la recomendada»). Plan de 55 min: no se trocea.
