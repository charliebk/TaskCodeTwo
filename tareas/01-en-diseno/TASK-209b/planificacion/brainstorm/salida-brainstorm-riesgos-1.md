# Brainstorm — TASK-209b, rol riesgos (ronda 1)

- Rol: `brainstorm-riesgos`
- Agente: ad9a61785af7908b6

## Riesgos, de mayor a menor dano

- Informe local viejo leido como verde del head actual: una correccion commiteada despues de `review --informe`, o un informe de la ronda anterior — `auto` emite `merge-pr hallazgos=verde` sobre un commit sin revisar — `auto` solo acepta `ok`/`fallo` en local si el `sha` del `revision-ia-<sha12>.json` (`origen=local`) es el head actual de la rama; si no, vuelve a delegar.
- El lote integra en local sin la persona: `lote/paso.rs::tras_auto` (145-157) traduce `merge-pr` + `hallazgos=verde` + `pr` + `sha` a `TrasAuto::Integrar` — si `auto` en local emite esa linea completa, el lote mergea solo, contra «en local mergea la persona» — decidirlo explicito: linea de `auto` en local que el lote no traduzca a `Integrar`, o lote que rechace `modo_revision: local`.
- Bucle infinito de delegacion: `review_en` sin `--informe` en `Local` da `revision-ia=local` sin clave `hallazgos` (`revision/mod.rs:515-549`) — cada pasada ve `("local", None)` y vuelve a delegar aunque el informe ya este guardado — tras `review`, `auto` lee el informe del head en la rama de estado y no fia la decision a la linea.
- `local` como comodin a verde: un patron `("local", _)` hacia `ok`, o `None`/`sin-leer` como verde — `local` sin informe del head = `Delegar(Local)`; el informe pasa por las mismas ramas que el de CI; cualquier otro caso para (`hallazgos-sin-leer`).
- El modo leido por dos sitios: si `auto` llama a `revision::modo` por su cuenta y la config es ilegible, `review` cae a `Ci` sin origen (`mod.rs:414-418`) y `auto` puede creerse en `Local` — la unica senal es `revision-ia=local` de `review`; error de config nunca da `Local`; `Ci` sin origen sigue en `sin-revisor` -> `Detener`.
- La ronda cae a 0 y el tope de rondas no salta: `auto/mod.rs:357` hace `unwrap_or(0)` y en local la linea no trae `ronda` sin informe — tomar la ronda del informe local guardado y parar si no se lee.
- Consumidores de `delegar=` que no conocen el valor nuevo: skill `auto`, la del lote y los tests de la vineta (`auto/mod.rs:431`) — el agente improvisa y puede mergear con `gh` — la skill dice textualmente «ejecuta `tc2 hallazgos veredicto` y `tc2 review --informe`; nunca merges», y se buscan todos los consumidores de `delegar=`.

## Puntos sin retorno

- Un merge del PR hecho por el lote o por un agente con un informe local obsoleto: solo revert manual.
- El `revision-ia-<sha12>.json` con `origen=local` escrito en la rama de estado: historial de git.

## Descartado a proposito

- Proceso que muere entre el push y `GuardarRevision`: la siguiente pasada vuelve a delegar.
- Dos `auto` a la vez: mismo `sha`, la transaccion de estado serializa.
- `finish` en local: es de TASK-209c; hasta entonces sigue fallando con `puertas-sin-origen`.

## Desacuerdos previstos

- Con dominio/arquitectura: el informe delegado lo produce un agente revisor distinto del implementador, y la skill lo dice.
- Con arquitectura: se queda intacto un test de `ci` sin `revisor_id` que termina en `rechazada detener sin-revisor` (`tests/auto.rs:383`) y se anade otro para `local`.
- Con arquitectura: el lote en local no se resuelve «de paso»; o se prohibe, o se fija por escrito quien integra.

## Suposiciones no verificadas

- Que `Delegado::Local` lleve a un agente a ejecutar `review --informe` y que `auto` relea despues el informe (mirar `plugin/skills/auto/SKILL.md`).
- Que exista un lector del informe por head en la rama de estado reutilizable (puerta 4D de `ciclo/operacion.rs:328-343`).
- Que tras un merge a mano `auto` en `en-revision` vuelva a llamar a `review` e intente reabrir el PR (`fase.rs:94-101`).
- Si la integracion del lote en `lote/*` cuenta como «merge del agente» (pregunta de dominio).
