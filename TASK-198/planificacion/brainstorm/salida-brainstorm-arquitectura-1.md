## Enfoque
G6 (URL del PR): el puerto `Plataforma` (crates/tc2/src/plataforma/mod.rs:426) solo devuelve el número del PR; ningún adaptador lee `html_url` ni `web_url` (grep sin resultados). Se propone un método `url_pr(&self, pr: u64) -> Option<String>` en el trait, que cada adaptador implementa con lo que ya guarda (`GitHub.repo` "dueno/repo" y su base; GitLab con su ruta de proyecto). `revision::review_en` añade `.con("url", ..)` junto a `pr` (revision/mod.rs:630-634), y `auto` lo copia en la lista de claves de auto/mod.rs:429.
G3 (ayuda): `tc2 ayuda <orden>` sale de `USO_*` y `QUE_*` del catálogo (referencia.rs `de_orden`/`entradas`). Se extiende el texto de `QUE_IDENTIDAD` (i18n/catalogo/identidad.rs:95) y `QUE_PLAN` (i18n/catalogo/plan.rs:9). Ningún mecanismo nuevo de ayuda.

## Piezas y límites
- `Plataforma::url_pr` + impl en github.rs y gitlab.rs: se extiende el trait. `abrir_pr` devuelve un Informe con solo `pr=N`; leer la URL de la respuesta de crear no vale, porque la rama idempotente `sin-cambios` (operaciones.rs:99-103, `a.abierto()`) solo conoce el número. Derivarla cubre todos los caminos con una sola fuente.
- Clave `url=` en la línea de `review` (revision/mod.rs ~630): se extiende el Informe; añadir una clave es compatible con el contrato clave=valor.
- `url` en `auto::review` (auto/mod.rs:429): se extiende la lista `["pr", REVISION_IA, ...]`.
- Texto de `QUE_IDENTIDAD` y `QUE_PLAN` (es y en). `NECESITA_TERMINAL` (identidad.rs:99) ya dice "TC2_TOKEN_PERSONA" y el terminal: se reutiliza su redacción.
- `docs/referencia.md` y `docs/referencia.en.md` se regeneran con `referencia::markdown`, no a mano.

## Orden de construcción
1. Textos `QUE_IDENTIDAD` y `QUE_PLAN` (es y en), con las reglas de `cada_uso_tiene_su_que_y_nombre_unico` (referencia.rs:156): una línea, sin `{`, sin `|`. Regenerar los docs.
2. `url_pr` en el trait más las impl de GitHub y GitLab.
3. `.con("url", ..)` en `review_en` y "url" en la lista de `auto`.
4. Actualizar el comentario de contrato de la línea de `review` (revision/mod.rs:44 y auto/mod.rs:38-41).

## Alternativas descartadas
- Parsear `html_url`/`web_url` de la respuesta de crear PR: falla en la rama `sin-cambios` y obliga a cambiar `Creado::Pr(u64)` y `abierto()` en los dos adaptadores.
- Añadir `PrAbierto.url`: arrastra a `prs_abiertos`, que no lo necesita.

## Desacuerdos previstos
- Con riesgos: la ayuda (`QUE_*`) es una sola línea sin `{` ni `|`; explicar TC2_TOKEN_PERSONA y el terminal cabe justo. Posición: no crear un campo "nota" en `Entrada`; condensarlo en el `QUE_`.

## Suposiciones no verificadas
- Que GitHub y GitLab guarden lo necesario para la URL web (leer `GitHub` en github.rs:405 y `GitLab`); la `Base` de la API (`api.github.com`) no es la web.
- Que `docs/referencia*.md` tengan test de deriva contra `referencia::markdown`.
- Que `finish` sin workflow siga en TASK-209 y no haya que tocarlo aquí.
- Que `tc2 review` no tenga otra salida con `pr=` fuera de revision/mod.rs:630 (los `con_pr` de la línea 530 son errores: decidir si llevan `url`).
