# Plan — TASK-187c: marcador y escritura hasta `fijar` (55 min; criterio 10, y 2 y 3 hasta `fijar`) (parte c de TASK-187)

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min (de la rama abierta al cierre con merge; señales: 1 fichero nuevo `migrar/marcador.rs`; 4 que se extienden: `migrar.rs`, `migrar/aplicar.rs`, `git/rama.rs`, `desinstalar/proyecto.rs`; catálogo `i18n/catalogo/actualizar.rs`; 1 fichero de tests; 3 criterios, 2 de ellos con pasos de vuelta atrás. Si a mitad se pasa de 60, se corta por la vuelta atrás de exclude, que pasa a d: en c no tiene camino real, porque la línea `/tareas/` la añade `montar` en d, estado/montaje.rs:190 y :269).

**Qué devuelve `--plan` tras 187c.** Según el troceo (plan madre, «Parte c» y «Parte d»), c escribe hasta `fijar` y d hace el switch y el montaje. `adelantar` va dentro de `fijar` (historia.rs:268); el MEN-2 de TASK-186 es «falla `adelantar` con `actualizar/formato-2` ya creada». Propuesta, el **ensayo**: con plan válido, c escribe el marcador, `construir`, `fijar` y lanza a propósito la vuelta atrás completa; la salida sigue siendo `rechazada motivo=sin-aplicar plan=<hash>` (3), con 0 refs nuevas y sin marcador. En d ese punto se cambia por el switch.

Pasos, en orden de construcción:

1. **`Plan` lleva la base y la config convertida** (migrar.rs:121): `base: Option<String>` (el `c` de `planificar`, migrar.rs:495) y `config_2: Option<String>` (la `convertida` de migrar.rs:533), que `planificar` ya calcula y hoy tira. `Plan::hash` no cambia (solo mira `acciones`, migrar.rs:145). Así `aplicar` no relee `HEAD` (sin carrera) ni repite `formato2::config`.
2. **`validar` añade `config-a-declarar`** (aplicar.rs:18) tras los huecos: sin `--config` el plan lleva `a-declarar` (migrar.rs:359) y `construir` no tendría qué escribir. La firma no cambia.
3. **`migrar/marcador.rs` (nuevo)**: `struct Marcador { version, plan, rama, sha, exclude_tareas, formato2: Option<String>, estado: Option<String> }` con serde; `leer(comun) -> Result<Option<Marcador>, Informe>` (versión desconocida se rechaza), `escribir(&self, comun)` con `crate::escritura::atomica`, `borrar_carpeta(comun)`. Ruta `huella::en_comun(comun)/MARCADOR` (constante de migrar.rs:67).
4. **Orden de `orden` en modo `Plan`** (migrar.rs:637), tras la comprobación de worktree:
   - `dir_comun` (git/estado.rs:78) y `Cerrojo::tomar(&comun, ..)` (estado/cerrojo.rs:37); ocupado: `rechazada motivo=cerrojo`.
   - `marcador::leer`; si hay marcador: `rechazada motivo=migracion-a-medias`, sin tocar nada (la clasificación es de e).
   - Después `planificar`, `validar` y `aplicar::ejecutar(g, principal, comun, plan, &cerrojo)`. El cerrojo vive hasta el final de `orden`; `adelantar` no lo vuelve a tomar (transaccion.rs:597-640 no llama a `Cerrojo::tomar`), sin autobloqueo.
5. **`aplicar::ejecutar`**, en orden:
   - (a) Primera escritura del marcador: versión 1, hash, rama (`git::rama_actual`), `sha = plan.base`, `exclude_tareas` = si `/tareas/` NO estaba ya en `info/exclude`.
   - (b) `historia::construir`; haya salido bien o mal, se borra `<comun>/subtree-cache` justo después (MEN-3, también con éxito).
   - (c) **Segunda escritura con `formato2 = h.rama_formato2` y `estado = h.formato2`, ANTES de `fijar`** (ver decisiones): son los SHA exactos que `fijar` va a poner (`branch` sin `-f`; `adelantar` crea la rama local en ese SHA, transaccion.rs:630). Escrita tras `fijar`, un fallo de `adelantar` (MEN-2) dejaría el marcador sin SHA y el CAS tendría que usar memoria o `rev-parse`.
   - (d) `historia::fijar`.
   - (e) Ensayo: la vuelta atrás.
   - Un fallo en (b), (c) o (d) lanza la vuelta atrás y devuelve el informe del fallo original con `vuelta-atras=hecha`; si la vuelta atrás se para, `vuelta-atras=parada paso=<paso>`.
6. **`aplicar::vuelta_atras(g, principal, comun, &Marcador) -> Result<(), Informe>`**, se para en el primer paso que falla y deja el marcador:
   - **Ramas**: `taskcodetwo/tareas` y luego `actualizar/formato-2`. Con `commit_de`: no existe, se salta; en otro SHA, `rechazada motivo=rama-movida` sin borrar; en el SHA del marcador, `Git::borrar_rama(dir, RamaPropia::.., sha)` (puerto.rs:526, CAS con `update-ref -d`).
   - **Exclude**: si `exclude_tareas` y la línea está, se quita.
   - **Caché de subtree**.
   - **`.git/taskcodetwo/actualizar/`**, la última. `estado.lock` no se toca.

## Reutilizacion (Regla 4D)

Ya existe y se usa:
- `crate::escritura::atomica` (escritura.rs:34): temporal, renombrado y reintentos en Windows; mismo patrón que identidad.rs:265 y progreso/fichero.rs:224.
- `estado::cerrojo::Cerrojo` (el mismo `estado.lock` que d pasará a `montar_bajo`).
- `git::estado::dir_comun`, `huella::en_comun`, `git::commit_de`, `git::rama_actual`, `Resultado::Rechazada`.
- `Git::borrar_rama` (puerto.rs:526) y `RamaPropia::Formato2` (de 187a; test `borrar_formato_2_deja_la_rama_de_estado`, historia.rs:603).
- `historia::construir` y `historia::fijar` sin cambios; la limpieza es de `aplicar`.
- Tests: `Fixture`, `repo_adopcion`, `instantanea`, `hash_simulado`, `plan_sin_escribir` (actualizar_proyecto.rs:87/326/780/795) y `git::prueba::{carpeta, sh}`.

Duplicaciones que se unifican (buscados `exclude`, `excluir`, `borrar_rama`):
- **La inversa de `excluir`** está en línea en desinstalar/proyecto.rs:156-165. Se saca a `git::rama` una función pura `sin_lineas(texto, &[&str]) -> String` y `quitar_exclusion(git, principal, op, linea)`, junto a `excluir` (rama.rs:239). Desinstalar usa la función pura; los demás usos de `excluir` no cambian.
- **Salida de `borrar_rama` a `Result<(), Mensaje>`**: hoy solo en desinstalar/proyecto.rs:402, fijado a `RamaPropia::Estado`. Se sube a `git::rama` con la `RamaPropia` como parámetro y lo usan los dos sitios.

Lo nuevo:
- `migrar/marcador.rs`: no hay marcador ni diario de deshacer; `estado::transaccion` no vale (una sola ref con reintentos y push).
- `aplicar::ejecutar` y `aplicar::vuelta_atras`: `aplicar.rs` es el orquestador previsto (plan de 187b, punto 3).

Alternativas descartadas:
- Segunda escritura literalmente «tras fijar»: ver paso 5c.
- Dejar refs y marcador tras `fijar` sin ensayo: el repo quedaría a medias sin orden para deshacerlo hasta e, y el siguiente intento se rechaza con `rama-formato-2-previa` (historia.rs:73).

## Lo que el rol no cubrio

- Criterio 1: casos límite del marcador (JSON truncado o de otra versión, carpeta sin fichero) y concurrencia real del cerrojo entre procesos (terreno de riesgos, rol no lanzado).
- Criterio 2: no verificado qué hace `update-ref -d <ref> <sha>` con una ref empaquetada ni con reftable.
- Criterio 3: no comprobado en un repo real que la caché esté en `<comun>/subtree-cache/<pid>` (lo dice el MEN-3 de TASK-186).
- Dominio: nombres de motivos nuevos (`cerrojo`, `migracion-a-medias`, `config-a-declarar`, `rama-movida`) y código de salida de una vuelta atrás.
- La estrategia de pruebas no la ha revisado un rol de testing.

## Riesgos aceptados y que los contiene

- **El cerrojo crea `.git/taskcodetwo/estado.lock` también en los rechazos de 187b**: `plan_sin_escribir` («ni un byte en `.git`») fallaría. Lo contiene excluir ese fichero vacío de la instantánea del helper, en el mismo commit (arquitectura).
- **El ensayo deja objetos sueltos** en `.git/objects`: no alcanzables, `git gc` los poda; el criterio pide 0 refs y `status` limpio (arquitectura).
- **Borrar `subtree-cache` entero** puede pisar un `git subtree` ajeno simultáneo; aceptado en el plan madre (riesgos).
- **La vuelta atrás de exclude no tiene camino real en c**: test unitario del paso; d lo ejercita de verdad (arquitectura).
- **Hasta d, `--plan` hace todo el trabajo y lo deshace** (un split y cuatro commits por intento): no se publica versión entre c y d (arquitectura).

## Plan de pruebas

Tests de CLI en crates/tc2/tests/actualizar_proyecto.rs con repo real de la `Fixture`; pasos sueltos en los `mod tests` de aplicar.rs y marcador.rs. Fallos forzados desde fuera con ficheros `.lock` de git, sin ganchos en el código.

Criterio 1 (cerrojo, marcador y segunda escritura):
- `cerrojo_antes_del_marcador`: `estado.lock` tomado y `previo.json` corrupto: `--plan <h>` da `rechazada motivo=cerrojo`, no error de marcador. Mutación: leer el marcador antes del cerrojo.
- `marcador_con_los_sha_y_paro`: con `.git/packed-refs.lock`, `fijar` sale bien pero el `update-ref -d` falla: `vuelta-atras=parada`, `previo.json` con versión, rama, SHA previo, `exclude_tareas`, y `formato2`/`estado` iguales a `rev-parse` de las ramas. Mutación: quitar la segunda escritura o hacerla tras `fijar` con `rev-parse`.
- `marcador.rs::ida_y_vuelta`: escribir y leer da lo mismo, sin `.tc2-tmp-*`, y otra `version` se rechaza. Mutación: aceptar cualquier versión.

Criterio 2 (vuelta atrás por CAS):
- `aplicar.rs::rama_movida_rechaza_sin_borrar`: `actualizar/formato-2` movida: `rama-movida`, la rama, el marcador y la carpeta siguen. Mutación: borrar sin comparar o seguir tras el fallo.
- `aplicar.rs::exclude_solo_si_la_anadio`: con `exclude_tareas = true` quita `/tareas/`; con `false` la deja. Mutación: quitarla siempre.
- `fallo_en_fijar_vuelve_atras`: con `.git/refs/heads/actualizar/formato-2.lock` falla el `branch`: 0 refs nuevas, sin `previo.json`, sin `actualizar/`, sin `subtree-cache`, `status` limpio. Mutación: saltarse el borrado de la carpeta.

Criterio 3 (MEN-2 y MEN-3):
- `adelantar_falla_tras_formato_2`: con `.git/refs/heads/taskcodetwo/tareas.lock`, `formato-2` creada y `adelantar` falla: 0 refs nuevas, `status` limpio, sin caché. Mutación: escritura del marcador tras `fijar`.
- `plan_valido_ensaya_y_deja_limpio` (sustituye el control de `plan_distinto_y_plan_valido_sin_escribir`): `rechazada motivo=sin-aplicar plan=<h>`, 0 refs nuevas, sin `subtree-cache` ni `actualizar/`. Mutación: borrar la caché solo en la vuelta atrás de un fallo.

Ningún test pesado.

### Suposiciones no verificadas (para quien implementa)
- Un `.lock` de ref ya creado hace fallar `git branch`, y `packed-refs.lock` hace fallar `update-ref -d` sin afectar a la creación (backend files); probarlo antes de basar los tests en ello.
- `RamaPropia` tiene `Estado` y `Formato2` con `nombre()`.
- `Cerrojo` mantiene el bloqueo mientras vive el valor en `orden`.

## Lo que necesita decision de una persona

- Qué devuelve `--plan` con plan válido tras c (ensayo con `sin-aplicar`, o dejar refs y marcador con `motivo=fijada`).
- Segunda escritura del marcador antes de `fijar` en vez de «tras fijar» (contradice la letra del criterio 1 y la nota de TASK-187b en el ADR F1-12, punto 4, que se corregiría aquí).
- Con marcador presente en c: `rechazada motivo=migracion-a-medias`; sin `--config`: `rechazada motivo=config-a-declarar`; cerrojo sin espera (`Duration::ZERO`, como desinstalar); excluir `estado.lock` de la comprobación «sin escribir».
- Código de salida tras una vuelta atrás: el del fallo original con `vuelta-atras=hecha|parada`, o el 6 del ADR.
- El checkpoint humano es obligatorio: este plan no vale hasta que se apruebe con `taskctl approve`.

## Decisiones de Carlos (2026-12-12)

- Con plan válido, `--plan` hace el **ensayo**: marcador, `construir`, `fijar` y vuelta atrás completa; sale `rechazada motivo=sin-aplicar plan=<hash>` (3) con 0 refs nuevas. La parte d cambia ese punto por el switch.
- La segunda escritura del marcador va **antes de `fijar`**, con los SHA que `fijar` va a poner. Se corrige en esta tarea la letra del criterio 1 y la nota de TASK-187b en el ADR F1-12 (punto 4).
- Tras una vuelta atrás por fallo real: el informe y el código del fallo original, con `vuelta-atras=hecha` o `vuelta-atras=parada paso=<paso>`; sin código nuevo.
- Valen así: marcador presente da `rechazada motivo=migracion-a-medias` sin tocar nada; sin `--config`, `rechazada motivo=config-a-declarar`; cerrojo sin espera (`motivo=cerrojo`); el `estado.lock` vacío no cuenta como escritura en los rechazos de 187b.
