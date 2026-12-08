# Plan — TASK-062b: guía de una página y ensayo cronometrado (parte b de TASK-062)

(Respuesta del único rol de brainstorm, arquitectura, volcada por quien orquesta. Con un solo rol no hay unificador ni desacuerdos que resolver. Lo que el rol no cubrió va en su propia sección.)

## Enfoque propuesto

Duracion estimada: 110 min (de la rama abierta al cierre con merge; señales: 2 documentos nuevos de unas 100 líneas (`docs/guia.md`, `docs/guia.en.md`); 1 fichero de código de producción (`INTRO` del catálogo) y regenerar `docs/referencia*.md`; 2 tests en un fichero existente y una línea de `README.md`; 3 criterios; ensayo cronometrado con plataforma real (unos 15 min de preparación y unos 30 de ensayo, más rehacer la guía si falla). la tarea madre estimaba 90 min y sube 20 por el ensayo con GitHub real)

Qué se crea y qué se extiende, en este orden:
1. **Enlace desde la referencia.** `INTRO` (es y en) de `crates/tc2/src/i18n/catalogo/referencia.rs` enlaza la guía: `[guía](guia.md)` y `[guide](guia.en.md)`. `INTRO` solo lo usa `referencia::markdown`. Se regenera con `TC2_ESCRIBIR_REFERENCIA=1 cargo test -p tc2 --test referencia`.
2. **`docs/guia.md`, a mano:** qué es tc2 (2 líneas); comprobar que estás listo (`tc2 doctor`, `tc2 identidad`); la primera tarea por el camino normal (`tc2 new "<título>" --objetivo "..." --criterio "..."`, `/auto TASK-001`, y las dos puertas de la persona: `tc2 approve TASK-001`, y aprobar el PR en la plataforma y `tc2 finish TASK-001`); la alternativa con órdenes sueltas (`tc2 plan`, `tc2 start`, `tc2 guardar`, `tc2 review`, `tc2 finish`); si algo falla (`tc2 status`, `tc2 ayuda <orden>`, enlace a `referencia.md`); un único aviso de convivencia en blockquote, el único sitio con `taskctl`. Ejemplos con id concreto (`TASK-001`) y la frase «cámbialo por el que te dio `tc2 new`»; vocabulario neutro («PR/MR», «la plataforma»); usos copiados de `docs/referencia.md`.
3. **`docs/guia.en.md`**, misma estructura línea por línea.
4. **`README.md`**: en `## Documentos`, una viñeta con la guía (es y en) y la referencia.
5. **Tests 1 y 2 en `crates/tc2/tests/referencia.rs`.** El montaje del entorno aislado de `cada_orden_de_la_referencia_existe_en_el_binario` pasa a una función local `entorno_aislado(&Fixture)` que usan los dos tests.
6. **Ensayo cronometrado.**
   - Preparación (fuera del cronómetro): clon del repo de pruebas de los E2E (`TC2_E2E_REPO`, App como agente y `TC2_E2E_TOKEN` como persona) en `%LOCALAPPDATA%\pruebas-claude\TaskCodeTwo\task-062b-ensayo`; `tc2 init` con el `tc2` de la rama si hace falta, y el plugin del repo.
   - Ejecución (con cronómetro): una sesión nueva de Claude Code sin contexto (`claude -p`, cwd en el clon) recibe solo `docs/guia.md` y «eres una persona nueva; haz tu primera tarea».
   - En `## Resultado`: inicio y fin en UTC (`date -u`), cada orden, cada espera de CI (se resta), tiempo bruto y neto, y dónde dudó la sesión; cada duda se corrige en la guía y se vuelven a pasar los tests 1 y 2.
   - Limpieza: se borra la carpeta; el merge de la tarea de ensayo en `develop` del repo de pruebas se anota.
   - Promesa honesta: una sesión de Claude sin contexto, con solo la guía, llega de un repo preparado a una tarea terminada, y cuánto tarda en neto. No se promete el tiempo de una persona, ni máquina limpia (TASK-071), ni GitLab. Si no se cierra el ciclo, se anota hasta dónde llegó y por qué; nunca «cumplido» a secas.

## Reutilizacion (Regla 4D)

- `comun::Fixture::nueva`, `Fixture::entorno` y `comun::correr`: lanzan el binario real en carpeta aislada. «El parser real» es `ejecutar_en` (`lib.rs:125`); no hay función pura de parseo.
- El montaje del entorno aislado de `tests/referencia.rs` se saca a una función local (copiarlo sería IMPORTANTE).
- `ruta(fichero)` de `tests/referencia.rs` para leer `docs/guia*.md`; `README.md` con `..` desde `docs`.
- `TC2_ESCRIBIR_REFERENCIA` y `referencia_publicada_es_la_generada` cubren el cambio de `INTRO`.
- `.github/scripts/comprobar-repo.sh` ya comprueba los enlaces relativos de `README.md` y `docs/*.md`; el test 2 solo comprueba que el enlace existe.
- Repo e identidades E2E de `tests/plataforma_e2e.rs` para el ensayo; no se crea repo nuevo.
- Nuevo: un partidor mínimo de palabras con comillas dobles, local al test (no hay `shlex` ni equivalente en `crates/`).
- Nuevo: cada `/x` de la guía tiene su `plugin/skills/x/SKILL.md` (`Path::exists`; `inventario::skills_de` es `pub(crate)`).
- Descartados: test en `xtask` (no depende de `tc2` a propósito), comprobaciones en `comprobar-repo.sh` (partiría la comprobación y bash no lanza el parser), `tests/guia.rs` aparte (duplicaría `ruta` y el entorno).

## Lo que el rol no cubrio

- Criterio 1: el número del tope no lo fija arquitectura (decisión 1).
- Criterio 2: sin recorrido completo de riesgos sobre órdenes que miran el repo antes que los argumentos (riesgo 1); sin revisar las reglas de negocio de la guía.
- Criterio 3: no se ha verificado el estado del repo de pruebas (`develop`, ruleset, check de revisión de IA, `tc2 init`) ni cómo se instala el plugin: en `plugin/` solo hay `bin/` y `skills/auto`, sin `.claude-plugin/plugin.json` (comprobado también por quien orquesta).
- Igualdad GitHub/GitLab (RR-15): solo en la redacción.
- Los «dos lectores» (persona y agente): solo en la forma del ensayo.
- Sin roles de riesgos, testing ni dominio en esta ronda.

## Riesgos aceptados y que los contiene

1. **Falso verde del test 1**: una orden que mira el repo antes que los argumentos nunca llega al parser. Lo contiene un control por orden: la misma línea con `--opcion-que-no-existe-062b` tiene que dar código 2; si no, se lanza en un repo de `Fixture` o va a una lista cerrada de excepciones con motivo. Nunca se quita el control.
2. **Efectos al lanzar órdenes de la guía** (`new`, `start`, `review`): carpeta fuera de repo (`GIT_CEILING_DIRECTORIES`), carpetas de usuario en la `Fixture`, sin credenciales. La guía no lleva `init`, `actualizar`, `desinstalar` ni `release`.
3. **El ensayo no cierra el ciclo** (CI, plugin no cargado en `claude -p`, identidades): `## Resultado` dice hasta dónde llegó; el criterio queda pendiente o derivado a TASK-071, nunca «cumplido» a secas.
4. **Un agente no mide a una persona**: la promesa dice «una sesión de Claude sin contexto».
5. **La guía se desfasa** con cambios de usos (TASK-173/174/175): el test 1 en CI.
6. **El ensayo ensucia `develop` del repo de pruebas compartido**: se acepta y se anota (no verificado a fondo que los E2E no dependan de su contenido).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

Criterio 1 (guías existen, caben en el tope y están enlazadas): 1 test nuevo, ligero.
- Test 2, `guias_caben_en_el_tope_y_estan_enlazadas`: cada guía existe y tiene como mucho `TOPE` líneas; `README.md` contiene `docs/guia.md` y `docs/guia.en.md`; `referencia::markdown(Es/En)` contiene `guia.md` / `guia.en.md`. Rojo si se pasa el tope, se borra la viñeta o se devuelve `INTRO` a su texto anterior.

Criterio 2 (órdenes pasan el parser; `taskctl` solo en el aviso): 1 test nuevo, de peso medio (unos 60-80 lanzamientos del binario, sin red ni git remoto; no pesado).
- Test 1, `ordenes_de_las_guias_pasan_el_parser`: por guía, las líneas `tc2 ` de los bloques de código, partidas respetando comillas, no salen con 2 ni con «orden desconocida»; su control con `--opcion-que-no-existe-062b` sí sale con 2; cada `/x` tiene su `plugin/skills/x/SKILL.md`; toda línea con `taskctl` empieza por `>` y hay como mucho un aviso; hay al menos una línea `tc2 ` y una `/auto`. Rojo si `--objetivo` pasa a `--objetivoo`, si se pone `/autom`, si se añade `taskctl start TASK-001` en un bloque o si se quita el brazo `revision::NOMBRE` del `match`.

Criterio 3 (ensayo cronometrado): 0 tests automáticos; prueba manual pesada (unos 45 min, red y GitHub real), no va en CI. Evidencia en `## Resultado`.

No cuenta como nuevo: `referencia_publicada_es_la_generada` cubre el cambio de `INTRO`.

## Decisiones de Carlos (2026-12-08)

- 1. Tope: 100 líneas por guía, contando el aviso de convivencia.
- 2. Plugin: el camino principal que se enseña, se prueba y se cronometra son las órdenes `tc2` (`new`, `plan`, `approve`, `start`, `guardar`, `review`, `finish`). `/auto` aparece como atajo opcional para quien tenga el plugin, porque hoy no hay manifiesto (`plugin/.claude-plugin/plugin.json`) y una persona no puede instalarlo; la guía se revisa cuando el plugin se publique (F9). El test 1 sigue comprobando que cada `/x` citada tiene su `plugin/skills/x/SKILL.md`, pero ya no exige que haya una línea `/auto` (solo al menos una `tc2 `). El ensayo no depende de cargar el plugin.
- 3. Puertas del ensayo: las hace quien dirige el ensayo con la cuenta persona E2E (`TC2_E2E_TOKEN`); la sesión sin contexto para en cada una y ese tiempo cuenta en el neto.
- 4 y 5. Repo del ensayo: el repo de pruebas compartido con los E2E; su `develop` guarda el merge del ensayo y se anota. Si no permite cerrar el ciclo, se anota el ensayo parcial (hasta dónde llegó y por qué) y el criterio 3 se deriva a TASK-071, sin prepararlo aquí.
- Troceo: TASK-062b es una parte y no se vuelve a trocear (regla de taskctl). Pasa de 60 min solo por el ensayo con plataforma real, que no se puede separar: sin la guía no hay ensayo, y la guía se corrige con lo que el ensayo encuentre.

## Lo que necesita decision de una persona

Resuelto en la sección anterior. 
Este plan no vale hasta que Carlos lo apruebe con `taskctl approve`. No se implementa nada antes.

1. Tope de líneas por guía (propuesta: 100, con el aviso).
2. Instalación del plugin para la persona nueva y nombre de la skill (`/auto` o con prefijo del plugin): en `plugin/` no hay manifiesto, así que hoy una persona no puede instalarlo.
3. Quién hace de persona en las puertas del ensayo (propuesta: quien dirige el ensayo, con la cuenta persona; la sesión para en cada puerta, como manda la skill).
4. Si el repo de pruebas no permite cerrar el ciclo: prepararlo aquí (riesgo de pasar la estimación) o ensayo parcial y criterio 3 derivado a TASK-071.
5. Usar el repo de pruebas compartido con los E2E y dejar en su `develop` el merge del ensayo, o un repo aparte.
