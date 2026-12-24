# Brainstorm de riesgos, TASK-236, ronda 2

Base comprobada: `develop` 964db9ce. El worktree `.taskcodetwo/worktrees/TASK-236` (db55fca8) no tiene diferencias con 964db9ce. Para leer el repo E2E (`charliebk/taskcodetwo-e2e-github`) solo se usó `gh api` en GET.

## Lo que el plan de la ronda 1 da por bueno y ya no vale

Se miró contra 964db9ce y contra el estado actual del E2E.

- **La política 33943 ya no existe.** `tareas/TASK-255/tarea.md:82` dice «Politica 33943 borrada con permiso de Carlos; quedan 0 politicas». La adenda de TASK-255 en `docs/adr/F1-8-seguridad-modelo-de-amenazas.md:1205` dice lo mismo («la 33943 del E2E, que se borra»). Por tanto, el criterio 2 («con la politica 33943 intacta») y el paso C2.2 del plan («antes y después, la política 33943 sin cambios») no se pueden cumplir tal como están escritos.
- **El llamador del E2E ya no es `@ad81e38c`.** En `main` (la rama por defecto del E2E) y en `develop` el llamador es `workflow_run` y apunta a `carril.yml@a5197c0f315938565423df45b042e0c1acd4c0a3`. Además, el E2E tiene 0 rulesets y ningún PR abierto.
- **Las líneas de `carril.yml` que cita el plan se han movido.** Las del plan son de dfa8b4df:

  | Qué | El plan dice | En 964db9ce |
  |---|---|---|
  | «Carril efectivo» | l. 138-181 | l. 134-177 |
  | Condición de verde | l. 160 | l. 156 |
  | `publicar` | l. 183-220 | l. 179-229, con el bloque `motivo-rojo` en l. 213-223 |
  | Validación del head | l. 127-129 y 204-206 | l. 123-125 y 201-203 |
  | `\|\| echo` de la rama de estado | l. 136 | l. 132 |
  | Delimitador | l. 173-181 | l. 169-177 |
  | Cabecera | l. 18-19 | l. 19-20 |
  | `calcular` | l. 64-137 | l. 57-177, con `if: inputs.motivo-rojo == ''` en l. 61 |

- **Las líneas de `xtask/src/workflows.rs` también se han movido.**

  | Qué | El plan dice | En 964db9ce |
  |---|---|---|
  | `lint_carril` | 628 | 646 |
  | `la_concurrencia_es_por_pr_o_ref` | 2049 | 2083 |
  | Sección «Check carril» | 3527 | 3859 |
  | `el_workflow_del_carril_pasa_el_lint` | 3535 | 3867 |
  | `el_check_carril_falla_cerrado` | 3608 | 3948 |

  Hay un perfil nuevo, `LLAMADOR_CARRIL`, en l. 481.
- **`docs/ci/carril.md` cambió entero.** Las l. 9-32 y 57-61 que cita el plan ya no corresponden. «Que hace» está en l. 9-41, «Llamador» en l. 43-115, «Migracion» en l. 117-142 y «Limites» en l. 144-177. La l. 168-170 ya habla del re-run por cambio de base.
- **La salida de riesgos-1 cita `docs/ci/carril.md:43-45` («opened, synchronize, reopened» del llamador).** Ahora el disparo es `workflow_run` de `verificacion`, en l. 45-50 y 166-170.

## Modos de fallo, ordenados por gravedad, con el escenario concreto de cada uno

1. **Verde sin plan al relanzar un run del llamador viejo.**
   - Según la documentación de GitHub, un re-run usa el mismo `GITHUB_SHA` que el evento original.
   - En `workflow_run`, ese `GITHUB_SHA` es el último commit de la rama por defecto en el momento del disparo. Por tanto, el re-run usa el llamador de entonces, con el `uses: ...carril.yml@<sha>` de entonces.
   - Escenario: un consumidor abre un PR de funcionalidad. Su run de `carril` corre con el reutilizable `@a5197c0f`, que no tiene puertas, y da verde. Después se sube el SHA del llamador al de TASK-236. Si alguien pulsa «Re-run all jobs» en ese run, que es justo lo que el plan manda escribir en `docs/ci/carril.md` como salida del verde viejo, vuelve a correr `@a5197c0f` y publica **verde sin plan aprobado**. `puertas.rs` lo acepta: solo mira el nombre y el `integration_id` 15368 (`crates/tc2/src/plataforma/puertas.rs:513`, `:583`).
   - En el E2E pasa lo mismo. El paso C2.2 del plan («Re-run» → verde) solo prueba algo si el run relanzado nació **después** de subir el llamador en `main`.
   - La instrucción de la guía debe decir: relanzar `verificacion` del PR (crea un `workflow_run` nuevo con el llamador actual) o empujar. El re-run de `carril` solo vale si el llamador no ha cambiado desde ese run.

2. **Una release `develop` → `main` sale en rojo para siempre.**
   - Sin tarea, `tipo_de` da `release` (`crates/tc2/src/seleccion/carril.rs:244-256`).
   - La fila de `release` se une con la del carril efectivo, con `plan |= otra.plan` (`crates/tc2/src/carril.rs:304-306` y `351-375`).
   - Si el diff de la release lleva cualquier ruta de funcionalidad o de riesgo alto (`.github/` da riesgo alto, PoC A de F1-10), la política exige plan. `puerta_del_plan`, sin tareas, falta con `sin-tarea` (`seleccion/carril.rs:306-308`). Con 2 o más personas se suma `falta:d6a-sin-imponer` (l. 287-289).
   - El único test de release usa solo `docs/x.md` (`crates/tc2/tests/carril.rs:521-524`), así que esto no lo cubre.
   - Consecuencia: un consumidor que sube el SHA y exige `carril` en `main` no puede integrar ninguna release con código. Falla cerrado, pero no figura entre los riesgos aceptados del plan, que solo nombran hotfix y D6a (plan-final l. 42). O se acepta por escrito, o se cambia la puerta. Decidir cuál es de dominio y de Carlos; aquí se señala dónde se rompe.

3. **El permiso `workflows` para la App 5832411 deja sin efecto el supuesto de F1-8 en el E2E.**
   - F1-8 dice «Toda la superficie que el agente controla en CI no es el YAML (no tiene `workflows`)» (`docs/adr/F1-8-seguridad-modelo-de-amenazas.md:90-91`; A13 en l. 82). D7a de F1-10 descarta expresamente «dar `workflows` al agente» (`docs/adr/F1-10-carriles-y-modo-automatico.md:68`).
   - La App solo está instalada en el repo E2E, así que el alcance es ese repo. Pero el E2E tiene 0 rulesets, y con el permiso nuevo el agente puede:
     - (a) empujar directamente a `main` un llamador de `carril` cambiado (otro SHA, o sin el `uses:`);
     - (b) meter en la rama del PR un workflow `on: pull_request` con `permissions: checks: write` que haga `POST check-runs name=carril conclusion=success`. Lo publicaría la App 15368, la misma que el legítimo, y `filter=latest` se quedaría con el último.
   - Con eso, un «verde» del E2E deja de probar nada si no se ata al run concreto. La evidencia de C2 debe citar el id del check-run, el `details_url` del run, que el run tenga `event == workflow_run` y que su `path` sea `.github/workflows/carril.yml` de la rama por defecto.
   - Si el permiso se queda, hay que escribir la excepción en F1-8 o en una adenda, porque la tabla A13 pasa a ser falsa. Lo más seguro es usarlo solo para subir el SHA y quitarlo después.

4. **El verde depende de `resultado` y no de `puertas`.** Es el modo 1 de la ronda 1 y sigue en pie.
   - Hoy la condición de verde (l. 156) es `codigo=0`, `resultado=ok` y la tarea leída.
   - Hay dos detalles nuevos, vistos en `seleccion/carril.rs`:
     - (a) `rechazada` sale con el código 3 (`tests/carril.rs:506`). Con `set -eu`, la primera pasada tiene que mantener el `|| codigo=$?` (l. 150). Si no, el paso muere y el E2E nunca da verde: falla cerrado, pero el verde sería imposible.
     - (b) La segunda pasada se tiene que decidir por **`claves.aprobaciones` no vacío**, no por «`puertas` es solo `falta:firma-sin-leer`». En una tarea troceada con una parte sin approve salen a la vez `falta:sin-aprobacion` y `falta:firma-sin-leer`, y `aprobaciones` solo se emite si hubo `sin_leer` (l. 177-179, 316-326).

5. **`concurrency` en la raíz del reutilizable: dos supuestos y una trampa.**
   - La documentación de GitHub solo trata `jobs.<id>.concurrency` en los reutilizables. Avisa de que el **mismo grupo en el llamador y en el llamado cancela el llamador**. Hay que cuidarlo en el plan B («si no se aplica, pasa al llamador»):
     - Si el grupo se pone en el llamador del E2E y se olvida quitarlo del reutilizable, el run del llamador se cancela y **no hay check**. Eso deja el PR pendiente, no en rojo.
     - El plan B tiene que mover el grupo, no copiarlo.
   - El plan dice que el run nuevo «espera a que la vieja acabe entera». Con `cancel-in-progress: true` no es así: cancela el viejo. El `publicar` del viejo (`if: always()`, l. 182) puede publicar `carril: incompleto (calcular: cancelled)` (l. 211).
     - El orden suele salir bien porque el nuevo tarda 5-8 min en compilar tc2 (l. 106-112, sin caché) antes de su `publicar`, pero no está garantizado.
     - C2.3 tiene que comprobar con `GET commits/{head}/check-runs?check_name=carril&filter=latest` que el último check-run es del run nuevo.

6. **El SHA del reutilizable puede quedarse huérfano.** Si el E2E apunta a un commit de la rama de TASK-236 y en la revisión hay `amend` o `push --force`, ese SHA deja de ser alcanzable. El `uses:` acabará sin resolverse: `startup_failure` y ningún check. Conviene apuntar al commit final empujado y no reescribir la historia después, o subir el SHA tras el merge a `develop`.

7. **Inyección por el SHA de una aprobación, o un fallo de la API que nadie ve.** Son los modos 3-4 de la ronda 1 y siguen igual.
   - La validación que hay hoy (`case *[!0-9a-f]*|''`, l. 123-125) no exige 40 caracteres. Para los SHA de `aprobaciones` hay que validar `^[0-9a-f]{40}$` de verdad, no copiar el `case`.
   - El `|| echo` de la l. 132 no se debe copiar en el paso de firma.

8. **El GITHUB_TOKEN puede no devolver `committer`.** Es el modo 5 de la ronda 1 y sigue sin verificar. Si sale `null`, da rojo (`falta:firma-no-vale`), no verde.

## Estados intermedios y fallos parciales

- **El job no deja nada a medias.** Lo único persistente que escribe es un check-run; tc2 solo escribe en `$RUNNER_TEMP`.
  - Si muere cualquier paso de `calcular`, `publicar` pone en rojo «incompleto (calcular: failure)» (l. 207-212).
  - Si lo cancela el `concurrency`, queda en rojo «incompleto (cancelled)» hasta que publica el run nuevo.
- **Las dos pasadas de tc2 leen la misma rama de estado.** Es una sola foto, traída en l. 132, así que son coherentes entre sí. Lo que va por la API (las firmas) es en vivo, pero tc2 vuelve a cruzarlo por `sha` (`seleccion/carril.rs:336-347`).
  - Si la persona aprueba después del fetch, sale rojo y hay que relanzar (ver modo 1 para saber cuál).
- **Subida del llamador a medias en el E2E.** Con `workflow_run` solo cuenta el llamador de la **rama por defecto**, que en el E2E es `main` (comprobado). Si se sube `develop` y no `main`, los PR siguen con `@a5197c0f` y no hay puertas. El rojo de C2.1 no saldría y el fallo parecería del yml.
  - Orden: primero `main`, luego `develop`.
- **Permiso `workflows` a medias.** Cambiar los permisos de la App obliga a aceptarlos en la instalación. Hasta entonces, y con los tokens de instalación ya emitidos (1 h), el push a `.github/workflows/` sigue rechazado. Hay que pedir un token nuevo después de aceptar.
- **E2E a medias.**
  - Los PR de prueba quedan abiertos.
  - Las tareas de prueba y sus `approve` quedan en la rama de estado del E2E, que no se borra. Hay que cancelarlas o cerrarlas para que no ensucien el tablero de futuros E2E.
  - El llamador nuevo se queda.

## Compatibilidad hacia atrás

- **Los consumidores que suban el SHA** ven:
  - funcionalidad y riesgo alto en rojo hasta tener el approve y relanzar;
  - hotfix a `main` siempre en rojo (`revision-ia-sin-imponer`, l. 279-281; aceptado por Carlos);
  - la release con código en rojo (modo 2, no aceptado);
  - riesgo alto con 2 o más personas en rojo (aceptado).
- **Un repo sin la lista de personas en la base** falla cerrado con un carril que exija plan: `personas_de_base` devuelve error (l. 285-286). Errata y fix no llegan a leerla (l. 282-283).
- **`tc2-sha` forzado a un tc2 anterior a TASK-235** da rojo por `argumento-desconocido` (l. 98). Falla cerrado.
- **Llamadores con el SHA viejo** siguen como hoy: sin puertas, y en verde con solo el carril. Esto se cruza con el modo 1.
- **Los repos de la 0.16** ya salen en rojo (`docs/ci/carril.md:147-148`).

## Vuelta atrás

- **Llamador del E2E:** se vuelve a `@a5197c0f`, en `main` y en `develop`. **No a `@ad81e38c`.** El llamador actual pasa `motivo-rojo`, y un reutilizable anterior a TASK-255 no declara esa entrada. Un `workflow_call` con una entrada que no se declara no arranca, así que la vuelta atrás a `ad81e38c` dejaría el E2E sin `carril`.
- **Permiso `workflows`:** se quita en los ajustes de la App. Lo que se haya empujado con él a `.github/workflows/` del E2E se queda y hay que revisarlo a mano.
- **No se recrea ninguna política de Actions para «cumplir» el criterio de la 33943.** Recrearla volvería a abrir `pull_request_target`, que la TASK-255 cerró. El criterio se reescribe («sin política de Actions especial y sin tocar ajustes») o lo decide Carlos.
- **En TaskCodeTwo** no hay nada que deshacer: no tiene llamador de `carril`; en `.github/workflows/` solo están `carril.yml`, `ci.yml`, `release.yml`, `revision-ia.yml` y `verificacion.yml`. Revertir el commit basta.

## El riesgo que más me preocupa

El modo 1: el verde sin plan al relanzar un run nacido con el llamador viejo. Es el único fallo de esta lista que da **verde** en lugar de rojo, y la propia mitigación del plan para el verde viejo («Re-run all jobs») es la que lo provoca. Ni el lint ni los tests de xtask lo ven, porque el yml nuevo es correcto: lo que corre en ese re-run es el viejo. La guía tiene que mandar relanzar `verificacion` o empujar, y la evidencia del E2E tiene que usar solo runs creados después de subir el llamador en `main`.
