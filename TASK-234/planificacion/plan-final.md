# Plan — TASK-234: fricciones parte d: devolver al plan, rama heredada y avisos falsos de review (troceo de TASK-225)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian.)

## Enfoque propuesto

Duracion estimada: 100 min (de la rama abierta al cierre con merge; señales: una orden nueva con su operación de la rama de estado, un cambio en una orden de seguridad (identidad), dos arreglos acotados (`start` y los avisos de `review`), un test MENOR y la tabla de cierre de las 16 fricciones; ~10 ficheros de código y la referencia regenerada)

Fricciones 1, 2, 3 y 7 de la lista de TASK-225, más la 10 y la tabla de la lista entera (criterio 3). Orden de construcción (arquitectura), con lo de seguridad primero para revisarlo con calma:

1. **`tc2 identidad` sin `personas.yml` (fricción 3, criterio 2).** Solo en `orden_paso` de `tc2 identidad` (`crates/tc2/src/identidad.rs:420-436`): si `personas_de_base` (`identidad.rs:352-387`) da `sin-personas`, se verifica igual la cuenta por la API con la primera mitad de `asignable` (`identidad.rs:154-178`, partida en `cuenta_de_persona` + la comprobación de lista: `User`, no `Bot`, no `web-flow`, login válido), se guarda la caché y sale `identidad ok rol=persona id=N login=L lista=sin-personas` con un aviso que da la entrada exacta para `.taskcode/personas.yml` (`- {id: N, login: "L"}`) y que se añade con un PR. `resolver` (`identidad.rs:592-619`) y `quien_ejecuta` (`identidad.rs:309`) no cambian: toda operación sigue exigiendo la lista al usar la identidad (riesgos, modo 1). El test C8 (`crates/tc2/tests/identidad.rs:369-375`) cambia a propósito.
2. **`tc2 replanificar [--json] TASK-NNN` (fricción 2, criterio 1).** Operación `Replanificar` en `crates/tc2/src/ciclo/liberar.rs`, junto a `Liberar` (el precedente, `liberar.rs:1-27`): `en-curso` → `en-diseno`, `plan_aprobado: false`, fila `replanificar`; ya `en-diseno` sin aprobar → `sin-cambios`; cualquier otro estado, `en-revision` incluido → `estado-no-valido` (riesgos, modo 3). Antes de escribir, `git::worktree_publicado` (`crates/tc2/src/git/worktree.rs:68`) sobre el worktree de la tarea: `cambios-sin-guardar` o `sin-publicar` → `rechazada` sin escribir (criterio; riesgos, modo 2). Rama, worktree, plan y peticiones, intactos. La línea lleva `arreglo=tc2 plan TASK-NNN`: `plan` ya hace la ronda de re-planificación sobre `en-diseno` sin aprobar (`crates/tc2/src/plan/operacion.rs:381-391`, `crates/tc2/src/plan/plantillas.rs:242-250`). Despacho en `crates/tc2/src/lib.rs` junto a `ciclo::LIBERAR` (`lib.rs:221-223`), `desde_anotacion` en `crates/tc2/src/ciclo/mod.rs:87-89`, catálogo en `crates/tc2/src/i18n/catalogo/ciclo.rs` y `docs/referencia.md`/`docs/referencia.en.md` regenerados.
3. **Rama heredada (fricción 1).** En `Tomar::aplicar` (`crates/tc2/src/toma/operacion.rs:171-175` y `:233-235`): si la tarea es `planificada`/`en-diseno` y su `rama:` no es de su id (`git::partes_de_rama`, `crates/tc2/src/git/rama.rs:219`), se usa la derivada (`alta::rama_de`, `crates/tc2/src/alta.rs:707`) y se escribe en el commit de la toma; la línea de `start` gana `rama-heredada=<vieja>`. Empezada con rama ajena, se sigue rechazando `rama-invalida` (`crates/tc2/src/toma/mod.rs:132-141`) (riesgos, modo 5).
4. **Avisos falsos de `review` (fricción 7).** En `rutas_del_plan` (`crates/tc2/src/regla4d/alcance.rs:36-61`), un fichero oculto sin carpeta (`` `.gitignore` ``) cuenta como ruta citada (hoy lo descarta la condición de extensión, `alcance.rs:51-55`); y `avisos_4d` (`crates/tc2/src/revision/mod.rs:699-717`) suma las rutas citadas entre comillas invertidas en `## Criterios de aceptacion` del `tarea.md`, con la misma regla (riesgos, modo 6). `no-instalado:taskcodetwo:code-quality-reviewer`: se comprueba con el plugin `taskcodetwo` instalado que no sale tras TASK-224; si sale, se anota en la tabla con su causa (sin código nuevo aquí).
5. **MENOR de la fricción 10.** `crates/tc2/tests/hallazgos.rs:24` atribuye el aislamiento a `GIT_DIR` y `:52` lo pone aunque es inerte (el aislamiento es el techo, `:42`): se quita la variable y se corrige la cabecera.
6. **Tabla de cierre (criterio 3)** en el `## Resultado`, con la tabla de abajo actualizada al estado real del día del cierre.

| # | Fricción | Dónde queda |
|---|---|---|
| 1 | Partes troceadas con la 0.23 heredan la rama de la madre | Corregida aquí (punto 3) |
| 2 | No hay orden para devolver al plan | Corregida aquí (punto 2) |
| 3 | `tc2 identidad` sin `personas.yml` | Corregida aquí (punto 1) |
| 4 | `doctor` da `status-line pegar-a-mano` aunque ya esté | No se corrige: es diseño documentado (`crates/tc2/src/init/inventario.rs:416-434`, C2 de TASK-028: no lee el fichero para no decir «pendiente» de algo hecho) y no la cubre ninguna parte de TASK-210 (TASK-228, 229 y 230 tratan exclude, gitignore, versionar, el worktree de estado y las guías). Se propone una tarea nueva: que `doctor` lea `.claude/settings*.json` y dé ok si la status line ya está |
| 5 | `desinstalar` escribe en stderr | TASK-231 |
| 6 | `new --tipo` sin `chore` | TASK-233 |
| 7 | `desviacion:.gitignore` y `no-instalado:...code-quality-reviewer` | Corregida aquí la desviación (punto 4); el `no-instalado`, comprobado tras TASK-224 (punto 4) |
| 8 | `finish` sin nada visible al acabar bien | TASK-231 |
| 9 | `auto` sobre terminada da `rechazada` | TASK-231 |
| 10 | `GIT_DIR` inerte en `tests/hallazgos.rs` | Corregida aquí (punto 5) |
| 11 | `plan` nombra agentes del plugin legado | TASK-224 (terminada); aquí solo se comprueba que no hay regresión |
| 12 | `auto` da `revisoras=[]` en riesgo alto | TASK-224 (terminada); solo comprobar regresión |
| 13 | `autorrevision` rechaza 4D con detalle y no dice el formato | TASK-232 |
| 14 | `auto` abre el PR sin autorrevisión | TASK-231 |
| 15 | Rondas locales que no cuentan y abiertos sin CI | TASK-232 |
| 16 | `finish` no registra tokens por fase | TASK-233 |

Las entradas 17, 18 y 19 de `hallazgos-210.md` se añadieron después del troceo y no son de la lista de 16 de TASK-225: el Resultado las nombra como pendientes de tarea propia (`trocear`, `worktree-motivo=error` sin causa en `finish`, estimación que ignora el troceo).

## Reutilizacion (Regla 4D)

- `Liberar` y su orden — `crates/tc2/src/ciclo/liberar.rs` y `crates/tc2/src/ciclo/mod.rs:37-46`: mismo molde (operación de la rama de estado + comprobación previa del worktree) para `Replanificar`; misma familia en `desde_anotacion`.
- `git::worktree_publicado` — `crates/tc2/src/git/worktree.rs:68` (usos: `auto/mod.rs:201`, la orden de `liberar`): la única comprobación de «lo que se perdería».
- Re-planificación de `plan` — `crates/tc2/src/plan/operacion.rs:381-391` y `crates/tc2/src/plan/plantillas.rs:242`: el rediseño tras volver al plan no se reimplementa.
- `alta::rama_de` y `git::partes_de_rama` — `crates/tc2/src/alta.rs:707`, `crates/tc2/src/git/rama.rs:219`: la rama derivada y su inversa, las de siempre.
- `asignable` — `crates/tc2/src/identidad.rs:154`: se parte en dos en vez de copiar sus comprobaciones.
- `rutas_del_plan` — `crates/tc2/src/regla4d/alcance.rs:36`: la misma regla para los criterios.
- Nuevo: `Replanificar` y su orden (no hay ninguna transición que devuelva `en-curso` a `en-diseno`). Nada más.

## Desacuerdos entre roles, y como se resuelven

- **Qué estados admite `replanificar`.** Arquitectura propone solo `en-curso`; riesgos pide además rechazar `en-revision` por el PR abierto. Coinciden; riesgos añade el motivo. Queda: solo `en-curso`.
- **`sin-publicar`.** Arquitectura lo rechaza «porque es lo mismo que al liberar»; riesgos solo exige `cambios-sin-guardar` por el criterio. Gana arquitectura (más seguro): un trabajo con commits sin publicar también se perdería si después se libera o se quita el worktree.
- **Identidad.** Arquitectura la ve como su mayor preocupación por cambiar una decisión explícita (C8); riesgos, por la frontera RR-04. Misma solución (solo en `tc2 identidad`, `quien_ejecuta` intacto); riesgos añade el test de que con caché y sin lista `start`/`approve` siguen rechazando, que se adopta.
- **Friccion 4.** Arquitectura propone motivo y tarea nueva; riesgos señala que el plan de TASK-225 la mandaba a TASK-210, que está descartada y troceada sin cubrirla. No discrepan: la tabla no cita TASK-210.
- Coincidencia alta, con ambos roles partiendo del diseño verificado de TASK-225: no es consenso independiente.

## Riesgos aceptados y que los contiene

- Caché de una cuenta aún no listada (riesgos, modo 1) — no autoriza nada: `resolver` y `quien_ejecuta` exigen la lista al usarla; test.
- Una tarea replanificada queda con worktree y rama vivos en `en-diseno` (riesgos, estados intermedios) — es lo deseado: `start` tras `approve` los reutiliza (`crates/tc2/src/toma/mod.rs:270-279`).
- Un tc2 viejo que lee la fila `replanificar` (riesgos, compatibilidad) — las filas se leen como texto; se comprueba en la implementación que estimación y métricas no fallan con una fase desconocida.
- La rama derivada de una parte heredada deja la vieja (de la madre) sin tocar (riesgos, vuelta atrás) — aceptado; nunca se borra una rama.
- La tabla depende de que TASK-231, 232 y 233 estén cerradas (riesgos, modo 7) — la tabla se escribe con el estado real del día del cierre, citando la tarea concreta.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- Criterio 1 (orden idempotente que rechaza con cambios sin commit):
  1. Unitario en `crates/tc2/src/ciclo/liberar.rs`: `en-curso` → `en-diseno` con `plan_aprobado: false` y una fila `replanificar`, el resto del `tarea.md` byte a byte; repetir → `sin-cambios`; `en-revision`/`terminada` → `estado-no-valido`. Mutación: no tocar `plan_aprobado` → rojo.
  2. Integración en `crates/tc2/tests/liberar.rs` (repo temporal): con un fichero sin commit en el worktree, `replanificar` → `rechazada motivo=cambios-sin-guardar` y la rama de estado no cambia; limpio → `ok` con `arreglo=tc2 plan TASK-NNN`, y `start` tras `approve` reutiliza el worktree.
- Criterio 2 (`tc2 identidad` sin `personas.yml`):
  1. Integración en `crates/tc2/tests/identidad.rs` (el C8 cambiado): sin lista y con la API simulada, `identidad ok rol=persona id=1001 login=carlos lista=sin-personas`, la caché existe y el aviso trae `- {id: 1001, login: "carlos"}`; con una cuenta `Bot`, `rechazada` y sin caché.
  2. Integración en `identidad.rs`: con esa caché y sin lista, `start` sin terminal sigue dando `sin-personas` (RR-04). Mutación: relajar `resolver` → rojo.
- Criterio 3 (tabla): no es de código; lo comprueba la revisión contra la lista de TASK-225. Para las correcciones sin criterio propio: 1 unitario en `crates/tc2/src/toma/operacion.rs` (parte `en-diseno` con la rama de la madre → la toma escribe la derivada; `en-curso` → sigue `rama-invalida`) y 1 unitario en `crates/tc2/src/regla4d/alcance.rs` (`` `.gitignore` `` citado no da desviación; un fichero no citado ni en plan ni en criterios sí). Van por encima del presupuesto del criterio 3 porque cubren fricciones (1 y 7) que no tienen criterio propio.

## Lo que necesita decision de una persona

- Aprobar el cambio del comportamiento C8 de `tc2 identidad` (sin lista: verifica, guarda caché y avisa, en vez de rechazar sin llamar a la API).
- Aprobar el nombre de la orden nueva, `tc2 replanificar`.
- Aprobar la fricción 4 como no corregida, con la propuesta de tarea nueva.
- El plan entero, con `tc2 approve`.

## Troceo

Pasa de 60 min (100) y no se trocea: el criterio 3 obliga a cerrar aquí la tabla de toda la lista, y las tres correcciones con criterio (identidad, replanificar) más las dos sin él (rama heredada, avisos) son pequeñas e independientes; trocearlas multiplica los ciclos de plan, revisión y cierre (y la tabla tendría que esperar a todas igual). Carlos decidió el troceo en 4 y pidió no volver a trocear.

## Decisiones de la persona

- 2026-12-19, Carlos: la fricción 3 (`tc2 identidad` sin `personas.yml`) entra en esta parte (criterio 2).
- 2026-12-19, Carlos: troceo de TASK-225 en 4 partes; esta es la d y cierra la tabla.
- Resuelta en automático con la opción más segura: sin lista, `tc2 identidad` verifica y guarda la caché pero no autoriza nada; la lista se sigue exigiendo en cada uso (no se adopta «el dueño del repo como única persona implícita», que debilitaría RR-04).
- Resuelta en automático: `replanificar` solo desde `en-curso`, rechaza con `cambios-sin-guardar` y con `sin-publicar`, quita `plan_aprobado` y no toca rama, worktree ni artefactos.
- Resuelta en automático: `start` solo deriva una rama nueva si la heredada no es del id y la tarea aún no está empezada.
- Resuelta en automático: la fricción 4 no se corrige aquí (diseño documentado y fuera de TASK-228/229/230); se propone tarea nueva. Las 17-19 quedan para tareas propias.
- Resuelta en automático: la tabla se escribe con el estado real del día del cierre; si alguna de TASK-231/232/233 sigue abierta, se cita como pendiente en esa tarea.
