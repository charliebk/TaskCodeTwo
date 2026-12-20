# Plan — TASK-228: doctor parte a: ok en exclude, gitignore y versionar tras migrar (troceo de TASK-210)

(Respuesta del único rol, arquitectura, publicada con tc2 plan guardar; sin unificador: el plan señala lo que el rol no cubrió.)

## Enfoque propuesto

Duracion estimada: 70 min (de la rama abierta al cierre con merge; señales: 9 ficheros de producción (`huella.rs`, `init/inventario.rs`, `init/aplicar.rs`, `git/rama.rs`, `estado/montaje.rs`, `migrar/historia.rs`, `migrar/aplicar.rs`, `migrar/marcador.rs`, `doctor/estado.rs`), 3 tests nuevos y 2 expectativas que cambian, 2 criterios)

Causa verificada (no es de lectura ni de BOM): hay un juez y varios escritores que exigen cosas distintas.
- El juez es `doctor` (`doctor/estado.rs:90` `instalacion`), que reutiliza `init::plan` y exige `huella::LINEAS_EXCLUDE` = [`/.taskcodetwo/worktrees/`, `/tareas/`] y `huella::LINEAS_GITIGNORE` = [`/tareas/`, `/.taskcodetwo/`] (`huella.rs:88,92`). Con una línea que falte, `init` da `Decision::Crea` y `de_accion` (`doctor/estado.rs:123`) lo convierte en `aviso motivo=falta arreglo=tc2-init`.
- `tc2 actualizar` solo escribe `/tareas/`: en `.gitignore`, `migrar/historia.rs:193` `con_tareas_ignoradas` (commit de `actualizar/formato-2`, línea 316); en `exclude`, `estado/montaje.rs:242,312` al montar.
- Comprobado en Topoplanet (solo lectura, 2026-12-19): `.git/info/exclude` termina en `/tareas/\n` sin BOM y `git show develop:.gitignore` acaba en `/tareas/`; le faltan `/.taskcodetwo/worktrees/` y `/.taskcodetwo/`, como decía el plan de TASK-210. `git status -- .gitignore .taskcode/config.yml` sale limpio.
- (D) `init/inventario.rs:735` `versionar` dispara `motivo=sin-versionar` con `los_toca || sin_versionar` (línea 745): con `git status` limpio, basta que `init` fuera a añadir una línea a `.gitignore` para decir «sin versionar», que es falso.

Orden de construcción:
1. `huella.rs` es la única regla de «misma línea». Se mueven `faltan` y `misma_linea` desde `init/inventario.rs:33,42` (hoy `pub(super)`) a `huella` como `pub(crate)`. Se añade `pub(crate) fn con_lineas(texto: &str, lineas: &[&str]) -> String`, la parte pura de `init/aplicar.rs:91` `anadir` (respeta CRLF y no pega la línea a la anterior).
2. `init/aplicar.rs::anadir` llama a `huella::con_lineas` y solo hace la lectura y la escritura del fichero.
3. `git/rama.rs`: `tiene_linea` (línea 268, comparación exacta) se borra y `excluir` y `esta_excluida` usan `huella::misma_linea`. Así el escritor y el juez dicen lo mismo de `/tareas` frente a `/tareas/`. Se añade `pub(crate) fn excluir_todas(git, principal, op)`, el bucle sobre `LINEAS_EXCLUDE` que hoy vive en `init/aplicar.rs:33-35`; ese sitio pasa a llamarla.
4. `estado/montaje.rs:242,312`: las dos llamadas `excluir(.., &format!("/{CARPETA}/"))` pasan a `excluir_todas`. Montar `tareas/` es el punto por el que pasan `init`, `tc2 actualizar` (`migrar/aplicar.rs:553` `montar`) y el montaje en un clon: un solo escritor deja `exclude` completo.
5. `migrar/historia.rs:193` `con_tareas_ignoradas` se sustituye por `huella::con_lineas(gitignore, &LINEAS_GITIGNORE)`. El commit de `actualizar/formato-2` lleva las dos líneas.
6. Marcador de `actualizar` (`migrar/marcador.rs:23`): se añade `#[serde(default)] pub exclude_worktrees: bool`, igual que `completa` (línea 39). Un marcador viejo se lee con `false`, `VERSION` sigue en 1 y `exclude_tareas` no cambia de sentido. `migrar/aplicar.rs:105` lo rellena con `!esta_excluida(.., LINEAS_EXCLUDE[0])`, y `vuelta_atras` (línea 664) quita también esa línea cuando es `true`. La constante `EXCLUDE_TAREAS` (línea 26) se cambia por `huella::LINEAS_EXCLUDE[1]`, con una prueba de que es `/tareas/`.
7. `versionar` (`init/inventario.rs:735`) separa dos motivos. `sin-versionar` solo sale con `status --porcelain` no vacío (es cierto y gana si coinciden). El motivo nuevo, `cambia-al-iniciar`, sale cuando `init` crearía o cambiaría `config` o `gitignore` con el árbol limpio. Los dos llevan la misma `orden` de `git add` y `git commit`, que es lo que la persona hace después de `init`.
8. `doctor/estado.rs:118` `de_accion`: `Decision::Persona if motivo == "cambia-al-iniciar"` da `aviso motivo=cambia-al-iniciar arreglo=tc2-init`, por el mismo patrón que ya usa con `sin-token` (línea 125). En `doctor`, lo primero es `tc2 init`; el commit lo pide `init` después.

Resultado esperado:
- Una migración nueva deja `exclude`, `.gitignore` y `versionar` en `ok` (criterio 1).
- Topoplanet, migrado antes, sigue avisando: `exclude` y `gitignore` con `aviso motivo=falta arreglo=tc2-init`, y `versionar` con `aviso motivo=cambia-al-iniciar arreglo=tc2-init`. Ningún `falla` y ningún `sin-versionar` falso (criterio 2). No se relaja ningún aviso cierto.

## Reutilizacion (Regla 4D)

- `huella::LINEAS_EXCLUDE` y `LINEAS_GITIGNORE` (`huella.rs:88,92`) son la única lista de líneas. Hoy las usan `init/aplicar.rs:33,230`, `init/inventario.rs:114,155`, `desinstalar/proyecto.rs:160,313` y el test de `huella.rs:155-158`. Se suman `estado/montaje.rs:242,312` (vía `excluir_todas`), `migrar/historia.rs:316` y `migrar/aplicar.rs:26,105,665`.
- La regla de línea se mueve, no se copia:
  - `init/inventario.rs:33` `faltan` y `:42` `misma_linea` pasan a `huella`; sus usos son `inventario.rs:114,155` y `init/aplicar.rs:104`.
  - Se borran los tres criterios distintos que había: `git/rama.rs:268` `tiene_linea` (exacto), el `matches!` de `migrar/historia.rs:196` (acepta `tareas` sin barra) y la comparación exacta de `desinstalar/proyecto.rs:315`, que pasa a `huella::misma_linea`.
- `git/rama.rs:274` `sin_lineas` se queda con su comparación exacta, a propósito. Borra solo lo que `tc2` escribió tal cual y nunca una línea parecida que escribió la persona. Lo usan `quitar_exclusion` (línea 283) y `desinstalar/proyecto.rs:160`.
- `excluir_todas` es nueva porque el bucle de `init/aplicar.rs:33-35` se necesitaría en un segundo sitio (montaje). Se extrae para no copiarlo.
- `huella::con_lineas` es nueva porque la lógica de añadir líneas está hoy mezclada con E/S en `init/aplicar.rs:91-116`, y `historia` la necesita sobre un texto, no sobre un fichero. Se extrae y `anadir` la llama: es la misma función, no otra parecida.
- Marcador: se sigue el precedente de `completa` (`marcador.rs:36-40`, `#[serde(default)]`), sin versión nueva de formato.
- `de_accion` (`doctor/estado.rs:118`): se reutiliza su patrón de caso especial (`sin-token`, línea 125); no se crea otro hallazgo.

## Lo que el rol no cubrio

- Testing: no lo miró un rol de testing. El plan de pruebas de abajo es de arquitectura y no garantiza que las mutaciones elegidas sean las más finas.
- Riesgos: no se lanzó un rol de riesgos en esta parte. Reaprovecho los riesgos ya verificados en el brainstorm de TASK-210 (`salida-brainstorm-riesgos-1.md`, puntos 4, 5 y 6), pero los bordes nuevos de este diseño no los ha revisado nadie más:
  - montaje que escribe dos líneas;
  - `tiene_linea` → `misma_linea` en `excluir`.
- Dominio: no se lanzó. Queda sin revisar:
  - si `/.taskcodetwo/worktrees/` en `exclude` sobra cuando `.gitignore` ya trae `/.taskcodetwo/`. No se toca: quitar líneas de `LINEAS_*` sería relajar el juez.
  - si `tareas` sin barra inicial equivale a `/tareas/`. Gana el criterio estricto de `init` porque está prohibido relajar los avisos.
- Contra los criterios:
  - El criterio 1 lo cubre el paso 5 (gitignore), el 4 (exclude) y el 7 (versionar).
  - El criterio 2, los pasos 7 y 8, más el `aviso motivo=falta arreglo=tc2-init` que ya da `de_accion`.

## Riesgos aceptados y que los contiene

- Cambia el contrato de salida: `versionar` tiene un motivo nuevo, `cambia-al-iniciar`, que también sale en `tc2 init` (misma `Accion`). Lo contiene ajustar en esta parte `tests/init.rs:978`, cuyo repo no tiene `config` ni `.gitignore` y `status` sale vacío, así que pasará a `cambia-al-iniciar`. La implementación busca con grep otros filtros por `sin-versionar` (status line, plugin).
- `excluir` con `misma_linea`: un `exclude` con `/tareas` (sin barra) ya no recibe `/tareas/`. Ignora lo mismo, así que se acepta. Lo contiene que `doctor` lo juzga igual.
- `.gitignore` con `tareas/` o `tareas` (sin barra inicial): la migración añadirá `/tareas/`. Hoy no lo hace (`historia.rs:936-937`), así que cambia esa expectativa del test `gitignore_con_tareas`. Es una línea redundante e inocua; se acepta por coherencia con `init`.
- Montar `tareas/` escribe también la línea de worktrees en clones e `init`: idempotente e inocua. `tc2 start` (`git/rama.rs:234`) sigue llamando a `excluir_worktrees`, que ya no tiene nada que hacer.
- Topoplanet y TaskCodeTwo siguen avisando hasta un `tc2 init`. Añadir `/.taskcodetwo/` a su `.gitignore` versionado pide un PR en cada proyecto. Lo contiene el `arreglo=tc2-init`; `doctor` no escribe nada.
- Un marcador de una migración a medias de antes del cambio no sabe que se añadió la línea de worktrees, así que su vuelta atrás la deja en `exclude`. Es inocua y no versionada; se acepta.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

- C1 — `tests/actualizar_proyecto.rs`: migración completa con el flujo de `verde_publica_las_dos_ramas_y_pide_pr` (línea 976) y después `doctor` por la API de la biblioteca. `instalacion exclude`, `gitignore` y `versionar` salen `ok` (o `versionar` no sale). Mutación: dejar `con_tareas_ignoradas` (solo `/tareas/`) en `historia.rs:316`, o volver a `excluir` solo `/tareas/` en `montaje.rs:312`, lo pone rojo.
- C1 — `migrar/marcador.rs` (unitario, junto a `marcador_sin_completa`) y `migrar/aplicar.rs` (`vuelta_atras`):
  - un marcador sin `exclude_worktrees` se lee con `false`;
  - con `exclude_tareas` y `exclude_worktrees` en `true`, la vuelta atrás deja `exclude` sin las dos líneas.
  - Mutación: ignorar el campo en `vuelta_atras` lo pone rojo.
- C2 — `tests/doctor.rs`: repo preparado con `init` y llevado al estado de Topoplanet. Para eso, `exclude` y `.gitignore` se recortan a solo `/tareas/` y el `.gitignore` se confirma. `doctor` da:
  - `instalacion exclude aviso motivo=falta arreglo=tc2-init`;
  - `instalacion gitignore aviso motivo=falta arreglo=tc2-init`;
  - `instalacion versionar aviso motivo=cambia-al-iniciar arreglo=tc2-init`;
  - ningún `falla` y ningún `sin-versionar`.
  - Mutación: volver a `los_toca || sin_versionar` → `sin-versionar` lo pone rojo.
- Expectativas que cambian, que no son tests nuevos:
  - `tests/init.rs:978` pasa a `motivo=cambia-al-iniciar`;
  - `migrar/historia.rs:933-939` se reescribe sobre `huella::con_lineas` con las dos líneas.
- Solo la CI que toca: `cargo test -p tc2` de `actualizar_proyecto`, `doctor`, `init` y las unitarias de `huella`, `migrar` e `init`, con su propio `target` (memoria: no solapar verificaciones).

## Lo que necesita decision de una persona

- Aprobar el plan con `tc2 approve TASK-228`. Ninguna parte se implementa sin esa aprobación.
- Lo demás ya está decidido (ver la última sección).

## Troceo

No se trocea (Carlos ya troceó TASK-210 en tres partes). Pasa de 60 min (70), pero partirla rompería la coherencia que es justo el arreglo:
- la regla única de `huella`, los escritores (montaje e historia) y el juez (`versionar`/`de_accion`) tienen que cambiar juntos;
- una parte con solo los escritores dejaría a `doctor` diciendo `sin-versionar` falso;
- una parte con solo el juez dejaría `init` y `doctor` discrepando.
- Los 10 minutos de más son el ajuste de dos expectativas existentes, no alcance nuevo.

## Decisiones de la persona

- Carlos, 2026-12-19, «lo recomendado»: TASK-210 se trocea en 210a/210b/210c y esta es la 210a.
- Carlos, 2026-12-19: el criterio 1 de TASK-210 se cumple si una migración nueva da ok y el Topoplanet ya migrado avisa con su arreglo (`tc2 init`), sin relajar avisos ciertos. Este plan no quita líneas de `LINEAS_*` ni ablanda `faltan`.
- Resuelto en automático con la opción más segura (Carlos pidió seguir siempre en automático):
  - `sin_lineas` (borrar) sigue exacto; solo detectar usa `misma_linea`, para no borrar nunca una línea escrita por la persona.
  - El marcador gana un campo con `serde(default)` y no sube de versión, para no dejar sin leer marcadores existentes.
  - El arreglo de `cambia-al-iniciar` en `doctor` es `tc2-init`, no `git commit`. Con el árbol limpio, un commit no arregla nada.
  - `tareas` sin barra inicial no cuenta como `/tareas/` (criterio estricto de `init`).
