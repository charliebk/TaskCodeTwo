# Brainstorm testing — TASK-236, ronda 2

Base comprobada: `develop` 964db9ce (repo principal) y worktree `.taskcodetwo/worktrees/TASK-236`, todavía sin cambios en `carril.yml` (no hay `firma` ni `concurrency`). El plan de la ronda 1 citaba líneas de dfa8b4df que ya no valen:

| Plan ronda 1 | Hoy (964db9ce) |
|---|---|
| `carril.yml` «Carril efectivo» l. 138-181 | l. 134-177 |
| condición de verde l. 160 | l. 156 (y rama `sin la tarea` l. 160-163) |
| `publicar` l. 183-220 | l. 179-229 (con `motivo-rojo`, TASK-255) |
| validación de SHA l. 127-129 / 204-206 | l. 123-125 / 201-203 |
| delimitador aleatorio l. 173-181 | l. 169-177 |
| cabecera l. 18-19 | l. 19-20 («es de TASK-180b») |
| `docs/ci/carril.md` «Limites» l. 57-61 | l. 144-177 |
| `el_workflow_del_carril_pasa_el_lint` l. 3535 | `xtask/src/workflows.rs:3867` |
| `el_check_carril_falla_cerrado` l. 3608 (fixtures l. 3640-3642) | l. 3948 (fixtures l. 3980-3982) |
| `lint_carril` l. 628 | l. 646 (perfil `CARRIL` l. 493) |
| `la_concurrencia_es_por_pr_o_ref` l. 2049 | l. 2083 (lee `jobs.ejecutar.concurrency` de `verificacion`, no la raíz) |
| llamador E2E `@ad81e38c` con `pull_request_target` | el llamador es `workflow_run` de `verificacion` (TASK-255), probado con el reutilizable `@a5197c0f` (`tareas/TASK-255/tarea.md:81-84`) |
| política 33943 «intacta» | **borrada** por TASK-255, «quedan 0 politicas» (`tareas/TASK-255/tarea.md:82`) |

## Qué es observable sin llamar a ningún agente

**Contrato de `tc2 carril` (lo que lee el workflow)**, fijado ya por `crates/tc2/tests/carril.rs` (TASK-235) y por `crates/tc2/src/seleccion/carril.rs:159-180`:
- Sin `--base`: `resultado=ok`, `claves.puertas == "sin-evaluar"` (texto), código 0 (`carril.rs:501-503` del test).
- Con `--base` y puertas cumplidas: `resultado=ok`, `claves.puertas == "ok"` (texto), código 0 (`puertas_cumplidas_dan_verde`, l. 449).
- Con una puerta que falta: `resultado=rechazada`, `claves.motivo == "puerta"`, **`claves.puertas` es un array** (`["falta:sin-aprobacion"]`, `["sin-fila"]`, `["tarea-no-leida"]`, `["sin-tarea"]`, `["falta:d6a-sin-imponer"]`...) y código 3 (`faltas()`, l. 256; casos en l. 314-541).
- `claves.aprobaciones` (array de SHA) **solo** aparece si una de las faltas es `falta:firma-sin-leer` (`seleccion/carril.rs:177-179`; test l. 393-396).
- Con `--base`, una tarea que no se lee ya no da `ok` con aviso: da `rechazada` con `tarea-no-leida` (l. 509-519). La rama `carril: sin la tarea $id` del workflow (l. 160-163) deja de alcanzarse con un tc2 correcto.

**En GitHub real** (repo `charliebk/taskcodetwo-e2e-github`, todo en solo lectura con `gh api`):
- `GET repos/{e2e}/commits/{head}/check-runs?check_name=carril`: todos los check-runs `carril` del head, con `id`, `app.id` (15368), `conclusion`, `output.title`, `output.summary`, `details_url` (lleva el `run_id`) y `completed_at`.
- `GET repos/{e2e}/actions/runs/{run_id}`: `referenced_workflows[].sha` (qué `carril.yml` corrió de verdad), `run_attempt`, `conclusion`, `head_sha`.
- `GET .../actions/runs/{run_id}/jobs`: estado de `calcular` y `publicar` y de cada paso por nombre (se ve si «Firma del approve» corrió). El log del job trae la sección «GITHUB_TOKEN Permissions» (permisos reales de `calcular`: `Contents: read`, `Actions: read`, nada más) y el `cat` de cada `carril.json`.
- `GET repos/{e2e}/commits/{sha_approve}`: `commit.verification.verified` y `committer.{login,id,type}` del commit de approve de la rama de estado.
- `git log origin/taskcodetwo/tareas` en un clon del E2E: el commit de approve con su `Plan-Blob`; su SHA tiene que coincidir con `claves.aprobaciones[0]` del log.
- `GET repos/{e2e}/actions/permissions` (y la lista de políticas que usó TASK-255): estado de los ajustes de Actions antes y después.

## Plan de pruebas, cada una con su mutación

Presupuesto: 1 a 3 tests por criterio. Lo cumplo con 3 de xtask para C1 y un E2E en 3 pasos para C2.

### C1-a. `el_check_carril_falla_cerrado` ampliado (`xtask/src/workflows.rs:3948`)

**El arnés tiene que cambiar, no solo los fixtures.** Hoy el stub es `tc2() { printf '%s' '{json}'; return {codigo}; }` (l. 3965): devuelve lo mismo sea cual sea la llamada, y solo se ejecuta el `run:` de «Carril efectivo» (l. 3960). Con tres pasos y dos llamadas a tc2, ese stub hace verde el camino feliz sin demostrar que `--firma` llega. El arnés propuesto:
- Ejecuta en orden los `run:` de los tres pasos («Puertas sin firma», «Firma del approve», «Carril efectivo»), con `RUNNER_TEMP` común.
- `tc2` de pega que guarda `"$@"` en `$RUNNER_TEMP/llamadas.txt` y responde según los argumentos: sin `--firma`, el JSON 1; con `--firma F`, comprueba `[ -f "$F" ]` **desde el cwd del stub** (está dentro de `cd base`) y que `jq -r '.[].sha' "$F"` contiene el SHA esperado, y solo así da el JSON 2.
- `gh` de pega que guarda cada `repos/.../commits/<sha>` pedido y escribe `{"sha":"<sha>",...}` con la forma de `commit_api` (`crates/tc2/tests/carril.rs:266`).

Para que el arnés no tenga que resolver `${{ }}`, conviene que los datos entre pasos vayan por ficheros en `$RUNNER_TEMP`. Si van por `outputs`, el arnés tiene que leer el `env:` de cada paso del YAML y resolver `${{ steps.X.outputs.Y }}` con el `GITHUB_OUTPUT` del paso X. Si no lo hace, el cableado entre pasos queda sin probar. La decisión es de arquitectura; yo solo digo lo que cuesta probar cada opción. Por la misma razón, mejor que «Firma del approve» **no** lleve `if:`: que su script salga sin hacer nada si no hay SHA. El arnés no evalúa `if:`, y un `if:` mal escrito solo lo vería el E2E.

| Caso (fixtures con la forma real) | Esperado | Mutación que lo pone rojo |
|---|---|---|
| `ok` + `"puertas":"ok"`, rama `fix/task-001-x` | `conclusion=success`; el resumen contiene `puertas=ok`; `llamadas.txt` contiene `--base develop --rama fix/task-001-x --tarea TASK-001` | volver a la condición de l. 156 sin `puertas` no lo pone rojo; **sí** lo pone rojo quitar `--base`/`--rama` de la llamada (lo vería `llamadas.txt`) o quitar `puertas=` del `jq` del resumen |
| `ok` + `"puertas":"sin-evaluar"` | `failure` | condición de verde sin `claves.puertas == "ok"` (la de hoy, l. 156) |
| `ok` sin clave `puertas` | `failure` | `jq '.claves.puertas // "ok"'` o un `!= "sin-evaluar"` en lugar de `== "ok"` |
| `ok` + `"puertas":"cualquier-cosa-nueva"` | `failure` | verde por lista negra de faltas en vez de `== "ok"` |
| `rechazada`, `motivo:puerta`, `puertas:["falta:sin-aprobacion"]`, código 3 | `failure`; título con `sin-aprobacion`, distinto de `carril: sin carril (rechazada)`; `gh` no llamado | título genérico (rama `else` de l. 164-167); llamar a `gh` sin SHA |
| `rechazada`, `puertas:["falta:firma-sin-leer"]`, `aprobaciones:[S1]` → 2ª llamada `ok`+`puertas:"ok"` | `success`; `gh` pidió `commits/S1`; la 2ª llamada lleva `--firma <ruta que existe desde base/>` | no pasar `--firma`; pasarla con ruta relativa a la raíz (desde `cd base` no existe); no llamar a la 2ª |
| igual con `aprobaciones:[S1,S2]` | `gh` pidió S1 **y** S2; `firmas.json` es un array de 2 | quedarse con el primero (`head -1`, `.[0]`) |
| `aprobaciones:["abc;touch pwned"]` o SHA de 39 caracteres o en mayúsculas | el paso sale ≠ 0, `gh` sin llamar, no existe `pwned` | quitar la validación `^[0-9a-f]{40}$` |
| 1ª `firma-sin-leer` y 2ª vuelve a `firma-sin-leer` o `firma-no-vale` | `failure`, solo 2 llamadas a tc2 | reintentar en bucle; tomar como verde el código de la 1ª |
| `puertas:["falta:firma-sin-leer","falta:d6a-sin-imponer"]` → 2ª con `["falta:d6a-sin-imponer"]` | `failure`, título con `d6a-sin-imponer` | título que solo nombra la primera falta de la 1ª llamada |
| ramas `chore/task-999-x` y `chore/task-999a-x` (TASK-238, l. 4001-4011) | `llamadas.txt` con `--tarea TASK-999` / `--tarea TASK-999a` | regex sin `chore` o sin `[a-z]?` (hoy solo lo detecta la rama `no_leida`; ver «existentes») |

Los casos en los que el paso sale ≠ 0 (SHA no válido, `gh` caído) dan `Err` en `bash()`. El arnés tiene que aceptarlo explícitamente: hoy hace `assert!(r.is_ok())` en l. 3977.

### C1-b. Test de forma (nuevo, junto a `el_workflow_del_carril_pasa_el_lint`)

- `concurrency.group` **de la raíz** de `carril.yml` contiene `inputs.head-sha` y `github.repository`, y no contiene `github.ref` ni `github.run_id`; `cancel-in-progress` es `true`. Mutaciones:
  - Quitar el grupo.
  - Cambiarlo a `github.ref`: con `workflow_run` es la rama por defecto, así que todos los PR compartirían grupo y se cancelarían entre sí.
  - Cambiarlo a `github.run_id`, que no agrupa nada.
- Ningún paso cuyo `run:` contiene `tc2 carril` tiene `GH_TOKEN` ni `TOKEN` en su `env:`. El único paso de `calcular` con `GH_TOKEN` que no es «Version de tc2» no contiene `tc2 `. Mutación: meter `GH_TOKEN` en «Carril efectivo», o hacer la llamada a tc2 dentro de «Firma del approve».
- `permisos("calcular") == ["contents","actions"]` ya está (l. 3880) y sigue siendo la red. Un `contents: write` no cambia las claves, pero lo para el lint con «checkout en clase privilegio» (l. 851-853), porque `calcular` hace checkout.
- **No** propongo «ningún `|| true` en la firma» como test de comportamiento: su mutación no cambia el resultado. Si `gh` falla y se sigue, `firmas.json` lleva el cuerpo de error o le falta el commit, y tc2 da `firma-de-otro-commit` o `no-se-pudo-comprobar`, que sigue en rojo. Si se quiere, que sea un assert de forma acotado al `run:` de «Firma del approve», nunca a todo `calcular`, porque develop ya tiene `|| sha=""` (l. 86), `|| echo` (l. 132), `|| codigo=$?` (l. 150) y `|| echo sin-informe` (l. 152).

### C1-c. Contenido de `docs/ci/carril.md`

Un solo test, con frases que hoy **no** están. Ver trampas: «re-run» y «aprobacion del plan» ya están en develop.
- Contiene «Re-run all jobs» y no «Re-run failed jobs».
- Contiene `concurrency`.
- Ya no contiene «es de TASK-180b» (l. 40-41).

Mutaciones:
- Borrar el límite del verde viejo.
- Escribir «relanza los jobs fallidos». Es un error real: `calcular` acaba en `success` aunque dé `conclusion=failure`, y «Re-run failed jobs» solo relanza `publicar`, que reutiliza las salidas viejas. Hay que confirmarlo en el E2E-2b.
- Dejar la frase vieja.

### C2. E2E en `charliebk/taskcodetwo-e2e-github`

- **E0, precondición.** El llamador de la rama por defecto del E2E apunta al commit de TASK-236 (con el permiso `workflows` que Carlos da a la App 5832411, lo empuja la App y ya no hace falta el token de la persona). Evidencia en cada run usado: `referenced_workflows[].sha` = SHA de TASK-236. Mutación: dejar el llamador en `@a5197c0f`. El E1 saldría verde, porque el reutilizable viejo no evalúa puertas.
- **E1, rojo.** Tarea de tipo `feature` en el E2E, sin approve. PR desde `feature/task-NNN-...` que **solo** toca rutas que dan `funcionalidad` (nada en `.github/`; ver trampas). El último check-run `carril` del head:
  - `app.id=15368`, `conclusion=failure`, título con `sin-aprobacion`.
  - En el log de `calcular`: `"motivo":"puerta"`, `"puertas":["falta:sin-aprobacion"]`, y «Firma del approve» sin llamadas a `gh`.

  Mutación: revertir los pasos nuevos, y el check sale verde.
- **E2, rojo → verde en el mismo PR.**
  - Carlos lanza `tc2 approve` de esa tarea. Antes de relanzar, el check sigue rojo: es la cara inversa del verde viejo y confirma que nada recalcula solo.
  - **E2b (opcional, barato: `publicar` dura segundos).** «Re-run failed jobs» sigue en rojo. Si sale verde, el límite del doc está mal escrito.
  - «Re-run all jobs» da `run_attempt=2`, y el último check-run sale `success` con `puertas=ok` en el resumen.
  - En el log: la 1ª llamada con `falta:firma-sin-leer` y `aprobaciones:[S]`, donde `S` es el SHA del approve en `origin/taskcodetwo/tareas`. Una proyección de `commits/S` con `verified=true`, `login=charliebk` y `type=User`. La 2ª llamada con `puertas:"ok"`.

  Mutación: 2ª llamada sin `--firma`, y se queda en `firma-sin-leer`.
- **E3, `concurrency`.**
  - Para forzar solape en el mismo head: `gh run rerun` del run de `verificacion` y, cuando su `workflow_run` haya creado el run B de `carril`, `gh run rerun` del run A ya terminado. No se puede relanzar un run en curso.
  - La prueba **exige ver el solape**: un run o intento `cancelled` con el aviso de cancelación por el grupo `carril-...`, o uno en `pending` por concurrencia.
  - El último check-run `carril` del head (máximo `completed_at`) tiene que ser del run superviviente (`details_url`). Hay que mirar si el `publicar` del run cancelado (`if: always()`) publica un `carril: incompleto (calcular: cancelled)` y en qué orden queda. Las consecuencias son de riesgos; aquí solo se mide el orden.

  Mutación: grupo por `github.run_id`, y los dos corren a la vez sin cancelación. Si no se aplica en la raíz del reutilizable, se pasa al plan B del plan.
- **Ajustes de Actions.** Leer los permisos de Actions del E2E antes de E1 y después de E3 y exigir que no cambien. **No** se puede comprobar «33943 intacta»: ver la primera trampa.

## Aserciones trampa que hay que evitar en esta tarea concreta

1. **«Con la política 33943 intacta».** TASK-255 la borró: quedan 0 políticas (`tareas/TASK-255/tarea.md:82`). Una aserción sobre ella falla o no prueba nada. Lo comprobable es «con los ajustes de Actions que dejó TASK-255, sin cambios antes y después». El enunciado del criterio C2 hay que corregirlo; el texto lo decide quien unifica o el dominio.
2. **Fixtures con `puertas` como texto en el rojo.** El plan de la ronda 1 escribe `puertas=falta:sin-aprobacion`, pero en el JSON es un array (`faltas()`, `crates/tc2/tests/carril.rs:256`). Un fixture `"puertas":"falta:sin-aprobacion"` prueba un tc2 que no existe. Lo mismo con `aprobaciones`, que es un array.
3. **Stub de tc2 que no mira sus argumentos** (el de hoy, l. 3965). El camino de dos llamadas sale verde aunque la 2ª no lleve `--firma`, o la lleve con una ruta que no existe desde `cd base`.
4. **`contains("puertas")` en el resumen.** También casa con `puertas=sin-evaluar`. Hay que exigir `puertas=ok`.
5. **Greps del doc que ya pasan en develop.** `docs/ci/carril.md:170` ya dice «re-run» y l. 40-41 ya dicen «la aprobacion del plan». Un test de «menciona re-run» o «menciona la aprobación del plan» sale verde antes de tocar nada. Hay que buscar «Re-run all jobs» y comprobar que desaparece «es de TASK-180b».
6. **Comentarios o texto nuevos con `/task-`.**
   - `los_regex_de_rama_de_tarea_cubren_los_tipos_salvo_release` (`crates/tc2/tests/carril.rs:804`) exige **exactamente una** línea con `/task-` en `carril.yml`, comentarios incluidos (l. 823-837). Un comentario «rama feature/task-NNN» o un segundo `sed` de la rama en otro paso lo ponen rojo. El id tiene que calcularse una vez y pasar entre pasos.
   - `la_doc_del_carril_nombra_los_tipos_de_rama_de_tarea` (l. 863) exige **una** aparición de `` /task-NNN-...` `` en el doc: un ejemplo nuevo como `` `feature/task-NNN-...` `` lo rompe.
7. **E2E verde con un approve viejo** (TASK-910). Da verde, pero no demuestra el paso de rojo a verde del criterio.
8. **E2E con un run anterior a subir el llamador.** Al relanzar un run de `workflow_run` se usa el commit de la rama por defecto del disparo original, así que se ejecutaría el reutilizable viejo. Hay que comprobarlo con `referenced_workflows[].sha` en cada run citado como evidencia; no basta con «lo relancé».
9. **PR de prueba que toca `.github/`.** Da `riesgo-alto`, y con 2 o más personas en la lista del E2E sale `falta:d6a-sin-imponer`, rojo con o sin approve. Ese rojo no es el de «sin plan aprobado».
10. **Concurrencia «probada» con dos verdes seguidos.** Sin solape observado (`cancelled` o `pending`), no prueba nada.
11. **`gh pr checks` o la UI del PR como evidencia.** Hay que listar todos los check-runs `carril` del head y quedarse con el último por `completed_at`/`id`. La UI esconde los anteriores, y eso es justo lo que importa en E2 y E3.
12. **Un `assert` sobre `conclusion=success` en `GITHUB_OUTPUT`** cuando el arnés solo ejecutó el último paso. Si no corrieron los pasos 1 y 2, el verde es del fixture, no del workflow.

## Qué pruebas existentes cambian de expectativa

- **`el_check_carril_falla_cerrado`** (`xtask/src/workflows.rs:3948`) **cambia**:
  - Los fixtures `ok` y `sin_tarea` (l. 3980-3981) no traen `puertas`. Con la condición nueva, los asserts de `success` de l. 3983-3990 (`titulo=carril: fix`) y l. 3991-3995 (`otra-rama`) pasan a `failure`. Hay que añadirles `"puertas":"ok"` y un caso nuevo «sin `puertas`, rojo».
  - El stub y el `run_del_paso(..., "Carril efectivo")` de una sola llamada se sustituyen por el arnés de tres pasos.
  - La parte de `publicar` (l. 4020-4081) no cambia y sigue siendo la red de TASK-255.
- **Casos de TASK-238 en ese test** (l. 4001-4011, `chore/task-999-x`, `chore/task-999a-x`). Hoy detectan un regex roto **solo** a través de la rama `no_leida` del workflow (l. 155-163). Con `--base`, tc2 ya falla cerrado con `tarea-no-leida`, y esa rama queda como defensa que un tc2 correcto no alcanza. Si la implementación la borra, esos casos dejan de detectar un regex sin `chore`. Si el regex no casa, no se pasa `--tarea` y la puerta se evalúa sin la tarea. Recomiendo conservar la rama y además exigir `--tarea TASK-999a` en `llamadas.txt`.
- **Siguen valiendo como red sin cambios:**
  - `el_workflow_del_carril_pasa_el_lint` (l. 3867). Sus `malos` reemplazan cadenas exactas de `publicar` y del checkout de la base, y el `assert_ne!(malo, &texto)` avisa si `publicar` cambia sin querer.
  - `lint_carril` / perfil `CARRIL` (l. 493, 646). Su `sin_head` prohíbe `inputs.`, `steps.` y `needs.` en `run:` (l. 791-798): cualquier paso nuevo que pase SHA o id por `${{ }}` dentro del script sale rojo.
  - Los tests del llamador de TASK-255 (l. 3592-3857), salvo que se aplique el plan B de `concurrency` en el llamador. En ese caso el bloque de la guía cambia y `lint_llamador_carril` lo acepta, porque no mira `concurrency`: no hay test que lo exija y habría que añadir uno.
  - Todo `crates/tc2/tests/carril.rs` de TASK-235 y TASK-238. Es el contrato del JSON que el workflow lee y no cambia.
- `la_concurrencia_es_por_pr_o_ref` (l. 2083) **no** sirve tal cual: mira `jobs.ejecutar.concurrency` de `verificacion`. Solo se copia su forma de leer el grupo.

## Cómo envejece

1. **Deriva del JSON entre tc2 y xtask.** xtask no depende de tc2 (comentario de l. 4003-4004), así que los fixtures de C1-a se escriben a mano. Si tc2 cambia la forma de `claves.puertas` o de `aprobaciones`, xtask sigue verde y el check real sale rojo, o verde si la condición se relaja. Lo que lo frena:
   - La condición de verde por igualdad exacta `== "ok"`.
   - Un comentario recíproco en `el_check_carril_falla_cerrado` y en `puertas_cumplidas_dan_verde` / `firma_sin_leer_de_otro_commit_o_ilegible_da_rojo` que nombre al otro como contrato, igual que TASK-238 ató el regex a `TIPOS`.
2. **Parte c (TASK-237).** Cuando se impongan la revisión IA del hotfix y D6a, las faltas `*-sin-imponer` desaparecen. Los casos del arnés que las usan solo deben comprobar que el título las repite, nunca que existen. Los eventos nuevos que relancen el check también tienen que pasar `head-sha`, o el grupo de `concurrency` se vacía y todos comparten `carril-<repo>-`. El test de C1-b lo para si exige `inputs.head-sha` en el grupo; no lo para si alguien añade un evento que llama sin ese input.
3. **Nombres de paso como clave de los tests.** `run_del_paso` busca por nombre (l. 1119). Renombrar «Firma del approve» da un panic «sin paso», que es ruidoso y está bien. Lo malo sería un arnés que haga `find` del primer paso que contenga `tc2`.
4. **Re-run y versión del llamador.** Cada subida del SHA del llamador deja los runs viejos atados al reutilizable viejo, y un «Re-run» del límite documentado los recalcula con la versión vieja. Dentro de seis meses, alguien que siga el doc tras una subida verá un resultado viejo. El doc del límite debería decir «empuja» como salida segura tras subir el llamador.
5. **`commit.verification` / `committer` de GitHub.** Solo los ve el E2E. Si GitHub cambia `committer` a `null` (correo de firma no enlazado) o renombra `reason`, el check sale rojo. Falla cerrado, pero nadie lo verá hasta un PR real. El fixture de referencia es `commit_api` (`crates/tc2/tests/carril.rs:266`); cuando cambie la API hay que actualizarlo ahí, no en xtask.
6. **Tipos de tarea nuevos.** Los atrapa ya el lint T1/T2 de TASK-238, siempre que el workflow mantenga **una** sola línea con `/task-`.
7. **Coste del E2E.** Cada run de `calcular` compila tc2 (5-8 min), y E3 depende de los tiempos (solape entre `verificacion` y un rerun). Repetirlo en futuras subidas es caro y poco fiable. Conviene guardar en `## Resultado` los `run_id`, los `check-run id` y los `referenced_workflows[].sha` como evidencia reproducible, en vez de prometer volver a lanzarlo.
