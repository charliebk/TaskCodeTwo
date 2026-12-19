## Riesgos, de mayor a menor dano
- Agente no es skill: las revisoras de tc2 son skills (`plugin/skills/*-reviewer/SKILL.md`) y las peticiones las lanzan como agente (`taskcode-plugin:brainstorm-riesgos`); el inventario distingue `Tipo::Skill` de `Tipo::Agente` (`crates/tc2/src/inventario.rs`) — se crea `plugin/agents/` o se renombra el id y el lanzador no lo encuentra — "instalado" en tc2 pero el Task tool falla, el aviso desaparece y la sesion sigue sin poder planificar (disfraz 4D) — exigir una prueba que lance de verdad un rol con solo el plugin tc2.
- Cambio parcial de ids: `taskcode-plugin:` esta en `seleccion/mod.rs` (21 usos), `metricas/fila.rs:508-510`, `metricas/acierto.rs:720`, `plan/operacion.rs:327` y fixtures; el prefijo de los agentes cambiaria a `taskcodetwo:` — se migra solo `seleccion` y quedan metricas/acierto/doctor con el id viejo — metricas que no casan roles pedidos con usados, silenciosamente — grep por nombre y por patron (`brainstorm-`, `-reviewer`) de todos los sitios.
- `tc2 auto` revisoras vacia en carril riesgo-alto para `.taskcode/config.yml`: depende de la regla de seleccion (catalogo), no solo de nombres — arreglar nombres sin tocar la regla deja la lista vacia — revisora nunca vacia ante cambio de config (la revisora generica como suelo); no confundir "instalada" con "elegida".
- Convivencia con el legado: Topoplanet y CivilBoots usan `taskcode-plugin` 0.23 (agentes `brainstorm-*` y `revisor-seguridad-deploy` en su `agents/`) — si tc2 deja de aceptar `taskcode-plugin:*` o el inventario toma uno por otro, esos proyectos rompen; con ambos plugins habilitados los ids se duplican — resolver por id completo con prefijo, nunca por sufijo (`plan/operacion.rs:327` ya usa sufijo: ambiguo con ambos).
- Deriva de contenido: copiar los 7 agentes del legado a tc2 crea dos copias que divergen (regla 4D, Duplicacion) — fuente unica o prueba que compare; el prompt de cada rol del legado cita su propio contrato (salida de 55 lineas) que tc2 debe poseer.
- Instalacion y cache: Claude Code lee de `plugins/cache` por version (`plugin.json` = 0.1.0-rc.1) — si no se sube la version, la cache vieja no trae `agents/` y la sesion nueva no los ve aunque el repo si — subir version y `cli.lock`; verificar en maquina limpia, no en este repo.
- Windows: agentes con tools/modelo en frontmatter y rutas con `\` — un frontmatter invalido hace que `hijos()` lo marque ilegible y se pierde sin error visible — comprobar que `tc2 doctor` lo reporta.

## Puntos sin retorno
- Renombrar ids ya escritos en tareas/metricas (`taskcode-plugin:...` en filas historicas) — datos ya persistidos; no reescribir, aceptar ambos prefijos al leer.

## Descartado a proposito
- Concurrencia de dos `tc2 plan` — solo leen el inventario; sin estado compartido nuevo.
- Agente `revisor-seguridad-deploy` del legado — fuera del criterio; solo si una peticion lo nombra.

## Desacuerdos previstos
- Arquitectura — si propone reutilizar las skills como "revisoras" sin crear agentes — hay que probar que el lanzador las invoca; si no, es el fallo 1.
- Arquitectura — alias `taskcode-plugin:` -> `taskcodetwo:` en el CLI — peligroso para proyectos legado; mapear solo si el legado no esta instalado.

## Suposiciones no verificadas
- El Task tool de Claude Code solo lanza `agents/*.md`, no skills — comprobar con una sesion real con solo tc2 instalado.
- `plugin/agents/` no existe (confirmado por Glob).
- No se ha leido la regla de `seleccion` para `.taskcode/config.yml` en riesgo-alto — mirar catalogo y reglas S*.
- Que el plugin se distribuye por cache versionada — mirar docs del marketplace.
