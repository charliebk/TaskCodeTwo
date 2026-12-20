# Plan — TASK-227: F9-3 parte b: aplicar y deshacer la cadena 2.x y prueba 2.0 a 2.1 (troceo de TASK-065)

(Lo consolida el unificador a partir de 2 roles: arquitectura, riesgos; los desacuerdos se señalan, no se promedian. Plan de referencia: el plan-final de la TASK-065, sección «Parte b», y el de la TASK-226, de la que depende; verificado contra `develop` dfa8b4df.)

## Enfoque propuesto

Duracion estimada: 75 min

**Corrección al plan original** (arquitectura): la config (`.taskcode/config.yml`, `config/mod.rs:39`) vive en la rama de código, no en la de estado: la lee `config::de_base` de `origin/develop` (`config/mod.rs:581`) y la migración 0.16 la escribe en el commit de `actualizar/formato-2` (`historia.rs:309-320`). La transacción de `recuperar.rs` (`RecuperarLegado`, l. 230-265) escribe en la rama de estado y no sirve para esto. La cadena escribe un commit de código y no toca la rama de estado ni `tareas/`.

Pasos de la aplicación (`--plan <hash>`), en `migrar/cadena_aplicar.rs` (nuevo; `cadena.rs` de la TASK-226 sigue puro):

1. **Despacho** (`migrar::planificar_orden`, `migrar.rs:1082`): `preparar_aplicacion` (l. 1195) se parte en `abrir_clon` (l. 1222, ya existe: worktree enlazado y cerrojo sin espera) y la clasificación del marcador de la 0.16. Con el cerrojo tomado se lee `formato_de` de la config de `HEAD`; si `n < cadena.actual`, el plan es de cadena y **el marcador no se clasifica**: si existe `actualizar/previo.json`, `rechazada motivo=migracion-pendiente` sin tocar nada (riesgos, su riesgo 1). Si no es de cadena, el camino de hoy sin cambios.
2. **Validación**: `aplicar::validar` (`aplicar.rs:35`) tal cual, salvo que la exigencia de `config_2` (l. 61-63) pasa a ser solo para planes sin `cadena`. Hash distinto → `plan-distinto`; precondiciones → `precondicion`.
3. **Rama previa**: si existe `refs/heads/actualizar/cadena`, `rechazada motivo=rama-cadena-previa` con el arreglo `tc2 actualizar --deshacer` (riesgos; ver desacuerdo 1).
4. **Commit**: `git::estado::construir_commit_de_entradas` (`git/estado.rs:506`) con padre `plan.base`, las entradas de `entradas_de_arbol(base)` (l. 456) y un único `Cambio::nuevo(config::RUTA, <config del plan>)`; mensaje `taskcodetwo: formato 2 a 3` con los trailers `Actualizado-desde: <base>`, `Rama-previa: <rama>` y `Plan: <hash>`. No mueve ninguna ref.
5. **Rama**: `git branch actualizar/cadena <commit>` (`Subcomando::Branch`, como `historia::fijar`, l. 439-445); sin `-f`, falla si la rama apareció entretanto.
6. **Cambio**: `git switch -q --no-guess actualizar/cadena` con `aplicar::cambiar` (`aplicar.rs:563`, pasa a `pub(super)`). Si falla: `borrar_rama(RamaPropia::Cadena, commit)` y `vuelta-atras=hecha`; si el borrado también falla, `vuelta-atras=parada` con lo que hay que hacer a mano (patrón `aplicar::a_mano`, l. 475).
7. **Salida**: `actualizar ok desde=2 hasta=3 rama=actualizar/cadena plan=<hash>` y un diagnóstico: publicar la rama y abrir el PR como cualquier cambio de código. **Sin `push`** (ver decisiones).

`--deshacer` (`migrar::orden`, l. 1052): si existe `actualizar/cadena` y no hay marcador de la 0.16, `cadena_aplicar::deshacer` con el cerrojo: árbol limpio; la punta lleva los tres trailers y su padre es `Actualizado-desde` (si no, `cadena-con-cambios`); no es antecesora ni de `Rama-previa` ni de `origin/develop` (`config::BASE`, `merge-base --is-ancestor`; si lo es, `cadena-mergeada`); ningún otro worktree la tiene sacada (`git/worktree.rs`; si no, `rama-en-uso`). Entonces `git switch` a `Rama-previa` si `HEAD` está en la cadena y `borrar_rama(RamaPropia::Cadena, punta)`. Sale `ok deshecha=si rama=<previa>`. Con marcador de la 0.16, `deshacer::orden` como hoy.

Piezas de soporte: `huella::RAMA_CADENA = "actualizar/cadena"` (junto a `huella.rs:39, 44`) y `RamaPropia::Cadena` (`git/puerto.rs:142-157`), para que `borrar_rama` (`git/puerto.rs:605`) pueda borrarla con el SHA viejo; textos en `i18n/catalogo/actualizar.rs`; contrato en `docs/referencia.md` (incluidos los motivos y clases de la TASK-226). El paso 2→3 de prueba y `cadena::PRUEBA` viven en `cadena.rs` bajo `#[cfg(test)]`; la prueba de extremo a extremo va dentro del crate con `orden_con` (TASK-226), porque el binario de `tests/` se compila sin `cfg(test)`.

Orden de construcción: `RamaPropia::Cadena` → `aplicar` con su vuelta atrás → reparto de `preparar_aplicacion` → `deshacer` → catálogo y referencia → pruebas.

## Reutilizacion (Regla 4D)

Se reutiliza:
- `git::estado::construir_commit_de_entradas` (`git/estado.rs:506`) y `entradas_de_arbol` (l. 456): el mismo commit de código que `historia::construir` (`historia.rs:301-320`).
- `Subcomando::Branch` como en `historia::fijar` (`historia.rs:431-448`); `aplicar::cambiar` (`aplicar.rs:563`); `Git::borrar_rama` (`git/puerto.rs:605`) con `RamaPropia`.
- Trailers en el mensaje y su lectura: `historia::trailer`/`lleva_trailer` (`historia.rs:338, 367`) y `git::estado::mensaje_de` (`git/estado.rs:280`).
- `abrir_clon` (`migrar.rs:1222`), `aplicar::validar` (`aplicar.rs:35`), `plan_distinto` (`migrar.rs:1290`), `aplicar::a_mano` (`aplicar.rs:475`) y el patrón de `historia::sin_ramas_previas` (`historia.rs:77-89`) para la rama previa.
- `git::commit_de`, `git::rama_actual` (`git/mod.rs:133, 203`), `config::BASE`.
- Pruebas: `crate::git::prueba` (`git/prueba.rs:37-67`) y el patrón de repos reales del crate (`historia_en_un_repo_real`, `historia.rs:617`; `mergeado`, `deshacer.rs:376`).

Se crea nuevo, con motivo:
- `migrar/cadena_aplicar.rs`: `aplicar::ejecutar` (`aplicar.rs:83-113`) construye la historia de `git subtree`, monta `tareas/`, publica dos ramas y escribe el marcador; para cambiar un fichero de código no hace falta nada de eso, y forzarlo mezclaría dos máquinas de estado.
- `RAMA_CADENA`/`RamaPropia::Cadena`: `borrar_rama` solo borra ramas de `RamaPropia` (única excepción a «nunca `refs/heads/*`»).
- No se reutiliza el `Marcador` (`marcador.rs:23`): un marcador de cadena en `actualizar/previo.json` lo leería `aplicar::clasificar` como una migración 0.16 a medias (riesgos). El estado de la cadena va en los trailers del propio commit.

## Desacuerdos entre roles, y como se resuelven

1. **Rama `actualizar/cadena` ya presente al aplicar (corte entre `git branch` y `git switch`).** Arquitectura propone adoptarla si cuadra (padre == base, `Plan:` == hash, misma config) y seguir desde el `switch`. Riesgos propone rechazar con `rama-cadena-previa` y que `--deshacer` la limpie. **Gana riesgos**: es la opción más segura, el corte deja todo recuperable con una orden y se ahorra un estado más que probar. Coste aceptado: tras un corte la persona lanza `--deshacer` y vuelve a aplicar.
2. **Qué comprueba `--deshacer` antes de borrar.** Arquitectura comprueba trailers, padre y que no sea antecesora de la rama previa. Riesgos añade `origin/develop` como segunda referencia de «mergeada» y que ningún otro worktree tenga la rama sacada (`update-ref -d` no mira worktrees, `git/puerto.rs:617-619`). **Gana riesgos**: son dos lecturas más y evitan un `HEAD` colgado y un «deshecha» falso.
3. **Publicar o no.** Arquitectura duda entre no publicar y el flujo de F9-2 (`esperando motivo=pr`); riesgos asume la vuelta atrás local. Coinciden en el fondo: **no se publica** (decisión anotada abajo).

Los dos roles coinciden en el todo o nada por composición en memoria: viene decidido por Carlos y del diseño de la TASK-226, no de que hayan visto lo mismo.

## Riesgos aceptados y que los contiene

- **`--deshacer` no cubre una cadena ya mergeada**: lo detecta (`cadena-mergeada`) y no toca nada; la vuelta atrás es un PR de revert.
- **Sin `push`**: el cambio llega a `develop` por un PR que abre la persona. Lo contiene el diagnóstico de la salida.
- **El camino de cadena no se ejerce en producción** (tabla real vacía): la prueba de extremo a extremo va dentro del crate con la cadena sintética; la regresión del binario sigue en `tests/actualizar_proyecto.rs`.
- **Una sola cadena a la vez** (nombre fijo `actualizar/cadena`): basta, porque una aplicación lleva al formato actual de una vez.
- **Corte tras `git branch`**: deja una rama que `--plan` nombra y `--deshacer` borra.
- **Fines de línea**: el «byte a byte» se comprueba sobre el árbol de trabajo, con la misma conversión antes y después.

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo). Todas dentro del crate, en repos reales con `crate::git::prueba` y `orden_con(…, &cadena::PRUEBA)`; el repo de prueba tiene `develop` con `formato: 2` y una rama `taskcodetwo/tareas` con un `TASK-001/tarea.md`.

- **C1 — formato 2 llega a la 2.1 de prueba con `--simular` y `--plan <hash>`, sin otra intervención, con tareas e IDs intactos.**
  1. `cadena_2_a_3_sin_intervencion`: `--simular` da el hash; `--plan <hash>` sale `ok desde=2 hasta=3 rama=actualizar/cadena`; `HEAD` en `actualizar/cadena`; la config es `---\nformato: 3\n` byte a byte; `git diff --name-only <base> HEAD` es solo `.taskcode/config.yml`; la ref de `taskcodetwo/tareas` y el blob del `tarea.md` no cambian.
  2. `marcador_016_viejo_no_se_toca`: con un `actualizar/previo.json` presente, `--plan` sale `migracion-pendiente`; marcador, refs y árbol iguales (riesgo 1 de riesgos).
- **C2 — deshacer devuelve config y tareas byte a byte y un fallo a mitad no deja nada a medias.**
  1. `deshacer_vuelve_byte_a_byte`: instantánea de ficheros del árbol y de refs antes de `--simular`; tras `--plan` y `--deshacer`, la misma; `actualizar/cadena` no existe.
  2. `cambio_fallido_vuelve_atras`: `.taskcode/` en solo lectura (como `solo_lectura`, `tests/actualizar_proyecto.rs:1709`) → `--plan` sale con `vuelta-atras=hecha`, sin rama y con la instantánea intacta.
  3. `corte_tras_crear_la_rama`: rama `actualizar/cadena` creada a mano sobre el commit esperado → `--plan` sale `rama-cadena-previa` sin escribir; `--deshacer` la borra y queda la instantánea inicial.
  4. `deshacer_no_borra_trabajo`: un commit encima de la cadena → `cadena-con-cambios`; la cadena mergeada en `develop` → `cadena-mergeada`; en ambos casos no se borra nada. Motivo para pasar de 3: es el riesgo 2 de riesgos (pérdida de trabajo) y no cabe en las otras tres sin mezclar fallos.
- **C3 — una segunda aplicación dice «nada que hacer» y no crea commits.**
  1. `segunda_aplicacion_sin_cambios`: tras aplicar, `--simular` y `--plan <el mismo hash>` salen `sin-cambios formato=3`; `git rev-list --all --count` y las refs no cambian.
- **C4 — el paso de prueba solo existe en tests; la tabla real queda vacía.**
  1. `cadena::tabla_real_vacia` (unitaria): `cadena::REAL.pasos.is_empty()` y `REAL.actual == FORMATO_ACTUAL` (el paso y `PRUEBA` están bajo `#[cfg(test)]`: fuera de las pruebas no compilan).
  2. Regresión del binario: `tests/actualizar_proyecto.rs::ya_migrado_uso_y_cli` (l. 219) sigue dando `sin-cambios simulado=si formato=2` y `formato: 3` sigue siendo `formato-nuevo`; y las de la migración 0.16 (l. 976-2473) en verde sin tocarlas.

## Lo que necesita decision de una persona

Nada abierto: lo que quedaba se resolvió con la opción más segura (Carlos pidió seguir en automático con lo recomendado) y queda anotado abajo. El checkpoint humano sigue siendo `tc2 approve`.

## Troceo

Pasa de 60 min (75) y no se trocea más. Motivo: la aplicación y el deshacer tienen que entregarse juntos; una parte que escribiera la cadena sin `--deshacer` incumpliría F1-12 («simular antes de aplicar y poder deshacer») y dejaría en `develop` una orden que escribe sin vuelta atrás. La prueba de extremo a extremo cubre las dos mitades en el mismo repo, y separarlas obligaría a duplicar el andamiaje de pruebas. Es ya la parte b de un troceo hecho por Carlos.

## Decisiones de la persona

- Carlos (2026-12-19): trocear la TASK-065 en dos partes, lo recomendado; la 2.1 de prueba es sintética bajo cfg(test) y un fallo a mitad de cadena es todo o nada.
- Resuelto con la opción más segura (automático, lo recomendado): la cadena **no publica**: rama local `actualizar/cadena` y PR que abre la persona; así aplicar y deshacer son locales y reversibles.
- Resuelto con la opción más segura: una rama `actualizar/cadena` ya presente al aplicar se rechaza (`rama-cadena-previa`) y se limpia con `--deshacer`; no se adopta automáticamente.
- Resuelto con la opción más segura: con un marcador de la migración 0.16 presente, la cadena no se aplica (`migracion-pendiente`) y no se clasifica ese marcador.
- Resuelto con la opción más segura: `--deshacer` de la cadena solo actúa antes del merge; una cadena mergeada se revierte por PR.
