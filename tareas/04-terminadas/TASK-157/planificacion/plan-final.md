# Plan — TASK-157: Regla 4D: Adaptadores de plataforma

Plan del rol brainstorm-arquitectura, el único que resolvió `taskctl plan`, a partir del borrador del orquestador y comprobado contra `develop` en f6552e4. No se han revisado los riesgos, la estrategia de pruebas ni las reglas de dominio. La regla de negocio que se da por buena (el revisor no lee el estado de las puertas ni el plan, y la persona tiene que estar en la lista) no se ha contrastado con F1-4 ni con F1-13.

## Enfoque propuesto

Duracion estimada: 75 min

Toca 7 ficheros de código (`plataforma/{github,gitlab,operaciones,puertas,conexion,mod}.rs` y `doctor/plataforma.rs`) y 3 de tests (`tests/plataforma.rs`, `tests/plataforma_gitlab.rs` y `tests/comun/adaptadores.rs`). Son 7 criterios más el arrastre MEN-2 de TASK-153. Se hace un commit por ID, en este orden:

1. **4D-26: un solo sitio para los nombres de las operaciones.**
   - `LEER_PERMISOS_CI`, `FIRMA_COMMIT`, `IDENTIDAD` y `LEER_PLAN` se quitan de `github.rs` y `gitlab.rs` y pasan como `pub(crate) const` a `operaciones.rs`.
   - Los literales pasan a usar esas constantes: `mod.rs:504` (`"leer-plan"`) y `doctor/plataforma.rs:57` y `:231` (`"leer-permisos-ci"`).
   - `head_cambiado` se traslada de `conexion.rs:273-279` a `operaciones.rs`, que es quien produce las líneas de `merge-pr`. Así `conexion` no pasa a depender de `operaciones`.
2. **4D-22: la entrada neutral de las lecturas.**
   - En `operaciones.rs` se crea `sin_revisor(op, rol) -> Paso<()>`. Sustituye 7 bloques `if rol == Rol::Revisor { return Err(rol_no_valido(..)) }`:
     - `estado_puertas`: `github.rs:468` y `gitlab.rs:601`;
     - `leer_plan`: `github.rs:794` y `gitlab.rs:933`;
     - `leer_revision`: `github.rs:589`;
     - `operaciones.rs:153` y `:226`.
   - Se crea también `entrada_estado(rol, exigir_persona: impl FnOnce() -> Paso<()>)`, con el mismo patrón de cierre que `entrada_merge`. La usan `estado_puertas` de github y de gitlab con `|| self.exigir_persona(op)`.
3. **4D-23:**
   - El test del revisor de `tests/plataforma.rs:531-534` pasa a usar un adaptador con `Rol::Revisor` y a comprobar la línea exacta `estado-puertas rechazada motivo=identidad rol=revisor`, sin ninguna petición al mock.
   - Se añade el mismo caso para GitLab.
4. **4D-24: tests de la validación de entrada**, en `tests/plataforma.rs` junto a `sha-invalido`:
   - `abrir-pr` con la rama no válida, con la base no válida, con el título vacío y con el título con un carácter de control;
   - `leer-puertas` con la rama `a..b`.
5. **4D-25:** `fixture(plataforma, caso)` y `exigidas(&f)` pasan de `tests/plataforma_gitlab.rs:65-80` a `tests/comun/adaptadores.rs`, y `tests/plataforma.rs` las usa.
6. **4D-27:** se borran `puertas::mergeado` y `puertas::pr_cerrado`, que no tienen ningún llamador.
7. **4D-28 (A1-12):** el bloque de `gitlab.rs:682-688` pasa a ser `!p.allow_force_push && solo_nivel(&p.merge_access_levels, MAINTAINER)`.
8. **Arrastre MEN-2 de TASK-153:**
   - `head_cambiado`, ya en `operaciones`, pasa a ser `mismo_head(pr, leido: Option<&str>, sha) -> Paso<()>`, que compara con `==`.
   - La usan `github.rs:669` y `gitlab.rs:776-780`.
   - En el Resultado se anota que `merge-pr --sha` en mayúsculas sale ahora con uso `sha-invalido`, como consecuencia de TASK-153.

**No se trocea**, aunque la estimación pase de 60 min (decisión 5). La ola viene dimensionada de la auditoría y todo cae en el módulo `plataforma`. Los pasos 2 y 8 dependen del paso 1, y trocear la tarea obligaría a pasar dos veces la suite completa (unos 35 min cada una).

## Reutilizacion (Regla 4D)

- **Se usa lo que ya hay:** las constantes y el patrón de cierre de `operaciones.rs` (`entrada_merge`), `rol_no_valido`, `segun_estado` y `merge_fallido` (dónde viven las líneas neutrales), `solo_nivel`, `comun/adaptadores.rs` y el patrón de test de `leer-puertas` con revisor.
- **Lo que se crea:** `sin_revisor`, que sustituye 7 bloques, y `entrada_estado`, que sustituye 2. `mismo_head` es `head_cambiado` trasladada.
- **Lo que se borra:** `puertas::mergeado`, `puertas::pr_cerrado`, 4 pares de constantes y 3 literales.
- **Lo que no se toca:**
  - `LEER_REVISION` (`mod.rs:282`), porque es pública para `tests/revision.rs` y tiene una sola definición;
  - los nombres de operación de `prueba.rs`, que son el doble de los tests;
  - `modelo()` de las dos baterías de tests (decisión 3).
- **Búsquedas hechas con grep:** `== Rol::Revisor`, `rol_no_valido`, `exigir_persona`, `head_cambiado`, `eq_ignore_ascii_case`, los literales de operación, `mergeado(`, `pr_cerrado(`, `exigir_impuestas` y `fixtures/plataforma`.

## Riesgos aceptados y que los contiene

- **Las líneas de contrato de las dos plataformas no cambian**, salvo `merge-pr --sha` en mayúsculas, que es el arrastre. Lo vigilan las baterías de `tests/plataforma*.rs`, que comparan línea a línea, y los 6 casos de RR-15.
- **Pasar de `eq_ignore_ascii_case` a `==`.** Si la API devolviera un sha en mayúsculas, saldría `head-cambiado`, es decir, falla cerrado. Con lo que deja pasar `es_sha` (solo minúsculas), las dos comparaciones dan lo mismo: es un mutante equivalente, y así se dice en el Resultado.
- **Los E2E con tokens reales (`#[ignore]`) no se ejecutan:** queda dicho en el Resultado.
- **Lo que no se ha mirado:** los modos de fallo (rol de riesgos) y las reglas de negocio (rol de dominio).

## Plan de pruebas

- **4D-22 (2 tests):** `leer_plan` con revisor en GitHub y en GitLab, con la línea exacta y sin ninguna petición. Mutante: vaciar `sin_revisor` o `entrada_estado` → rojo en estos 2 y en los 2 de 4D-23.
- **4D-23 (2 tests):** revisor en `estado_puertas` de GitHub y de GitLab. Mutante: borrar la llamada a `sin_revisor` en `entrada_estado`.
- **4D-24 (5 aserciones):** las cuatro de `abrir-pr` y la de `leer-puertas`, cada una con `uso motivo=..` y sin ninguna petición. Mutante: borrar cada condición de `operaciones.rs:71`, `:74` y `:223`.
- **4D-25 a 4D-28:** sin tests nuevos; son refactor o borrado. Para 4D-28 ya existen los casos G01 de `tests/plataforma_gitlab.rs`.
- **Arrastre (1 aserción):** `merge_pr(12, &SHA.to_ascii_uppercase())` da `merge-pr uso motivo=sha-invalido` sin ninguna petición.
- **Tests pesados:** ninguno.

## Lo que necesita decision de una persona

Respuestas de la persona (Carlos, consigna del 2026-11-26: «continua con las siguientes tareas consecutivamente; si necesitas respuestas usa la opcion recomendada»):

1. `merge-pr --sha` en mayúsculas se rechaza (consecuencia de la regla única de SHA de TASK-153) y se fija con un test: sí (opción recomendada).
2. Todas las constantes de operación viven en `operaciones.rs`, incluida `LEER_PLAN`. `LEER_REVISION` se queda en `mod.rs`, porque es pública para los tests: sí.
3. No se unifica ahora `modelo()` de las dos baterías de tests. Se anota en el Resultado como duplicación vista y fuera de esta ola (cambiaría más de 20 llamadas y se saldría del objetivo): sí (opción recomendada).
4. Se aprueba con `taskctl approve`: lo decide la consigna.
5. No se trocea aunque la estimación sea de 75 min, por los motivos del Enfoque: sí (opción recomendada).

## Cambios respecto al borrador

El rol de arquitectura cambió el borrador del orquestador en estos puntos:

- **Cabecera:** ahora dice que se lanzó un rol y qué no se ha cubierto.
- **4D-26:** `head_cambiado` se traslada a `operaciones` en vez de importar `MERGE_PR` en `conexion`, porque eso crearía una dependencia en sentido contrario. Se añaden los literales de `doctor`.
- **4D-22:**
  - `exigir_persona` va como cierre, porque no hay un trait común.
  - Se separa `sin_revisor` en una función propia.
  - Pasa de 4 sitios a 7.
  - Se añaden tests de `leer_plan`.
- **MEN-2:** la comparación vive una sola vez, en `mismo_head`, y se dice que el paso a `==` es un mutante equivalente.
- **4D-24:** se cubren por separado la base no válida y el título con carácter de control.
- **Duración:** pasa de 60 a 75 min.
- **Decisiones:** se añaden la 3 y la 5.
