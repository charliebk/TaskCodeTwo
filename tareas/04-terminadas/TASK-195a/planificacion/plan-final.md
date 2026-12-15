# Plan final — TASK-195

- Rol: `brainstorm-arquitectura` (un rol, sin unificador)
- Agente: ae93802c3bfb08266

## Enfoque propuesto
Duracion estimada: 60 min (parte a del troceo; la tarea entera estimaba 120 min)

Señales: documentación en dos guías y un test en un fichero que ya existe, más una CI y una o dos rondas de revisión. El ensayo con un subagente lleva tres esperas a la persona (en TASK-071b fueron 529 s) y depende de TASK-196b (ver «Troceo»).

Restricción que manda (comprobada): `docs/guia.md` y `docs/guia.en.md` tienen ya 100 líneas cada una. `crates/tc2/tests/referencia.rs` (`TOPE = 100`, `guias_caben_en_el_tope_y_estan_enlazadas`) se pone rojo si se pasa de ahí, y solo admite un bloque `>`. Cada línea `tc2 ...` de un bloque de código pasa por el parser real (`ordenes_de_las_guias_pasan_el_parser`). Por eso lo nuevo se escribe reescribiendo lo que hay y enlazando fuera, no añadiendo texto.

En orden:
1. **Párrafo de entrada**: «ya preparado» pasa a decir qué es: `tc2 init`, la identidad del agente y el workflow de revisión IA instalado, que `init` no instala (N4). Enlace a `ci/revision-ia.md#lo-que-hay-que-crear-la-persona`.
2. **§1 (G1, G4)**: `tc2 identidad` la lanza la persona en su terminal con `TC2_TOKEN_PERSONA` y queda en caché. Un agente o la línea `!` no cuentan como terminal; sin ella, `plan` se rechaza con `identidad cache=falta`. Si `doctor` falla, se para y se arregla lo que dice.
3. **§3 (G2, G5)**: lo que deja `plan` (`planificacion/brainstorm/`, `plan-final.md` con la sección «Reutilización (Regla 4D)»). `approve` en el terminal de la persona, con el token y con `gpg.format` y `user.signingkey` de Git.
4. **§4 y §5 (G3, G6)**: `guardar` con varias rutas; `review` desde la carpeta de la tarea; `pr=N`. `finish` exige el informe del check `revision-ia`; sin el workflow sale `regla-4d-sin-informe`, y relanzar `review` no lo arregla: hay que instalar el workflow (mismo enlace).
5. **`docs/guia.en.md`**: el mismo cambio (está bajo los mismos tests).
6. **Test nuevo** en `crates/tc2/tests/referencia.rs`.

Para no pasar de 100 líneas se comprimen «Atajo: el modo automático» y «Si algo falla», que absorbe lo de `doctor`, y se acorta la frase de `resultado.md`.

## Reutilizacion (Regla 4D)
- Ya existe: `GUIAS`, `ruta`, `ordenes_de`, `TOPE` y `Fixture` de `crates/tc2/tests/referencia.rs`. El test nuevo recorre `GUIAS` como los dos que hay. Precedente: la comprobación C2 de TASK-184 en el mismo test.
- Fuente del texto: los mensajes del catálogo (`i18n/catalogo/identidad.rs:100`, `plan.rs:94`, `git.rs:66`, `ciclo.rs:131`), con las mismas palabras clave.
- Instalar el workflow: se enlaza «Lo que hay que crear (la persona)» de `docs/ci/revision-ia.md`, sin copiarla.
- Nuevo: solo la función de test `guias_dicen_lo_que_exige_a_la_persona`. Los tests que hay miden longitud, enlaces y parser, no lo que la guía dice de la persona. No se crea ningún documento.
- Fuera de alcance, y para una tarea de seguimiento porque son código: el texto de `tc2 ayuda identidad|plan`, el mensaje de `finish` que propone relanzar `review` y la URL de `review`.

## Desacuerdos entre roles, y como se resuelven
Un solo rol: no hay desacuerdos. Ni riesgos ni dominio han revisado el plan. Lo que el rol no comprobó:
- si la caché de identidad caduca;
- qué valores de `gpg.format` admite `approve`;
- el código de `finish`;
- qué fallos de `doctor` bloquean.

La guía solo afirmará lo que esté comprobado en el código al redactar.

## Riesgos aceptados y que los contiene
- Quitar texto útil para caber en 100 líneas: lo contienen los tests de tope, parser y aviso, y la revisión.
- Que la guía y el catálogo digan cosas distintas: el test exige los mismos identificadores en las dos guías.
- Que se rompa el enlace a `ci/revision-ia.md`: el test comprueba que el fichero existe.
- La guía en inglés enlaza un documento que solo está en español: se acepta y se anota.

## Plan de pruebas
Una sola función en `crates/tc2/tests/referencia.rs` que recorre `GUIAS`:
- **Criterio 1**: `TC2_TOKEN_PERSONA` y «terminal» aparecen antes de la primera línea `tc2 plan`. Mutación: mover la explicación detrás de `plan`, o borrar el token.
- **Criterio 2**: entre la primera línea `tc2 approve` y la línea `tc2 start` aparecen `gpg.format` y `user.signingkey`. Mutación: quitar uno de los dos o sacarlo de la sección.
- **Criterio 3**: cerca de `tc2 finish` aparecen el enlace a `ci/revision-ia.md` y `regla-4d-sin-informe`, y el fichero existe. Mutación: borrar el enlace o cambiar el motivo.
- **Criterio 4**: el ensayo con su registro UTC en `evidencia/registro-ensayo.md`, en la parte b.
- Regresión: `guias_caben_en_el_tope_y_estan_enlazadas` y `ordenes_de_las_guias_pasan_el_parser` siguen en verde.

## Lo que necesita decision de una persona
1. Trocear (recomendado, como 196a/196b y 071a/071b): la parte a son los criterios 1-3; la parte b es el ensayo hasta `finish` y depende de TASK-196b (token de la suscripción de la persona).
2. No subir el tope de 100 líneas (decisión 1 de TASK-062b); si no cabe, se le pregunta a la persona.
3. La tarea de seguimiento de G3 y G6 (código) se da de alta al cerrar la parte a.
4. El ensayo de la parte b necesita tres esperas de la persona en su terminal.

### Decision de Carlos (2026-12-14)

- Trocear en 195a y 195b (lo recomendado). La 195b depende de TASK-196b.

## Troceo

### Parte a: guia y test en el repo
Duracion estimada: 60 min

Las dos guías y el test `guias_dicen_lo_que_exige_a_la_persona`.

- [ ] docs/guia.md y docs/guia.en.md explican tc2 identidad (terminal, TC2_TOKEN_PERSONA, cache) antes de tc2 plan (G1), con test en crates/tc2/tests/referencia.rs
- [ ] docs/guia.md y docs/guia.en.md dicen que tc2 approve necesita gpg.format y user.signingkey de Git (G2), con test
- [ ] docs/guia.md y docs/guia.en.md dicen que finish exige el workflow de revision IA y que hacer sin el, enlazando docs/ci/revision-ia.md (G3, N4), con test

### Parte b: ensayo hasta finish
Duracion estimada: 60 min

Ensayo con un subagente sin contexto en el repo E2E, con la revisión IA de la suscripción ya configurada (depende de TASK-196b).

- [ ] Un ensayo con un subagente sin contexto llega a tc2 finish sin tropiezos de G1-G6, con registro UTC en evidencia/registro-ensayo.md

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-14: TASK-195a, TASK-195b, todas en la misma rama. Este plan es el de TASK-195a; las demas partes se planifican al empezarlas.
