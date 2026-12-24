# Brainstorm dominio — TASK-236, ronda 2

Rol: `brainstorm-dominio`. Comprobado contra `develop` 964db9ce (repo principal) y, en solo lectura con `gh api`, contra el repo E2E `charliebk/taskcodetwo-e2e-github`. El plan de la ronda 1 (`plan-final.md`) se escribió sobre dfa8b4df y **parte de un E2E que ya no existe**: lo señalo donde toca.

## Vocabulario e invariantes que el enfoque tiene que respetar

### Lo que ha cambiado desde la ronda 1 (hechos, no opiniones)

- **La política 33943 ya no existe.** TASK-255 la borró con permiso de Carlos: «Politica 33943 borrada con permiso de Carlos; quedan 0 politicas» (`tareas/TASK-255/tarea.md`, `## Resultado`, Evidencia). La adenda de F1-8 dice lo mismo: «la 33943 del E2E, que se borra» (`docs/adr/F1-8-seguridad-modelo-de-amenazas.md:1205`). El criterio 2 («con la politica 33943 intacta») ya no se puede cumplir al pie de la letra. Lo que quería decir en su día era «sin tocar los ajustes de Actions del E2E» (`tareas/TASK-180b/planificacion/brainstorm/salida-brainstorm-riesgos-1.md:25`: borrarla era el punto sin retorno de la TASK-205). Hoy el equivalente fiel es **«sin política de Actions especial (0 políticas) y sin rulesets nuevos»**.
- **El llamador del E2E ya no es `pull_request_target @ad81e38c`.** En `main` y en `develop` del E2E está el llamador `workflow_run` de `verificacion` que fija `carril.yml@a5197c0f…` (leído con `gh api …/contents/.github/workflows/carril.yml?ref=main|develop`). La rama por defecto del E2E es `main`, el repo es público, hay **0 rulesets** y `personas.yml` de `develop` tiene **una sola persona** (`charliebk`, id 11063961).
- **`workflow_run` solo corre el llamador de la rama por defecto** (`docs/ci/carril.md:119-126`). Subir el SHA en `develop` del E2E no cambia nada: la puerta nueva se activa cuando el SHA nuevo llega a **`main`** del E2E.
- **`carril` solo se recalcula con cada run de `verificacion`, es decir, con cada push.** Ya no se relanza con cada review ni con cada edición de la descripción. F1-8 lo deja como restricción heredada por la TASK-180b: «no puede basar sus puertas (plan aprobado…) en `carril` sin un refresco que no dependa de un push (re-run del run de `carril`, otro disparador o relanzarlo desde `tc2 finish`)» (`F1-8…md:1246-1256`). En esta parte b, el «límite del verde viejo» es la respuesta mínima a esa restricción, y tiene que nombrarla.

### Vocabulario del dominio (cómo lo nombra quien lo usa)

- **Carril**: `errata < fix < funcionalidad < riesgo-alto` (F1-5, `docs/adr/F1-5-puertas-en-github.md:433-435`). El carril efectivo es el mayor entre el declarado y el mínimo por rutas, y **solo sube**.
- **«approve» / «plan aprobado»**: el commit `approve` (o `approve-hito`, el del lote) de la rama de estado con el trailer `Plan-Blob` del `plan-final.md` **actual** (`crates/tc2/src/git/estado.rs:290-299`). Si el plan cambia, deja de estar vigente aunque `tarea.md` siga diciendo `plan_aprobado: true`: la CI lee el blob, no la tabla.
- **«aprobación» en GitHub y en `tc2 finish` es otra cosa**: la review de una persona en el PR (D4a; `estado-puertas … falta=c,aprobacion,…`, `crates/tc2/src/plataforma/puertas.rs:622`). **Choque de vocabulario**: el motivo de `tc2 carril` `falta:sin-aprobacion` significa «el plan no tiene approve vigente», no «el PR no tiene review». Un título `carril: falta sin-aprobacion` lo leerá Carlos como «me falta aprobar el PR», y aprobar el PR no lo arregla.
- **«firma»** tiene dos sentidos. Uno es la **clave de firma** de la persona (RR-04), con la que firma su `approve`. El otro es la **firma de plataforma**: `commit.verification.verified` y el `committer` que da `GET commits/{sha}`. La puerta exige las dos a la vez: firma verificada y committer (o clave) de una persona de `personas.yml` de la base (`crates/tc2/src/plataforma/mod.rs:121-131`).
- **Motivos literales que pueden salir en `puertas=`**, cada uno con un remedio distinto (`crates/tc2/src/seleccion/carril.rs:165-347`):

  | motivo | qué significa para la persona | qué tiene que hacer |
  |---|---|---|
  | `falta:sin-aprobacion` | una tarea (o parte) de la rama no tiene approve vigente | `tc2 plan` + `tc2 approve` de la persona, y relanzar `carril` |
  | `falta:firma-no-vale` | hay approve, pero GitHub no lo da como verificado de una persona de la lista | dar de alta la clave de firma o el correo en GitHub, o revisar `personas.yml` |
  | `falta:firma-sin-leer` | **estado interno del workflow** (primera pasada sin `--firma`) | nada: si llega al título es un fallo del workflow, no de la persona |
  | `firma-de-otro-commit`, `no-se-pudo-comprobar` | el JSON de firmas no casa o no se leyó (API, workflow) | relanzar; si sigue, es un fallo de CI |
  | `sin-tarea` | la rama no nombra `task-NNN` y el carril exige plan | abrir el PR desde una rama de tarea |
  | `tarea-no-leida` | la rama nombra una tarea que no está en la rama de estado | empujar la rama de estado |
  | `sin-fila`, `carril-no-admitido` | combinación base/rama sin fila en la política | cambiar la base o la rama del PR |
  | `falta:revision-ia-sin-imponer`, `falta:d6a-sin-imponer` | puerta aún no implementada (parte c, TASK-237) | nada hasta la TASK-237: rojo aceptado por Carlos (2026-12-19) |

  Ojo: unos motivos llevan el prefijo `falta:` y otros no (`firma-de-otro-commit`, `sin-tarea`…). Si el título se arma como `carril: falta <motivo>`, sale «carril: falta falta:sin-aprobacion» o «carril: falta sin-tarea» según el caso.

### Invariantes de negocio que ningún tipo impone

1. **El check nunca dice verde por algo que no ha comprobado.** F1-5: «si no puede decidir algo (API caída, tarea ilegible), falla» (`F1-5…md:447`). `puertas=sin-evaluar` y la ausencia de `puertas` son rojo (el plan de la ronda 1 ya lo recoge).
2. **Solo cuentan personas** (`F1-5…md:448`). La firma de la App del agente (5832411) nunca puede avalar un approve. Tampoco ahora que Carlos le va a dar `workflows`: ese permiso le deja empujar `.github/workflows/`, no aprobar.
3. **El agente no aprueba** (CLAUDE.md, punto 2). En el E2E, el paso de rojo a verde exige un `tc2 approve` de Carlos con su clave. No vale «simularlo» con un commit firmado por otro, ni reutilizar un approve si Carlos no lo ha autorizado (el plan ya prevé las dos opciones; sigue siendo así).
4. **La política es la de `origin/develop`; las personas son las de la base del PR** (`carril.rs:9` y `personas_de_base`). En un PR a `main` cuentan las personas de `main`.
5. **Un approve viejo no vale para un plan nuevo.** Replanificar invalida el approve (Plan-Blob). Es exactamente el caso del verde viejo: la CI no se entera hasta otro push o un re-run.

### Casos simétricos en el código que en el negocio no lo son

- **Rojo → verde y verde → rojo no pesan igual.** Las dos transiciones necesitan un re-run, pero:
  - un **rojo viejo** (approve dado y el check sin relanzar) bloquea y la persona lo ve: molesta, pero es seguro;
  - un **verde viejo** (replanificación o `approve-pedir-cambios` tras un verde) **deja integrar un plan sin aprobar**, sin que nadie vea nada.

  El límite de `docs/ci/carril.md` tiene que decir cuál de los dos es el peligroso. No basta con «relanza si cambias algo».
- **En el flujo normal de tc2, el rojo por plan casi nunca aparece.** `tc2 start` exige el plan aprobado, así que la rama y el PR nacen con el approve ya hecho. El rojo real sale en tres situaciones:
  - (a) se replanifica con el PR abierto: pasó en la TASK-255, con `replanificar` a las 13:53 y `approve` a las 16:54 (tabla de Transiciones);
  - (b) un PR abierto fuera de tc2;
  - (c) el carril **sube por rutas** por encima de lo que la tarea declaró. Por ejemplo, una errata (sin plan) que toca código o `.github/`. El remedio entonces no es relanzar: hay que planificar y aprobar.

  Para el E2E, el «rojo sin plan aprobado» hay que provocarlo por una de esas vías (la más fiel es la (a) o la (c)), no con un PR imposible en el flujo real.
- **Tareas troceadas con letra: comparten rama y se integran por separado.** Las partes `TASK-066a..d` usan la misma rama `feature/task-066-…` y se integraron con PR sucesivos (`git log --merges`: `merge(TASK-066b)`, `merge(TASK-066c)`…). En CI, la regex de la rama da `TASK-066`, y `tareas_de` lee **todas** las partes `a..z` que existan (`carril.rs:186-214`). `puerta_del_plan` exige approve vigente **de cada una** (`carril.rs:312-319`). Resultado: el PR de la parte `a` sale en rojo `falta:sin-aprobacion` mientras `b..d` existan sin planificar. En el negocio, la parte que se integra es la que está en curso, no todas. Es código de la TASK-235, pero esta tarea lo pone en vigor en CI.
- **Release `develop → main` sin tarea.** `tipo_de` da `release`, y la fila de release (`plan: false`) **se une** con la del carril efectivo (`crates/tc2/src/carril.rs:351-375`). Una release real toca código (funcionalidad o más) o `.github/` (riesgo alto), así que `plan` sale `true` y, sin tareas, `puerta_del_plan` da **`sin-tarea`**. El test de la TASK-235 solo prueba la release con `docs/x.md` (errata) (`crates/tc2/tests/carril.rs:521-524`). Con esta parte b, **toda release real sale en rojo** en cualquier proyecto con el llamador al día. Con dos personas, además, sale `d6a-sin-imponer`. En el negocio, la release agrega tareas ya aprobadas una a una: pedirle «su» plan no tiene sentido. El rojo aceptado por Carlos el 2026-12-19 cubre hotfix y riesgo alto con 2 o más personas; **la release no aparece en esa decisión**.
- **El E2E no es un proyecto real**: tiene 0 rulesets y una persona. Ahí el rojo no bloquea nada, así que la evidencia es la `conclusion` y el título del check-run (App 15368), no si se puede integrar. Y con una sola persona el E2E **no puede** ejercitar `d6a-sin-imponer`.

## Donde una solucion tecnicamente correcta seria incorrecta aqui

1. **Cumplir el criterio 2 «con la 33943 intacta» recreando la política.** Sería correcto según el texto y contrario a la decisión que ya se tomó: el criterio de la TASK-255 era justo «sin política especial». El E2E tiene que correr **sin** política especial, y el `## Resultado` tiene que decir que el criterio se reinterpreta y por qué.
2. **Subir el SHA solo en `develop` del E2E** y dar por bueno el E2E porque `develop` «tiene» el llamador nuevo. Con `workflow_run` corre el de `main`: el E2E daría verde con el reutilizable viejo (`@a5197c0f`, que no impone puertas). Por eso la prueba del rojo es la que demuestra que corre el SHA nuevo; conviene comprobarlo en el log (`referenced_workflows` del run).
3. **Usar el permiso `workflows` de la App del agente para cambiar `main` del E2E directamente, con un push o un PR que se integra solo.** Técnicamente ya se podrá. Pero `.github/` es riesgo alto y propiedad de la persona (CODEOWNERS, F1-5 punto 6). Con 0 rulesets nadie lo para, y que nadie lo pare no es una autorización. Que lo haga la App está bien si Carlos lo ha dicho para esto; conviene que el `## Resultado` diga qué commit del E2E lo cambió y con qué identidad.
4. **Título `carril: falta sin-aprobacion`.** Es fiel al motivo e incorrecto para quien lo lee: en tc2 y en GitHub, «aprobación» es la review del PR. Lo que entiende la persona es algo como `carril: falta el approve del plan (TASK-NNN)`, con el remedio en el resumen. Esto también vale para `firma-no-vale`: el remedio es la clave o el correo en GitHub, no volver a aprobar.
5. **Mostrar `firma-sin-leer` a la persona.** Es un paso intermedio entre las dos llamadas a `tc2 carril`. Si llega al título, es un error del workflow y debería leerse como tal (por ejemplo, `carril: error de CI (firma-sin-leer)`), nunca como algo que la persona tenga que hacer.
6. **«Re-run» a secas en la guía.** Hay tres botones y cada uno hace una cosa:
   - **Re-run del run `carril`**: es el bueno. Pesa unos 5-8 min, lo que tarda en compilar tc2.
   - **Re-run de `verificacion`**: también vuelve a disparar `carril`, pero repite la verificación entera, que en este repo pasa de 40 min (`tc2 verificar --perfil rapida`: 2834 s en la TASK-255).
   - **«Re-run» del check `carril` en la pestaña Checks del PR**: ese check-run lo crea `publicar` por la API. No he verificado a qué relanza ese botón.

   La guía tiene que nombrar el run de Actions `carril` (evento `workflow_run`) y decir quién puede pulsarlo: hace falta `actions: write`, y no sé si la App 5832411 lo tiene.
7. **`concurrency` por `head-sha` como si resolviera el verde viejo.** Resuelve la carrera entre dos runs sobre el mismo head, no el refresco tras un approve, que no produce ningún run. No debe venderse en la guía como parte de la solución del verde viejo.
8. **Integrar esta tarea sin decir nada de releases y partes troceadas.** Es técnicamente correcto: la TASK-235 ya decidió `sin-tarea` y «todas las partes». Pero el efecto llega a los consumidores que suban el SHA (Topoplanet es el piloto): su siguiente release, o la primera parte de una tarea troceada, se queda en rojo sin un remedio que puedan aplicar. Como mínimo debe estar en los límites de `docs/ci/carril.md`, junto al hotfix y al D6a.

## Lo que hace falta preguntarle a una persona antes de implementar

1. **Criterio 2 y la 33943** (Carlos): ¿se reformula el criterio como «E2E sin política de Actions especial ni rulesets nuevos (la 33943 ya se borró en la TASK-255)»? Recomendado: sí, y que conste en `## Resultado`. Alternativa: dejar el texto y explicar la desviación.
2. **Release `develop → main`** (Carlos): con esta parte b, una release que no sea errata sale en rojo `sin-tarea`.
   - (a) Se acepta como rojo con motivo hasta la TASK-237, igual que el hotfix, y se documenta.
   - (b) Esta tarea, o una nueva antes de que algún consumidor suba el SHA, hace que la release no exija plan propio (la fila de release sin unir `plan`, o «plan vigente de las tareas que trae»).

   Recomendado: (a) más un seguimiento explícito, porque cambiar la política es de la TASK-235 o de F1-10, no de un workflow.
3. **Partes troceadas con rama compartida** (Carlos): ¿debe el PR de `TASK-066a` exigir approve de `b..d` aún sin planificar? Recomendado: no. La puerta debería exigir las partes en curso o ya aprobadas, no las pendientes. Pero es un cambio de `carril.rs`, fuera del alcance de esta tarea. Si se acepta tal cual, hay que documentarlo: «planifica y aprueba todas las partes antes del primer PR».
4. **Quién relanza tras un approve en el flujo automático**: Carlos aprueba en su terminal y el agente sigue. ¿Lo relanza el agente (¿tiene la App 5832411 `actions: write`?) o Carlos con «Re-run» del run `carril`? ¿O se empuja un commit vacío? En el flujo normal (approve antes de `start`) no hace falta; solo tras replanificar con PR abierto.
5. **Permiso `workflows` de la App del agente**: ¿cubre que el agente cambie el llamador del E2E (`main` y `develop`) él solo y lo integre sin la review de Carlos, dado que el E2E no tiene rulesets? ¿O Carlos quiere ver el PR antes?
6. **Approve desde el panel** (TASK-223, botones de aprobar por lotes): ¿el commit `approve-hito` que sale del panel va firmado con la clave de firma de Carlos y con un correo que GitHub asocia a su cuenta? Si no, toda aprobación por lote daría `falta:firma-no-vale` en CI. No lo he comprobado; conviene preguntarlo, o meter un `approve-hito` en el E2E.
7. **Texto que ve la persona en el título y el resumen del check** (Carlos): ¿vale la tabla de motivos → remedio de arriba (por ejemplo, `carril: falta el approve del plan (TASK-NNN)`) en lugar del motivo literal?
