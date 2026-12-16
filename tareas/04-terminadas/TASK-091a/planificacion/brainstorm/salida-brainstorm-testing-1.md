# Brainstorm — TASK-091, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: a4be94cea5b3d515b (sonnet)

## Comprobabilidad del enfoque

El criterio «PR del lote, informe y ninguna integración en rojo» se puede comprobar desde fuera con cuatro observables:

- el diario `lotes/<nombre>.yml`;
- el informe;
- el PR del lote;
- `git log --first-parent` de `lote/<nombre>`, en el que cada commit tiene como primer padre otro commit del lote.

Lo que no es reproducible son las «10 tareas reales desatendidas por la noche»: es una ejecución única y se prueba solo una vez.

## Pruebas que hacen falta

- **Reproducible, ampliando lo que ya existe.** `crates/tc2/tests/lote.rs` usa un repo bare local con dobles de la forja. Se amplía a 10 tareas, con una en rojo, una con CRÍTICO y una dependiente.
  - Asevera: el primer padre de cada merge es el anterior, las apartadas no están en la rama y el PR trae el informe.
  - Falla si: `integrar_en_lote` salta la comprobación de verde, o si se invierte el orden de integración.
- **Aseveración sobre el diario en los tests que ya existen.** `nunca_integra_en_rojo_ni_sobre_ajeno` y `rojo_aparta_con_dependientes_y_sigue` cubren el rojo; se añade que, tras un rojo, la tarea consta como apartada en el diario con su motivo y sus dependientes. Antes hay que leer qué asevera hoy cada una, para no duplicar.
- **Mutación obligatoria.** Con la puerta forzada a verde, `nunca_integra_en_rojo_ni_sobre_ajeno` tiene que ponerse roja; si no, es un disfraz.
- **E2E real contra `charliebk/taskcodetwo-e2e-github`.** Un lote de 2 o 3 tareas triviales, con `#[ignore]` salvo que estén las variables `TC2_E2E_*`.
  - Asevera: existe el PR real del lote contra `develop`, su cuerpo trae el informe y `git log --first-parent origin/lote/<n>` coincide con el diario.
  - Coste: el agente se sustituye por un script determinista, así que no gasta API.
- **Ejecución única de 10 tareas, con evidencia en `evidencia/` de la tarea.** Se guardan el diario, el informe, la URL del PR y el primer padre de la rama.
  - Se miden el tiempo, los tokens y las apartadas con su motivo.
  - «Ninguna integración en rojo» se comprueba con el SHA y el estado verde de cada integración.
- **Informe de la mañana.** Cada cifra se contrasta con el diario y con git; parte ya la cubren `pr_final_lleva_informe` e `informe_sin_dar_paso`.

## Lo que se rompe de lo existente

Nada en `lote.rs` mientras solo se añadan casos. Si hacen falta parámetros nuevos en `Fixture`, se cambian las firmas sin relajar ninguna expectativa.

## No cubierto a proposito

- La calidad del trabajo del agente, que no es determinista.
- `finish` con `regla-4d-sin-informe`, `identidad` y `approve`: exigen a la persona o el workflow que falta (N4). En el E2E, el lote se prueba hasta el PR y no se llama a `finish`.
- El coste real en tokens en CI, que violaría «sin gasto extra».

## Coste de mantenimiento

- `lote.rs` pasa de 1300 líneas con dobles: si cambian `auto` o la forja, hay que tocarlo entero.
- El E2E envejece con la API de GitHub y con el estado del repo, y exige limpiar entre ejecuciones.

## Desacuerdos previstos

- **Con arquitectura:** el lote se prueba hasta el PR, sin `finish`. Simular el cierre con un doble sería probar el doble.
- **Con riesgos:** el E2E contra GitHub se limita al camino feliz y a un rojo. El resto de casos límite van en repo bare local.

## Suposiciones no verificadas

- Que `tc2 auto` expone los tokens de cada tarea.
- Que el diario guarda el motivo del apartado y las dependientes.
- Que los dobles de `lote.rs` reproducen GitHub de verdad.
- Que los E2E existentes usan `#[ignore]` o una guarda por variable.
- Que los tests de `lote.rs` aseveran lo que dicen sus nombres: solo se han leído los nombres.
