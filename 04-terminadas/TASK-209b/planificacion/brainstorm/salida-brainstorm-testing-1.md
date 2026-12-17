# Brainstorm — TASK-209b, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a92e25a6e2affdb96

## Comprobabilidad del enfoque

Si, desde fuera: la linea de `auto` (`delegar=`, `motivo=`, `hallazgos=`) con el bucle de `tests/auto.rs`, git real y la plataforma doble. Hueco hoy invisible: `review` en `Local` sin `--informe` da `revision-ia=local` sin `hallazgos` aunque el head ya tenga informe local (`tests/revision.rs:887-892`); sin senal, `auto` delegaria `Local` sin fin. Solo una prueba de bucle lo ve.

## Pruebas que hacen falta

- Bucle E2E en `local` de `planificada` a `merge-pr` (`implementacion`, `local` rojo, `correccion`, `local` verde, `merge-pr`, sin `sin-revisor`) — `Bucle::correr` con `modo_revision: local` y agente doble que ejecuta `review --informe` con `veredicto_local` — rojo si se quita el brazo `"local"` de `tras_review` o si se delega `Local` con el head ya revisado (se agotan las 20 iteraciones).
- Repetir `auto` en `merge-pr` con informe local verde sigue en `merge-pr` y no delega `local` (como `auto.rs:328`) — rojo si el head revisado no se reconoce.
- `sin_revisor_para` renombrado (p. ej. `sin_revisor_en_ci_para`), con `CONFIG_SIN_REVISOR` (modo `ci`) y `detener motivo=sin-revisor` — rojo si `"local"` es comodin o `sin-revisor` se trata como `local`.
- Filas nuevas en `tabla_tras_review` (unitario de `auto/mod.rs`): `("local", None)` -> `Ok(Delegado::Local)`; `("local", verde|rojo|tope|incompleta|raro)` igual que `ok`/`fallo` — ampliar la tabla existente (4D).
- `Delegado::Local`: `nombre()=="local"` y `fase()==Review`, en la tabla de `fase.rs::paso_por_estado`.
- Vineta `delegar=local` en `plugin/skills/auto/SKILL.md` que nombre `tc2 review --informe`, como `skill_auto_pide_la_autorrevision_al_implementador`.

## Lo que se rompe de lo existente

- `tests/revision.rs:887-892`: si `review` pasa a leer el informe local del head, la expectativa incluye `hallazgos=`; legitimo solo si se justifica en la prueba.
- `auto.rs::sin_revisor_para`: se renombra y limita a `ci`; su asercion no cambia.
- Comentario de modulo `auto.rs:10` y doc de `tras_review`: se precisan a `ci`.
- `panic!("delegar desconocido")` de `auto.rs:242` y `lote.rs:379`: `auto.rs` necesita brazo `local`; el panic se conserva.

## No cubierto a proposito

- La calidad real de la revision local por un modelo (sin gasto; el agente es un doble).
- `local` en `lote` (`lote/paso.rs:211`): fuera de la 209b.

## Coste de mantenimiento

`tras_review` empareja cadenas (`"ok" | "fallo"`); anadir `"local"` en cada brazo triplica literales: conviene un clasificador unico de «informe leido». El bucle E2E acopla `auto.rs` a las fixtures de `hallazgos`.

## Desacuerdos previstos

- Con arquitectura: la senal de «head ya con informe local» tiene que estar en la linea de `review`/`auto`; contar iteraciones no merece mantenerse.
- Con riesgos: `fallo` y rojo en `local` se prueban en la tabla, sin otra E2E.

## Suposiciones no verificadas

- Que `veredicto_local` sirva para un verde (`respuesta-menor.md`).
- Que `informe_de` no exija que los ficheros del informe casen con el diff de la tarea.
- Que `veredicto_local` no este ya compartido; moverlo a `tests/comun` (4D).
- La suite: `cargo xtask verificar --perfil rapida`.
