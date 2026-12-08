## Comprobabilidad del enfoque
Sin enfoque previo. La «referencia generada desde el código» sí se puede demostrar desde fuera: un fichero de referencia publicado que tiene que coincidir con el que genera el binario. El repo ya usa ese patrón en `esquema_publicado_es_el_generado` (crates/tc2/tests/config.rs:29). En cambio, «primera tarea en 15 min» no lo puede demostrar `cargo test`: solo lo prueba un ensayo cronometrado con evidencia. Lo más cerca que llega la CI es ejecutar literalmente los comandos de la guía.

## Pruebas que hacen falta
- La referencia publicada en `docs/` es idéntica a la que genera el código, en es y en en si la guía es bilingüe. Se prueba contra el fichero real del repo y la función generadora, con regeneración por variable de entorno, como `TC2_ESCRIBIR_ESQUEMA`. Mutación que la pone roja: cambiar el texto de un `USO_*` del catálogo (p. ej. `USO_GUARDAR` en i18n/catalogo/cli.rs) sin regenerar.
- Cada orden de la referencia existe de verdad. Se prueba contra el binario real: `tc2 <orden>` no devuelve `ORDEN_DESCONOCIDA` (lib.rs:236). Mutación: quitar el brazo `identidad::NOMBRE` del `match` de `ejecutar_en` (lib.rs:235); la referencia la sigue listando y la prueba se pone roja.
- La guía es ejecutable. Se extraen sus bloques de comandos en orden y se ejecutan con el binario sobre un `Fixture` con remoto bare y clon (tests/comun), y cada paso sale con código 0. Mutación: renombrar una opción que la guía usa (p. ej. `--simular` de `init`) o cambiar el orden `plan`→`approve` de la guía.
- La guía cabe en una página: un tope medible de líneas o palabras (el número lo fija dominio). Se prueba contra el fichero real. Mutación: añadir una sección y que se ponga rojo. Es barato, y sin él «una página» se diluye en dos releases.
- Enlaces de la guía y de la referencia: no hace falta prueba nueva. Ya los cubre la sección d) de `.github/scripts/comprobar-repo.sh` si los ficheros viven en `docs/`. Solo hay que comprobarlo rompiendo un enlace a propósito.
- Ensayo de aceptación: una persona o un agente sin contexto previo sigue solo la guía hasta cerrar una tarea, con hora de inicio y de fin y los comandos en el `## Resultado`. No va en la CI. Es la única evidencia del criterio de los 15 min.

## Lo que se rompe de lo existente
- `uso_global_sale_de_los_uso` (lib.rs:1498) y `usos_con_prefijo_y_sin_huecos` (i18n/mod.rs:320) siguen valiendo como red. Solo cambian si arquitectura amplía la forma de los `USO_*` (p. ej. una descripción por orden), y eso hay que explicarlo, no relajarlo.
- comprobar-repo.sh: no cambia su expectativa, pero empezará a vigilar los enlaces de los ficheros nuevos. Es legítimo.

## No cubierto a propósito
- Los 15 min como aserción automática: dependen de la persona, de la red y de la instalación. Su medición en máquinas limpias es F9-9a (TASK-071). Repetirla aquí sería duplicar.
- La claridad pedagógica de la guía: ninguna prueba la mide. Solo el ensayo de aceptación da una señal.
- La orden nueva que alguien añade al `match` sin su `USO_*`: no se puede detectar mientras no haya una tabla única de órdenes (ver desacuerdos).

## Coste de mantenimiento
Cada orden nueva exige tres cosas a mano: el brazo del `match`, su `USO_*` y regenerar la referencia. Sin una tabla única, el desfase en sentido inverso sigue abierto. La guía ejecutable se romperá con cualquier cambio de la experiencia del primer ciclo: es lo que se busca, pero el coste se repite. El mensaje de fallo tiene que decir cómo regenerar, como hace config.rs:41.

## Desacuerdos previstos
- Con arquitectura: si genera la referencia con un script aparte (bash o xtask) sin prueba de desfase en `cargo test`/CI. Mi posición: la comparación con el fichero publicado va en `cargo test`, como el esquema; si no, la referencia «generada» envejece igual que una escrita a mano.
- Con arquitectura: si la referencia sale solo de `i18n::catalogo::usos()`. Mi posición: eso deja sin prueba la orden despachada pero no documentada. O se crea una tabla única de órdenes, o el hueco se acepta por escrito.
- Con dominio y riesgos: si exigen demostrar los 15 min dentro de F8-5 con máquina limpia. Mi posición: F8-5 entrega el ensayo cronometrado en esta máquina y la guía ejecutable; las máquinas limpias son F9-9a.

## Suposiciones no verificadas
- `review` y `finish` necesitan una plataforma real (`con_plataforma`, lib.rs:680), así que la guía ejecutable no puede cerrar el ciclo en un `Fixture`. Hay que mirar si existe un adaptador local o si el último tramo va en plataforma_e2e.rs, con identidades reales y su coste.
- No hay guía de usuario previa: el README.md solo tiene «Documentos» y «Licencia». No he revisado docs/INDEX.md.
- No sé si la guía y la referencia van en es y en o solo en es. Hay que preguntarlo a dominio. El catálogo ya tiene los dos idiomas.
- La auditoría (docs/auditoria/AUDITORIA-2026-12-04.md:225) pide el ensayo «en Claude y en Grok Build». Hay que confirmar si F8-5 hereda esa condición o se queda para TASK-071.
- F8-5 no cita ningún RF en el plan (PLAN-TASKCODE-2.md:418). En REQUISITOS-FUNCIONALES.md solo he encontrado RF-72, que es tangencial.
