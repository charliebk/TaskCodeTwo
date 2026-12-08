## Reglas e invariantes que el enfoque debe respetar
- La guía no pide a nadie escribir `git` ni `gh` (fuera del `git clone` inicial): cada paso es una orden de `tc2` o del plugin — RR-01, docs/plan/REQUISITOS-FUNCIONALES.md §0.
- El camino que enseña la guía es el modo automático (`/auto TASK-NNN` → `tc2 auto`), con las órdenes sueltas como alternativa. Es el modo normal (88-97 % de las transiciones) y las puertas humanas son pocas: aprobar el plan y aprobar el PR — REQUISITOS-FUNCIONALES §2.3; plugin/skills/auto/SKILL.md.
- «Primera tarea hecha» significa integrada en `develop` por PR, con checks verdes y aprobada por una persona distinta de la identidad del agente. Quedarse en `start` o en `review` no cuenta — RR-04, RR-06, §2.2, PLAN §6 paso 7.
- La referencia no puede decir algo distinto de lo que hace el binario: nombres de órdenes, banderas, claves de salida y estados salen del código, no se copian a mano. Si se copian, es la duplicación de la Regla 4D — enunciado de F8-5 ("generada desde el código").
- Las tareas de la guía viven en `tareas/TASK-NNN/`, en una carpeta fija, y su estado es un campo. No hay que explicar carpetas por estado como en la 0.16 — RR-10.
- Igual en GitHub y en GitLab: una guía que solo sirve para GitHub incumple RR-15 para la mitad de los usuarios — RR-15.

## Vocabulario
- `tc2` — el binario de TaskCode 2 — el plan, el README y el CLAUDE.md del repo siguen diciendo `taskctl`, que es la 0.16 (memoria «Lenguaje del CLI»: los textos antiguos están desactualizados).
- orden — lo que se teclea tras `tc2` — el catálogo del CLI dice «orden» («orden desconocida», crates/tc2/src/i18n/catalogo/cli.rs) y el plan dice «comando». Hay que elegir una palabra.
- Nombres de órdenes mezclados: `new`, `plan`, `approve`, `start`, `review`, `finish` frente a `descartar`, `pausa`, `liberar`, `reasignar` (crates/tc2/src/config/claves.rs). La guía usa los reales y no los traduce.
- Estados de tarea — planificada, en curso, en revisión, terminada, descartada (RR-11) — `finish` es la orden y «terminada» es el estado. No hay que confundirlos en el texto.
- carril — cuánto proceso lleva una tarea (rápida, impacto, completa…, crates/tc2/src/carril.rs). La persona nueva lo ve en la salida, así que la guía tiene que definirlo en una línea.

## Casos reales que un enfoque técnico trataría mal
- Una persona nueva que entra en un equipo con el repo ya inicializado — hoy es el caso normal en equipo (RR-09/RR-12): no hace `init` ni configura la App del agente — si la guía empieza por instalar, hacer `init` y crear la GitHub App, los 15 minutos son imposibles y además no es su trabajo.
- La persona que crea el proyecto desde cero — necesita la identidad del agente (GitHub App o cuenta de servicio en GitLab, §2.2) y rulesets — eso no cabe en 15 minutos de forma realista. Ya lo cubre F9-9a («desde cero»), así que F8-5 no debería prometerlo.
- La CI tarda más de lo que dura la guía (`cargo test` de unos 15 minutos en Windows, REQUISITOS-FUNCIONALES §1 punto 8 / RF-42) — los 15 minutos de la tarea se los come la espera. Si no se dice si cuenta o no, el criterio no se puede medir.
- Una persona nueva sin permiso para aprobar PR en el repo — no puede cerrar con `finish` — la guía tiene que decir quién aprueba. Si no, se queda con un «PR listo» y no sabe qué hacer.

## Lo ya existente
El README y el CLAUDE.md enseñan `taskctl` (0.16), y los ADR mezclan `taskctl` y `tc2` (más de 300 apariciones de `taskctl`): una persona nueva que los lea antes que la guía aprende las órdenes equivocadas. La guía tiene que decir cuál manda, o esos textos hay que actualizarlos o marcarlos como 0.16.

## Desacuerdos previstos
- Con el criterio de aceptación — «15 min» sin punto de partida ni de llegada — propongo esto: se parte del repo ya preparado y del plugin ya instalado, y se llega al PR aprobado y la tarea «terminada», sin contar la espera de CI. El caso desde cero queda para F9-9a.
- Con arquitectura, si propone documentar todas las órdenes por igual — la persona nueva necesita 5 o 6 órdenes y dos puertas. La referencia completa es para consultar después, no forma parte de la página.
- Con la propia tarea — «una página» tiene dos lectores: la persona, que escribe en Claude Code y aprueba, y el agente, que ejecuta `tc2`. Mezclarlos falla con los dos.

## Suposiciones no verificadas
- Que la guía tenga que salir en español y en inglés, porque el CLI es bilingüe (`TC2_IDIOMA`, crates/tc2/src/i18n/mod.rs) — hay que preguntárselo a Carlos.
- Que «persona nueva» sea alguien que se une a un equipo y no quien adopta la herramienta en solitario — hay que preguntárselo a Carlos, porque el plan no lo dice.
- Que la referencia generada tenga que salir del catálogo `i18n` y de las tablas de órdenes, y no de comentarios de código — no hay ADR que lo fije, hay que consultar F1-4/F1-11.
- Que todas las dependencias F3-* y F7-* estén terminadas; F7-3 y F7-4 (release, changelog) no las he comprobado — hay que mirarlo en `tc2 roadmap` o en el tablero.
- No hay ninguna medición previa de cuánto tarda hoy una persona nueva con la 0.16 que sirva de referencia — habría que buscarla en docs/mediciones/.
