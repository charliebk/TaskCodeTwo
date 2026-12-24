# Brainstorm arquitectura — TASK-236, ronda 2

Leído sobre el worktree `.taskcodetwo/worktrees/TASK-236` (al día con `develop` 964db9ce). Lo que el plan de la ronda 1 (escrito sobre dfa8b4df) cita con líneas está desfasado casi entero; abajo van las líneas buenas, y al final una tabla de correspondencias.

## Enfoque propuesto, con rutas y nombres concretos

La forma de la ronda 1 se mantiene: todo va dentro del job `calcular` de `.github/workflows/carril.yml`, sin job, evento, entrada ni permiso nuevos. Hay que reajustarla en cuatro puntos por lo que trajeron la TASK-235, la TASK-255 y la TASK-238.

**0. Hechos de `develop` 964db9ce que cambian el plan**

- **`calcular` ya tiene `contents: read` y `actions: read`** (`carril.yml:64-66`). El criterio «calcula la puerta con `contents: read`» no pide un permiso nuevo: pide que la puerta se calcule sin subir ese permiso.
- **`calcular` ya no corre siempre.** Lleva `if: inputs.motivo-rojo == ''` (`carril.yml:61`, TASK-255). Con motivo, `publicar` da rojo sin calcular (`carril.yml:207-223`). La puerta nueva solo existe en la vía sin motivo, y nada de lo nuevo puede tocar la vía con motivo.
- **La TASK-238 ya amplió la regla rama→tarea** a `(feature|fix|chore|hotfix)/task-([0-9]{3,}[a-z]?)` (`carril.yml:147`, igual que `revision-ia.yml:328`). El paso nuevo reutiliza la variable `id` que ya existe. No se escribe otra expresión.
- **El contrato de `tc2 carril` con puertas ya existe** (TASK-235, `crates/tc2/src/seleccion/carril.rs:1-33`, `:101-108` y `:159-180`):
  - Hace falta `--base` y `--rama` juntos. `--firma` sin `--base` da `uso` con `sin-base`.
  - Todo bien: `resultado=ok` y `claves.puertas` como **texto** `"ok"`. Sin `--base`, `"sin-evaluar"`.
  - Si falta algo: `resultado=rechazada`, `motivo=puerta` y `claves.puertas` como **lista** (`con_lista`, `:176`).
  - `claves.aprobaciones` (lista de SHA) **solo sale** cuando falta la firma (`p.sin_leer`, `:177-179`). Si a la vez faltan otras cosas (`falta:sin-aprobacion`, `falta:d6a-sin-imponer`...), las listas salen juntas.
  - `--firma` espera un **array JSON** de objetos de `GET repos/{r}/commits/{sha}`. Cada objeto lleva `sha`; los que no lo llevan dan `firma-de-otro-commit` (`:336-347`). Lo deserializa `firmas_de_json` en `crates/tc2/src/plataforma/github.rs:349`: un solo deserializador, compartido con `firma_commit`.

**1. Partir el paso «Carril efectivo» (`carril.yml:134-177`, no 138-181) en tres pasos dentro de `calcular`**

1. **«Puertas sin firma»** (sin token). Es el script actual con `--base "$BASE" --rama "$RAMA"` añadidos a la llamada de `carril.yml:150`.
   - Al terminar, si `.claves.aprobaciones` tiene elementos, los escribe uno por línea en `$RUNNER_TEMP/carril/aprobaciones.txt`.
   - Cada SHA se valida en bash con la misma forma que `carril.yml:123-125` y `:201-203`, ajustada a 40 hex exactos.
   - El criterio para pedir firmas es «hay `aprobaciones`», no «`puertas` contiene `falta:firma-sin-leer`»: es la clave que tc2 da justo para eso.
2. **«Firma del approve»** (`GH_TOKEN: ${{ github.token }}`, sin tc2). Solo corre si existe `aprobaciones.txt`.
   - Por cada SHA: `gh api --method GET "repos/$REPO/commits/$sha"` en crudo, y `jq -s .` junta los resultados en `firmas.json`.
   - Con `set -euo pipefail` y sin `||`.
   - Precedente: «Ronda anterior», `revision-ia.yml:271-330`. Sus líneas siguen valiendo en 964db9ce: vuelca la API en crudo y decide tc2.
3. **«Carril efectivo»** (sin token). Se repite la orden con `--firma firmas.json` solo si hubo firmas. Si no, se reutiliza el JSON de la primera pasada.
   - La rama del verde de `carril.yml:156` pasa a exigir además `(.claves.puertas == "ok")`.
   - Hace falta una rama nueva de rojo antes del `else` de `:164-167`: con `resultado=rechazada` y `claves.motivo == "puerta"`, el título es `carril: falta <puertas unidas con coma>`.
   - Hoy ese caso caería en «carril: sin carril (rechazada)», que es engañoso.
   - `jq` tiene que aceptar `puertas` tanto de texto como de lista: `(.claves.puertas | if type == "array" then join(",") else . end)`.
   - El resumen del verde (`:159`) añade `puertas=...`.
   - El delimitador aleatorio (`:169-177`) se queda como está.

**2. `concurrency` en la raíz de `carril.yml`**

```yaml
concurrency:
  group: carril-${{ github.repository }}-${{ inputs.head-sha }}
  cancel-in-progress: false
```

Cambia respecto al plan: `cancel-in-progress` pasa de `true` a `false` (ver la decisión que más me preocupa).

El grupo no puede ser `${{ github.workflow }}`: en un reutilizable vale el nombre del llamador, y la documentación de GitHub avisa de que, si coincide con el grupo del llamador, el run se cancela a sí mismo (docs de Actions, «Supported keywords for jobs that call a reusable workflow», consultado con Context7). Hoy el llamador de `docs/ci/carril.md:52-95` no declara `concurrency`, así que no choca.

Precedente interno más cercano: la de `verificacion.yml:323-329`. También es un reutilizable (`on: workflow_call`, `:38-39`), con `concurrency` y `cancel-in-progress: false`, aunque la suya está a nivel de job. Hay también una `concurrency` de raíz en `ci.yml:20-22` y `release.yml:48-50`, pero esos dos no son reutilizables.

**3. Comentarios y guía**

- **Cabecera de `carril.yml:19-20`** («Imponer las puertas... es de TASK-180b: hoy el check dice el carril y falla cerrado»): decir qué impone ya y qué sale en rojo con motivo literal hasta la parte c (`falta:revision-ia-sin-imponer`, `falta:d6a-sin-imponer`, `carril.rs:279-289`).
- **`docs/ci/carril.md:9-41`** («Que hace» y el párrafo de `:37-41`, que todavía remite a TASK-180b): poner la orden con `--base/--rama/--firma` en el bloque de `:15-17` y el paso de la firma.
- **Límite nuevo en «Limites» (`docs/ci/carril.md:144-177`, no 57-61)**, junto a `:168-170`, que ya es un límite de la misma forma («cambiar la base sin empujar no recalcula `carril` hasta otro push o un re-run»).
  - El verde viejo: tras `tc2 approve`, una desaprobación o una replanificación sin commit nuevo, `carril` no cambia hasta un push o un «Re-run» del run de `carril`.
  - Hay que precisar que el re-run es el del run de `carril`. El de `verificacion` también sirve, porque dispara un `workflow_run` nuevo, pero tarda lo que tarda la verificación.

**4. Tests en `xtask/src/workflows.rs` y E2E**

El detalle es del rol de testing. Aquí solo qué se reutiliza: `run_del_paso` (`:1108`), `bash` (`:1166`), `el_check_carril_falla_cerrado` (`:3948`), `el_workflow_del_carril_pasa_el_lint` (`:3867`), `lint_carril` (`:646`), la forma de `la_concurrencia_es_por_pr_o_ref` (`:2083`) y `bloque_de_la_guia` (`:3582`).

## Que se extiende y que se crea

- **Se extiende**:
  - `.github/workflows/carril.yml`: raíz (`concurrency`) y `calcular` (un paso partido en tres).
  - `docs/ci/carril.md`: «Que hace» y «Limites».
  - `xtask/src/workflows.rs`: se amplían los tests existentes.
  - `docs/adr/F1-8-seguridad-modelo-de-amenazas.md:1246-1256`: el párrafo «Restricción heredada por TASK-180b», ver «Límites que cruza».
- **Se crea**: nada. No hay workflow, entrada, perfil de lint ni código de tc2 nuevos.
  - El perfil `CARRIL` (`xtask/src/workflows.rs:493-500`) no cambia. `lint_con` no mira `concurrency`: solo aparece en el test de `:2088`.
  - `LLAMADOR_CARRIL` (`:481-488`) tampoco cambia.
- **Orden de construcción**:
  1. Partir el paso y ajustar la condición del verde y el título del rojo.
  2. `concurrency`.
  3. Tests de xtask.
  4. Guía, cabecera y adenda.
  5. Empujar la rama de la tarea a `charliebk/TaskCodeTwo`, para tener el SHA que fija el llamador del E2E.
  6. E2E.

## Limites que cruza

- **Contrato del reutilizable con sus llamadores** (`carril.yml:22-27`: las entradas solo se añaden).
  - Se cumple: las entradas no cambian. `base` y `rama` ya llegan del llamador (`docs/ci/carril.md:92-93`) y ahora también entran en tc2.
  - Lo que cambia es el resultado: al subir el SHA, un PR de funcionalidad o de riesgo alto sin approve firmado pasa de verde a rojo.
  - Tampoco cambian los permisos del llamador: `contents: read, actions: read, checks: write` (`docs/ci/carril.md:88`). `GET commits/{sha}` de un commit de la rama de estado del mismo repo solo necesita `contents: read`.
- **Contrato JSON de `tc2 carril`** (TASK-235). Es lo único que el workflow interpreta:
  - el tipo de `claves.puertas`: texto si es `ok` o `sin-evaluar`, lista si falta algo;
  - la presencia de `claves.aprobaciones` solo cuando falta la firma;
  - el formato de `--firma`.
  - Si el workflow se programa contra otra forma, el verde puede no salir nunca, o salir mal. Por eso se lee con `jq` aceptando las dos formas, y no se reinterpreta en bash lo que ya decide tc2.
- **ADR F1-8, adenda de TASK-255 (`F1-8:1246-1256`).** Es una restricción escrita contra la 180b: con `workflow_run`, `carril` solo se relanza con cada push, y las puertas no se pueden basar en él «sin un refresco que no dependa de un push (re-run del run de `carril`, otro disparador o relanzarlo desde `tc2 finish`)».
  - TASK-236 es la primera que impone una puerta, así que **tiene que responder a esa restricción por escrito**: elige el re-run manual de entre las opciones que la propia adenda admite, y deja el refresco automático para la parte c (TASK-237).
  - La carrera con `revision-ia` en hotfix no aplica aquí, porque hotfix sigue en rojo con `falta:revision-ia-sin-imponer`. Hay que decirlo en el mismo párrafo.
  - El plan viejo no menciona esta adenda (es posterior a dfa8b4df).
- **Criterio 2 obsoleto en su letra.** La política 33943 **ya no existe**: la TASK-255 la borró con permiso de Carlos y el E2E quedó con 0 políticas (`tareas/TASK-255/tarea.md:82`). «Con la política 33943 intacta» no se puede cumplir tal cual.
  - El sentido que sigue vigente es que el E2E no cambia ajustes de Actions: corre sin política especial y por `workflow_run`.
  - Lo tiene que reformular la persona (`tc2 plan`, criterio). Lo señalo como límite; la regla de negocio es del rol de dominio.
- **Repo E2E (`charliebk/taskcodetwo-e2e-github`)**: llamador `workflow_run` fijado a `@a5197c0f`, no a `@ad81e38c` (TASK-255, `tarea.md:81-84`); rama por defecto `main`.
  - `workflow_run` corre **solo el llamador de `main`** (`docs/ci/carril.md:119-126`). Subir el SHA en `main` es lo que activa la puerta; en `develop` es por coherencia.
  - **Orden obligado**, por el precedente de TASK-255 (`plan-final.md:38-44`):
    1. Primero el PR del llamador a `develop`, con merge commit, mientras `main` todavía tiene `@a5197c0f`. Así lo juzga el reutilizable viejo, sin puertas, y sale verde. Además deja en `develop` un merge commit con `carril`, que necesita `init --aplicar-puertas`.
    2. Después el push a `main`.
  - Al revés, el PR del llamador lo juzgaría ya la puerta nueva. Una rama sin `task-NNN` en funcionalidad da `sin-tarea` (`carril.rs:306-308`) y el PR queda en rojo.
  - Antes de empujar a `main`, comprobar en solo lectura que el E2E sigue sin rulesets (TASK-255 solo lanzó `init --simular`).
- **Identidad que sube el SHA en el E2E.** Con el permiso `workflows` en la App 5832411, el push lo puede hacer la App en lugar del token de la persona (`TC2_E2E_TOKEN`), que es lo que proponía el plan viejo.
  - Pero esto choca con una decisión escrita: **F1-10 D7a (`docs/adr/F1-10-carriles-y-modo-automatico.md:68`) descarta expresamente «dar `workflows` al agente (F1-8)»**.
  - Los permisos de una GitHub App valen para todas sus instalaciones. Si 5832411 está instalada en más repos que el E2E (en `charliebk/TaskCodeTwo`, por ejemplo), el agente podrá empujar workflows allí también.
  - Es decisión de Carlos, pero cruza un ADR. Hace falta como mínimo una nota en F1-10 D7a, o en la adenda de F1-8, que la limite al E2E y diga en qué instalaciones está la App. Si no, queda un permiso que contradice el ADR sin rastro.
  - No he comprobado las instalaciones: no se miran tokens ni la API autenticada en este rol.

### Tabla de líneas: plan de ronda 1 (dfa8b4df) → `develop` 964db9ce

| Cita del plan | Ahora |
|---|---|
| `carril.yml:64-70` (permisos de `calcular`) | `:64-66` (permisos), `:67-70` (outputs) |
| `carril.yml:138-181` («Carril efectivo») | `:134-177` |
| `carril.yml:160` (condición del verde) | `:156` |
| `carril.yml:136` (rama de estado) | `:132` |
| `carril.yml:127-129` / `:204-206` (validación del SHA) | `:123-125` / `:201-203` |
| `carril.yml:173-181` (delimitador) | `:169-177` |
| `carril.yml:183-220` (`publicar`) | `:179-229`, ahora con `MOTIVO` |
| `carril.yml:18-19` (cabecera, TASK-180b) | `:19-20` |
| `docs/ci/carril.md:9-32` / «Limites» `:57-61` | `:9-41` / `:144-177` |
| `revision-ia.yml:271-330` | sin cambios |
| `workflows.rs` «Check carril» `:3527-3680` | tests en `:3582-3948` y siguientes |
| `el_check_carril_falla_cerrado :3608` | `:3948` |
| `el_workflow_del_carril_pasa_el_lint :3535` | `:3867` |
| `lint_carril :628` | `:646` |
| `la_concurrencia_es_por_pr_o_ref :2049` | `:2083` |
| perfil `CARRIL :476-482` | `:493-500` |
| llamador E2E `@ad81e38c` y política 33943 | `@a5197c0f` por `workflow_run`; política borrada |

## La decision de diseño que mas me preocupa

**`cancel-in-progress: true` junto con el `if: always()` de `publicar` (`carril.yml:182`).**

Según la documentación de GitHub, un job con `always()` **no se cancela**: al cancelar, el servidor vuelve a evaluar el `if` y `always()` da `true` («Workflow cancellation reference», consultado con Context7).

Con `cancel-in-progress: true` (lo que dice el plan), el run viejo cancelado sigue corriendo `publicar`. Hay dos casos:

- Si se canceló en `calcular`, publica «carril: incompleto (calcular: cancelled)» en rojo.
- Si `calcular` ya había acabado en verde, publica ese verde.

En los dos casos puede publicar **después** que el run nuevo, según cuándo arranque este. `filter=latest` toma el último publicado.

- Un rojo espurio es cerrado, pero obliga a otro re-run.
- Un verde viejo publicado después del rojo nuevo (por ejemplo, tras una desaprobación) sería **fallar abierto**.

Con `cancel-in-progress: false` (precedente: `verificacion.yml:325-329`, mismo reutilizable y mismo motivo), el run nuevo espera a que el viejo termine entero, `publicar` incluido. Un tercero en cola sustituye al pendiente (`queue: single` por defecto, y un pendiente cancelado no corre ningún job). El último en publicar es siempre el más nuevo.

El coste es esperar un `calcular` (5-8 min de compilar tc2). Es aceptable frente a un verde fuera de orden.

Lo que sigue sin verificar desde la ronda 1: si GitHub aplica una `concurrency` **de raíz** en un workflow llamado por `workflow_call`. La documentación habla de `jobs.<id>.concurrency` en llamador y llamado, pero no lo deja claro para la raíz.

- Repartir la `concurrency` por jobs dentro del reutilizable no sirve: no serializa el par `calcular`→`publicar` entre runs.
- El plan B sigue siendo `concurrency` en el job `carril` del llamador de `docs/ci/carril.md:85-94`, con otro grupo distinto. Tiene un coste de contrato: los llamadores ya desplegados no lo traen hasta que se edite su fichero.

El E2E tiene que mostrarlo con dos ejecuciones sobre el mismo head antes de cerrar.
