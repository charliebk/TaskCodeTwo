# Brainstorm — TASK-209e, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a337d395a5bb8612e

## Enfoque
Es un cambio solo de documentación más una aserción: en el paso 5 de `docs/guia.md` y de `docs/guia.en.md` se sustituye el paréntesis «un merge a mano lo deja sin cerrar» / «a manual merge leaves it unclosed» y se añade un bloque corto sobre el modo sin puertas (`modo_revision: local`, `tc2 review TASK-001 --informe <dir>`, `finish` tras el merge de la persona).
La comprobación va en `crates/tc2/tests/referencia.rs`, ampliando el test que ya fija «lo que tc2 exige a la persona». No se toca código de producción. Las guías ya están en el tope de 100 líneas, así que hay que ganar líneas en otro sitio de la misma guía, no subir el tope.

## Piezas y límites
- `docs/guia.md` y `docs/guia.en.md`, paso 5 — se extienden. El modo sin puertas va dentro del paso 5 o en un `###` justo después de él, no en un documento aparte, porque el criterio es que «las guías lo explican». Verificado: las dos tienen hoy exactamente 100 líneas (`TOPE = 100`, `tests/referencia.rs:150`). Toda línea nueva obliga a compactar otra, por ejemplo la del paso 5 que empieza por «`review` (con `tc2` en el PATH...)» o la de la sección «Atajo».
- Bloque de código con la orden local — se extiende el contrato que ya hay. Toda línea `tc2 ...` dentro de un bloque de código la ejecuta el parser real en `ordenes_de_las_guias_pasan_el_parser` (`referencia.rs:207`). Por eso conviene poner `tc2 review TASK-001 --informe ../informe` en un bloque, con una ruta concreta en el estilo de `../resultado.md`: así lo cubre sin test nuevo. `hallazgos validar/veredicto` no se cita: lo hace el agente o `/auto` (`delegar=local`, TASK-209b).
- `guias_dicen_lo_que_exige_a_la_persona` (`referencia.rs:289`) — se extiende, no se crea un `#[test]` nuevo. Su docstring ya es «cada guía dice lo que tc2 exige a la persona, en el paso en que lo exige», y tiene el cierre `pos` y el recorte del tramo tras `finish`. Un test aparte duplicaría `pos` y el recorte por `\n#` (4D). Hacen falta dos aserciones, una por mutación: (1) la frase vieja no está en ninguna de las dos guías; (2) `modo_revision: local` y `review TASK-001 --informe` aparecen en el tramo entre `## 5` y el siguiente encabezado de nivel 2.
- Límite que se cruza: el tramo tras `finish` se corta en el primer `\n#` (`referencia.rs:333`) y tiene que seguir conteniendo `revision-ia`, `regla-4d-sin-informe`, `](ci/revision-ia.md` y `revision-ia=ok`. Si el bloque local se pone como `###` después de `finish`, ese texto de CI tiene que quedar antes del `###`.
- `docs/referencia{,.en}.md` y el catálogo i18n — no se tocan. TASK-209a ya los dejó al día con `--informe`, y el test byte a byte de la referencia no depende de las guías.
- `docs/ci/revision-ia.md` — no se toca. El enlace con ancla y su sección siguen igual: el modo sin puertas se añade, no reemplaza al de CI.

## Orden de construcción
1. Aserciones nuevas en `guias_dicen_lo_que_exige_a_la_persona`, con rojo observado contra las guías actuales: la frase vieja está y falta `modo_revision: local`.
2. Reescribir el paso 5 de `guia.md`: quitar el paréntesis, añadir el bloque sin puertas y compactar hasta ≤100 líneas.
3. Lo mismo en `guia.en.md`, línea a línea paralela a la española para que los tramos casen en los dos idiomas.
4. Las dos mutaciones: reintroducir la frase vieja en una guía y quitar el bloque local de la otra. Las dos tienen que dar rojo; luego se restauran.

## Alternativa descartada
- Subir `TOPE` a 110 o 120 — reabriría la decisión 1 del plan de TASK-062b («una página») sin nombrarla, y el problema se repetiría en la próxima tarea que toque las guías. Compactar cuesta lo mismo y mantiene la decisión.
- Llevar el modo sin puertas a un `docs/sin-puertas.md` enlazado, como precedente de `ci/revision-ia.md` — no cumple «las guías explican el modo», y añade un tercer sitio que mantener en dos idiomas.

## Desacuerdos previstos
- Con testing — probablemente pedirá un `#[test]` propio para TASK-209e. Mi posición: ampliar `guias_dicen_lo_que_exige_a_la_persona`, que ya tiene el contrato «paso en que lo exige» y los helpers de tramo; separarlo duplica `pos` y el recorte.
- Con riesgos — es posible que pida contar en la guía cada rechazo del modo local (`rama-sin-mergear`, `sin-merge-de-la-rama`, squash/fast-forward, GitLab `no-soportada`). Mi posición: con el tope de 100 líneas no cabe. La guía dice el camino feliz y remite a `tc2 ayuda finish`, porque los errores ya dicen qué hacer.

## Suposiciones no verificadas
- Qué frase sustituye a «un merge a mano lo deja sin cerrar» es una decisión de dominio. Según los Resultados de 209c/209d, `finish` cierra tras un merge a mano en `local` y en `ci` en GitHub, pero en `ci` en GitLab rechaza con `no-soportada`; hay que confirmar con dominio qué se promete.
- No he comprobado que `tc2 review TASK-001 --informe ../informe` en una carpeta vacía salga sin código 2 y que, con la opción inventada, sí salga con 2. Hay que mirar el parser de `review` en `crates/tc2/src` (la orden de `review` con `--informe`).
- No he mirado si `/auto` en `local` necesita algo de la persona que la guía tenga que decir. Hay que mirar la viñeta `delegar=local` de `plugin/skills/auto/SKILL.md`.
- No he comprobado que `modo_revision: local` se escriba así en `.taskcode/config.yml`; lo tomo del Resultado de 209a. Hay que confirmarlo en el esquema de config.
