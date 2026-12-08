## Riesgos, de mayor a menor daño
- La guía manda a ejecutar `taskctl` en vez de `tc2` — el plan y el tablero siguen llamando `taskctl actualizar` a F9-1, F9-2 y F9-8b (PLAN-TASKCODE-2.md:435, BOARD.md:12-13), y en esta máquina `taskctl` en el PATH es el de la 0.16/0.20 — la persona nueva escribe en sus tareas con la herramienta vieja, cree que está usando la 2.0 y puede dejar un proyecto mezclado — que la guía no nombre `taskctl` en ningún sitio salvo en un aviso explícito de convivencia, y que algo compruebe que no aparece en los comandos de la guía.
- La referencia «generada» no sale de una fuente única — el despacho es un `match` escrito a mano (crates/tc2/src/lib.rs:147 y siguientes); `estado --stdin`, `--version`/`-V` y `status --seguir` se resuelven antes, este último en main.rs:43, fuera de `ejecutar_en`; y lo único que fuerza `catalogo::usos()` es que haya más de 20 (i18n/mod.rs:328) — si se genera desde los `USO_*`, se quedan fuera de la referencia órdenes que existen, sin que ningún test lo detecte (es Desviación/Disfraz de la 4D: parece completa y no lo es) — falla si una orden del `match` no tiene su `USO_` o al revés, con una lista cerrada de excepciones.
- La referencia guardada en el repo se desfasa: hay tareas abiertas que tocan órdenes (TASK-173, 174 y 175, TASK-063/064 `actualizar`, TASK-181) — sin comprobación en CI el fichero miente en silencio al primer merge — que sea `--comprobar` en `cargo xtask verificar`, igual que el esquema de F2-7 (crates/tc2/esquemas/*.json), y no un paso manual.
- Comparación byte a byte rota según el sistema — `.gitattributes` no fija el fin de línea de `*.md` (verificado: solo .rs, .toml, .yml, .ps1, esquemas y fixtures concretos) — la comprobación sale verde en Linux y roja en Windows con `core.autocrlf=true`, o al revés — una regla `eol=lf` para el fichero generado, como hace la línea 14 con el esquema JSON.
- La referencia depende del idioma del entorno — `uso_global` usa `en_idioma(idioma)`, y el idioma lo fijan `TC2_IDIOMA`, `LC_ALL` y `LANG` (main.rs:27) — generar en una máquina con `LANG=en_US` deja la referencia en inglés y la comprobación falla solo en la CI o solo en local — el generador fija el idioma de forma explícita, sin leer el entorno.
- La guía escrita a mano caduca con la misma facilidad que la referencia — sus comandos de ejemplo (`init`, `new`, `start`, `review`, `finish`) cambian de opciones con las tareas pendientes — la persona nueva se encuentra un error de uso en el minuto 3 y los 15 minutos se pierden — los bloques de comandos de la guía se validan contra el parser real (que al menos no den `Resultado::Uso`).
- «15 minutos» queda afirmado sin medirlo — esta tarea no tiene máquina limpia ni persona nueva; la medición está en F9-9a (TASK-071) — se cierra con un criterio sin evidencia, contra la regla «si no se ha ejecutado, no se afirma» — el `## Resultado` declara lo medido (cronómetro de un recorrido real) o deja el criterio explícitamente para TASK-071, nunca «cumplido» a secas.

## Puntos sin retorno
- ninguno — es documentación más un generador; mientras la 2.0.0 no esté publicada, una orden nueva tipo `tc2 ayuda --markdown` se puede quitar. Deja de ser reversible si se publica con la release (F9-9): entonces pasa a ser contrato.

## Descartado a propósito
- Concurrencia entre dos generaciones a la vez — es un fichero determinista; el peor caso es que se sobrescriba con el mismo contenido.
- Proceso que muere a mitad de la escritura de la referencia — se regenera y la comprobación de CI lo detecta; no merece escritura atómica.
- Traducir la guía al inglés — la auditoría de 2026-12-04 (§9, «Qué no hacer») prohíbe hacer crecer el i18n sin un usuario que lo pida.

## Desacuerdos previstos
- Con arquitectura y dominio — sobre el orden — la auditoría (docs/auditoria/AUDITORIA-2026-12-04.md:220 y 225) dice literalmente que «TASK-062 (guía) va después» de los pasos 3, 4, 5 y 7 (segundo host, tokens, dos clones, piloto), y que el criterio de 15 minutos es «en Claude y en Grok Build». Hacerla ahora produce una guía que esos pasos invalidan; o se acota a «solo Claude, revisable en F9-9a» o se aplaza.
- Con arquitectura — si propone «generar» parseando el `match` o los `USO_*` como fuente única — ninguna de las dos lo es hoy; sin el test de cruce, «generada desde el código» es un disfraz.

## Suposiciones no verificadas
- F8-5 no cita ningún RF en el plan (verificado en la línea 418); supongo que no hay requisito funcional que fije el formato o el lugar de la referencia — buscar «guía» o «referencia» en REQUISITOS-FUNCIONALES.md por si se cita al revés.
- Supongo que la primera tarea exige identidades (GitHub App de F6-1) y rulesets (TASK-118), y que eso por sí solo ya no cabe en 15 minutos para alguien nuevo — leer qué exige `tc2 init` y qué hace fallar a `tc2 doctor` en un repo recién creado.
- Supongo que no hay un modo reducido (en solitario, sin rulesets) documentado como camino corto — la auditoría lo pide en el paso 2; mirar si el plan ya tiene esa página.
- Supongo que ninguna skill del plugin (`plugin/`) enlaza ya a una guía o referencia con otro nombre — buscar en `plugin/` antes de fijar la ruta.
- Supongo que el README.md actual no es la guía (solo nombra una vez `tc2`/`taskctl`) y que reescribirlo no rompe a nadie que lo enlace — mirar quién lo enlaza (docs/INDEX.md, el plugin, los instaladores).
