# Plan — TASK-062: F8-5 Guia de una pagina y referencia generada desde el codigo

(Lo consolida el agente unificador a partir de 4 roles de brainstorm lanzados en paralelo: arquitectura, riesgos, testing y dominio; son 4 porque la heurística da 24 puntos, complejidad crítica, por las 24 dependencias. Han llegado las cuatro salidas. Los desacuerdos se señalan, no se promedian.)

## Enfoque propuesto
Duracion estimada: 125 min (parte a del troceo; la tarea entera estimaba 215 min)
1. Catálogo (arquitectura): junto a cada `USO_X` se añade un `QUE_X`, una línea que dice qué hace la orden, con su invariante de pareja.
2. `tc2::referencia` (arquitectura), con `markdown(idioma)` y `de_orden(nombre, idioma)`. `uso_global` pasa a usarla. `docs/referencia.md` es generado y versionado, con el idioma fijado (riesgos) y `eol=lf` en `.gitattributes` (riesgos).
3. Orden `ayuda [orden]` y alias `--help`/`-h` en `ejecutar_en` (arquitectura). Hoy `tc2 --help` da `ORDEN_DESCONOCIDA` con código 2.
4. `docs/guia.md`, escrita a mano y enlazada desde `README.md` (arquitectura). Su alcance depende de la decisión 1. Se cierra con un ensayo cronometrado (testing).

## Troceo
### Parte a: referencia generada y ayuda en el terminal
Pasos 1 a 3 del enfoque, con los tests 3 a 5.
Duracion estimada: 125 min
- [ ] Cada `USO_*` del catalogo tiene su `QUE_*` en es y en, y la invariante de pareja lo comprueba
- [ ] `docs/referencia.md` y `docs/referencia.en.md` coinciden byte a byte con `tc2::referencia::markdown` y un test de `cargo test` falla si derivan
- [ ] Cada orden que lista la referencia existe en el binario (no da `ORDEN_DESCONOCIDA`)
- [ ] `tc2 --help`, `tc2 -h` y `tc2 ayuda <orden>` salen con codigo 0 y muestran el texto generado
### Parte b: guía de una página y ensayo cronometrado
Paso 4, con los tests 1 y 2, el ensayo y el enlace en `README.md`. Parte de la referencia de la parte a.
Duracion estimada: 90 min
- [ ] `docs/guia.md` y `docs/guia.en.md` existen, caben en el tope de lineas fijado y se enlazan desde `README.md`
- [ ] Cada comando de las guias pasa el parser real sin error de uso y `taskctl` solo aparece en el aviso de convivencia
- [ ] Un ensayo cronometrado, desde repo preparado hasta tarea terminada sin la espera de CI, queda en `## Resultado` con hora de inicio y fin

## Reutilizacion (Regla 4D)
- `catalogo::usos()` (`i18n/catalogo/mod.rs:21`) y `uso_global` (`lib.rs:255`): son la base del generador. `uso_global` pasa a usar `referencia` para no tener dos formas de recorrer los usos (arquitectura).
- Patrón `esquema_publicado_es_el_generado` (`tests/config.rs:29`), con regeneración por variable de entorno como `TC2_ESCRIBIR_ESQUEMA`, para la prueba de deriva (testing). Hay que reutilizarlo y no inventar un tercer mecanismo junto a `el_informe_es_el_fixture_de_tc2` de `xtask`.
- `.github/scripts/comprobar-repo.sh` (sección d) ya vigila los enlaces de `docs/` (testing). `Fixture` de `tests/comun` solo si se adopta la ejecución de la guía.
- Nuevo: `tc2::referencia`, los `QUE_*` y la orden `ayuda`. Lo único parecido es `uso_global`, que solo da una línea para stderr (arquitectura). No se crea un registro central de órdenes: arquitectura lo descarta como diluvio, porque habría que recablear unas 40 órdenes.

## Desacuerdos entre roles, y como se resuelven
- Dónde vive la comprobación de deriva. Riesgos pide `--comprobar` en `cargo xtask verificar`, «igual que el esquema de F2-7». Arquitectura y testing la ponen en `cargo test` de `tc2`. Ganan arquitectura y testing: `xtask` no depende de `tc2` a propósito (`xtask/src/main.rs:340`), y el propio precedente del esquema es un `cargo test` (`config.rs:29`). Eso ya corre en CI, así que también cubre lo que preocupa a riesgos.
- La referencia como fuente única. Arquitectura: `USO_*` + `QUE_*` bastan. Riesgos: no son fuente única («disfraz» de la 4D, porque `status --seguir` se resuelve en `main.rs:43`) y exige un cruce match↔`USO_*` con una lista cerrada de excepciones. Testing: ese cruce no se puede hacer sin una tabla única, así que o se crea la tabla o el hueco se acepta por escrito. Se adopta el sentido referencia→binario (test 4, testing). Si el sentido match→`USO_*` es factible es lo que discuten riesgos y testing, y no se puede zanjar sin leer el código: va a la decisión 4.
- Qué empieza la guía. Arquitectura: instalar, `tc2 init`, `new` … `finish`. Dominio: se parte del repo ya preparado, se enseña `/auto` con las órdenes sueltas como alternativa y sin `init`, porque el caso desde cero es de F9-9a. Dominio da el mejor argumento (RR-09/RR-12, §2.3), pero depende de qué significa «persona nueva», que dominio pide preguntar a Carlos: va a la decisión 1.
- Cómo se valida la guía en CI. Testing: ejecutar sus bloques sobre un `Fixture` y que cada paso salga con 0. Riesgos: basta con que el parser real no dé `Resultado::Uso`. Gana riesgos: el propio testing supone que `review` y `finish` necesitan una plataforma real (`lib.rs:680`), y si gana dominio en la decisión 1, los pasos `/auto` no son órdenes de `tc2`.
- `taskctl` en los textos. Riesgos: la guía no lo nombra salvo en un aviso de convivencia, y un test lo comprueba. Dominio: o la guía dice cuál manda, o se actualizan o marcan como 0.16 el README, el CLAUDE.md y los ADR, con más de 300 apariciones. Gana riesgos, que coincide con la primera opción de dominio: reescribir los ADR es diluvio frente a F8-5.
- Idioma. Arquitectura: `QUE_X` en es y en; la referencia en es y la ayuda según el entorno. Riesgos: la auditoría de 2026-12-04 (§9) prohíbe traducir la guía. Testing: la deriva en los dos idiomas si es bilingüe. Dominio: hay que preguntarlo. Va a la decisión 3.
- La orden pública `ayuda`. Arquitectura: sí, porque `--help` es lo primero que se teclea. Riesgos no se opone, pero avisa de que pasa a ser contrato con la release de F9-9. Se mantiene la propuesta de arquitectura, con la decisión 4 abierta.

## Riesgos aceptados y que los contiene
- La guía hace usar `taskctl` (la 0.16/0.20 que está en el PATH) en lugar de `tc2`, y deja un proyecto mezclado. Lo trae riesgos. Lo contienen el test 1 y el aviso de convivencia.
- La referencia versionada se desfasa al primer merge de TASK-173/174/175/063/064/181. Lo trae riesgos. Lo contiene el test 3 en CI.
- La comparación byte a byte falla según CRLF o LF, o según el `LANG` de la máquina. Lo trae riesgos. Lo contienen `eol=lf` y un idioma fijo en el generador.
- Los «15 min» se dan por cumplidos sin medirlos. Lo traen riesgos y testing. Lo contiene un `## Resultado` con cronómetro real, o con el criterio derivado explícitamente a TASK-071, nunca «cumplido» a secas.
- Coste de mantenimiento: cada orden nueva exige tres cambios a mano (el brazo, `USO_*` y regenerar). Lo trae testing. Lo contiene que el mensaje de fallo diga cómo regenerar, como hace `config.rs:41`.
- Sin cubrir: la igualdad GitHub/GitLab de la guía (RR-15, dominio). Ningún rol propone cómo comprobarla. Se revisa a mano en el ensayo.
- Sin cubrir: los «dos lectores» de la página, la persona y el agente (dominio). Nadie propone cómo separarlos. Se resuelve al redactar, dentro de la decisión 1.
- Sin cubrir (4D): ningún rol ha listado todos los consumidores de `usos()` ni de los `USO_*`. Quien implemente tiene que buscarlos todos antes de cambiar `uso_global`.
- Suposición no verificada: el nombre de la orden se saca sin ambigüedad del primer token de cada `USO_*`, y toda orden del `match` tiene su `USO_*`. La trae arquitectura. Hay que revisar las 36 entradas.
- Suposición no verificada: el texto de `ayuda` no choca con la decisión 4 de F1-4 (salida humana de como mucho 5 líneas), y F7-3/F7-4 están terminadas. Las traen arquitectura y dominio. Hay que mirar el ADR de F1-4 y `tc2 roadmap`.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
Criterio 1 («persona nueva, primera tarea en 15 min»): 2 tests nuevos, ninguno pesado, y el ensayo manual.
- 1: cada comando de la guía pasa el parser real sin `Resultado::Uso` ni `ORDEN_DESCONOCIDA`, y `taskctl` no aparece fuera del aviso. Se comprueba contra `docs/guia.md` y `ejecutar_en`. Se pone rojo si se renombra en la guía una opción que usa (p. ej. `--simular`) o se añade `taskctl init`. Lo piden riesgos y testing.
- 2: la guía no pasa de un tope de líneas que todavía no ha fijado nadie (dominio no dio número). Se comprueba contra `docs/guia.md`. Se pone rojo si se le añade una sección. Lo pide testing.
- Ensayo cronometrado (no va en CI): una persona o un agente sin contexto sigue solo la guía, con hora de inicio y de fin y los comandos en `## Resultado`. Lo pide testing. Es la única evidencia de los 15 min.
Criterio 2 (F8-5, «referencia generada desde el código»): 3 tests nuevos. El 4 es pesado si lanza el binario una vez por orden (unas 40 veces).
- 3: `docs/referencia.md` coincide con `referencia::markdown(Es)`, con regeneración por variable de entorno. Se pone rojo si se cambia `USO_GUARDAR` sin regenerar. Lo piden testing, arquitectura y riesgos.
- 4: cada orden que lista la referencia existe en el binario, sin `ORDEN_DESCONOCIDA` (`lib.rs:236`). Se pone rojo si se quita el brazo `identidad::NOMBRE` del `match`. Lo pide testing.
- 5: `tc2 --help`, `-h` y `tc2 ayuda <orden>` salen con 0 y muestran el texto de `de_orden`. Se pone rojo si se quita el alias `--help` del `match` temprano. Lo pide arquitectura.
- No cuenta como nuevo: se extiende `usos_con_prefijo_y_sin_huecos` (`i18n/mod.rs:320`) con la pareja `USO_`/`QUE_` (arquitectura). Se pone rojo si se borra un `QUE_*`.

## Decisiones de Carlos (2026-12-08)
- Troceo: sí, en parte a (referencia + ayuda) y parte b (guía + ensayo). Con la guía y la referencia bilingües, las estimaciones suben: parte a unos 125 min, parte b unos 90 min (total 215).
- 1. «Persona nueva» = alguien que se une a un repo ya preparado, con el plugin instalado. Se cuenta desde ahí hasta el PR aprobado y la tarea «terminada», sin la espera de CI. Solo Claude. El ensayo cronometrado se hace aquí y las máquinas limpias quedan para TASK-071. El camino desde cero es de F9-9a. La guía enseña `/auto` como camino normal, con las órdenes sueltas como alternativa (gana dominio).
- 2. Se hace ahora, acotada a Claude y revisable en F9-9a cuando se cierren los pasos 3, 4, 5 y 7 de la auditoría.
- 3. Español e inglés: `docs/guia.md` + `docs/guia.en.md` y `docs/referencia.md` + `docs/referencia.en.md`. Los `QUE_*` van en es y en; el test 3 compara los dos idiomas (sigue siendo un test, parametrizado), y los tests 1 y 2 recorren las dos guías.
- 4. No se preguntó; se adopta la propuesta por defecto, revisable en approve: `ayuda [orden]` es orden pública, y `--help`/`-h` son alias en el `match` temprano, junto a `--version`. Cruce en sentido referencia→binario (test 4). El sentido match→`USO_*` se acepta como hueco por escrito, sin tabla única de órdenes (crearla es diluvio frente a F8-5): queda anotado en el `## Resultado`.

## Lo que necesita decision de una persona
Resuelto en la sección anterior. Este plan no vale hasta que Carlos lo apruebe con `taskctl approve`. No se implementa nada antes de esa aprobación.
- 1. Alcance de «persona nueva» y de los 15 min: ¿alguien que entra en un equipo con el repo ya preparado (propuesta de dominio) o quien empieza desde cero con `init` (lista de arquitectura)? ¿Dónde se empieza y se acaba de contar, y cuenta la espera de CI? ¿Basta Claude, o hace falta también Grok Build, como pide la auditoría? ¿Se mide aquí o se deriva a TASK-071? Dominio y riesgos lo dejan expresamente para Carlos.
- 2. ¿Se hace ahora o después de los pasos 3, 4, 5 y 7 de la auditoría de 2026-12-04, que dice que «TASK-062 (guía) va después»? Riesgos ofrece aplazarla o acotarla a «solo Claude, revisable en F9-9a». Si se aplaza, la parte a se puede hacer ya.
- 3. Idioma: ¿guía y referencia solo en español (riesgos, por la auditoría §9) o también en inglés (arquitectura con los `QUE_*`, testing si es bilingüe)? Ningún rol lo puede fijar.
- 4. Superficie de la referencia: ¿`ayuda` va antes o después de `--help` en el despacho y queda como contrato público (arquitectura sí; riesgos avisa del contrato al publicar)? ¿Se exige el cruce match↔`USO_*` con una lista cerrada de excepciones (riesgos), se crea una tabla única (testing) o se acepta el hueco por escrito? Que el cruce sea factible sin una tabla no se puede decidir sin leer el código.

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-08: TASK-062a, TASK-062b, todas en la misma rama. Este plan es el de TASK-062a; las demas partes se planifican al empezarlas.

## Motivo para no trocear mas la parte a

Una parte no se vuelve a trocear (regla de taskctl). Ademas, sus piezas no se verifican por separado: los `QUE_*` sin generador no se ven, el generador sin `docs/referencia*.md` no tiene prueba de deriva, y `ayuda`/`--help` son la misma funcion pura mostrada en el terminal. Partirla dejaria piezas a medias en `develop`. La pide aprobar entera; decide Carlos en approve.
