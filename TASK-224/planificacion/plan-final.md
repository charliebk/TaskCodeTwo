## Enfoque propuesto
Duracion estimada: 55 min (de la rama abierta al cierre con merge; senales: ~12 ficheros (6 agentes md, ADR, plugin.json, tests), 3 capas plugin/ADR/tests, 3 criterios)
Se crea `plugin/agents/` con los 6 `brainstorm-*` adaptados a tc2 (`tc2 plan guardar`, sin `taskctl`) y se sube la version del plugin y `cli.lock` (arquitectura, riesgos).
Se cambia solo el prefijo de ids S02-S07 en la tabla del ADR F1-15 de `taskcode-plugin:` a `taskcodetwo:`; `tabla.rs` lo recoge sin tocar codigo (arquitectura).
Orden: 1) agentes y version; 2) ADR + nota de decision; 3) tests/fixtures de seleccion y plan; 4) reproducir criterio 2 y arreglar la causa real; 5) verificar en sesion limpia sin el legado.

## Reutilizacion (Regla 4D)
- `tabla.rs:12` (`include_str!` del ADR) y `seleccion/mod.rs` (21 usos del prefijo viejo) — selecciona roles leyendo el ADR — se reutiliza sin alias ni tabla nueva en codigo.
- `inventario.rs:16,524` (indexa `agents/<n>.md` con prefijo `plugin:id`) y `plan/operacion.rs:331` `roles_de` (casa por sufijo) — se reutilizan tal cual.
- `plugin/skills/*-reviewer` (5 revisoras, precedente TASK-196/202) — ya existen; no se duplican.
- Nuevo: `plugin/agents/brainstorm-*.md` (6) — no hay equivalente en `plugin/`; el legado 0.23 solo sirve de referencia y no se enlaza para no crear dependencia encubierta (riesgos: deriva de contenido).

## Desacuerdos entre roles, y como se resuelven
- Prefijo: renombrar o alias — arquitectura: renombrar en el ADR, sin alias (el ADR decidio no tener tabla de equivalencias en el codigo) / riesgos: alias solo si el legado no esta instalado, y aceptar ambos prefijos al leer historicos — gana arquitectura para la seleccion (sin alias), con la parte de riesgos de no reescribir historicos — es lo mas seguro para la convivencia: el legado no se toca y ninguno se resuelve por el otro. Ninguno de los dos defendio una tercera via; el alias condicional queda descartado por ser logica oculta.
- Resolucion por sufijo (`operacion.rs:327/331`) — riesgos: ambigua con ambos plugins habilitados, resolver por id completo / arquitectura: sirve con cualquier prefijo — gana riesgos como prueba, no como cambio: se deja el codigo y se anade un test con ambos prefijos presentes; si falla, se corrige (decision del implementador, no del plan).
- `task-workflow` — arquitectura: solo si S07 queda / riesgos: fuera, es del flujo 0.16 — gana dejarlo fuera: no lo pide ningun criterio y es del legado.
- Agente frente a skill — riesgos: el Task tool lanza agentes, no skills; hay que crear agentes / arquitectura: crear `plugin/agents/` — coinciden; la revisoras siguen como skills (arquitectura) y se verifica que la peticion puede lanzarlas (riesgos).
- Salida que falto: ninguna (llegaron las 2). Rol de dominio/testing no se lanzo (la heuristica dio trivial; carril fix sube a 2): el plan pierde esos puntos de vista, cubiertos solo por esta lista.

## Riesgos aceptados y que los contiene
- Agente creado pero no lanzable (disfraz 4D: desaparece el aviso, la sesion sigue sin planificar) — riesgos — prueba de lanzamiento real en sesion limpia con solo el plugin tc2.
- Cambio parcial de ids (metricas/fila.rs:508-510, acierto.rs:720, operacion.rs:327, doctor, fixtures) — riesgos — grep por `taskcode-plugin`, `brainstorm-` y `-reviewer` en todo el repo; los historicos de metricas quedan como datos de entrada.
- Proyectos que solo tienen el legado (Topoplanet, CivilBoots) veran `no-instalado:taskcodetwo:*` al usar tc2 plan — riesgos (convivencia) — sin alias; se avisa en la nota del ADR y en el Resultado.
- Deriva entre copias del legado y de tc2 — riesgos — los agentes de tc2 son propios y citan su contrato; no se sincronizan.
- Cache versionada de Claude Code sin `agents/` — riesgos — subir version y `cli.lock`; verificar en maquina limpia.
- Frontmatter invalido en Windows se pierde sin error — riesgos — comprobar que `tc2 doctor` lo reporta.
- Sin cubrir: criterio 2 (revisoras vacia para `.taskcode/config.yml` en riesgo-alto) — arquitectura lo supone resuelto por el prefijo y riesgos dice que depende de la regla S08/S09, nadie leyo la regla — se reproduce `tc2 auto` primero y se corrige la causa real (revisora generica como suelo, segun riesgos).
- Suposicion no verificada: Claude Code autodescubre `plugin/agents/` sin declararlo en `plugin.json` — arquitectura — probar en carpeta limpia o mirar docs.
- Suposicion no verificada: el Task tool solo lanza `agents/*.md` y no skills — riesgos — sesion real con solo tc2.
- Suposicion no verificada: `taskcodetwo` esta habilitado en `installed_plugins.json` — arquitectura (si no, el aviso es de instalacion) — mirar el fichero.

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- C1: con solo `taskcodetwo` en el inventario, `tc2 plan` de esta tarea no emite ningun `no-instalado:` — inventario de fixture con `plugin/agents` y `plugin/skills` reales — volver un id a `taskcode-plugin:` en el ADR lo pone rojo — arquitectura.
- C1: `las_tablas_del_adr_se_leen` y fixtures de seleccion/plan con el prefijo nuevo — `seleccion/mod.rs`, `tests/plan.rs`, `tests/aprobar.rs` — quitar un `brainstorm-*` de `plugin/agents/` — arquitectura.
- C2: `tc2 auto` en riesgo-alto con cambio en `.taskcode/config.yml` devuelve revisoras no vacia con solo el plugin tc2 — catalogo y reglas S08/S09 — vaciar la revisora generica — riesgos.
- C3: cada rol/revisora que nombra la tabla tiene su `agents/<n>.md` o `skills/<n>/SKILL.md` con frontmatter valido — recorrer `plugin/` — dejar un frontmatter roto — riesgos.
- Convivencia: con ambos plugins en el inventario, `roles_de` no confunde `taskcode-plugin:X` con `taskcodetwo:X`, y los historicos con prefijo viejo se leen — fixture con ambos — mapear por sufijo — riesgos.
- Manual (no automatico): lanzar un rol real en sesion limpia sin el legado — riesgos.

## Lo que necesita decision de una persona
- Aprobar el plan con `tc2 approve` (obligatorio): este plan no autoriza empezar a implementar.
- Aceptar que proyectos solo con el legado (Topoplanet, CivilBoots) vean avisos `no-instalado:taskcodetwo:*` en `tc2 plan`, o pedir un alias condicional (riesgos lo permitia solo sin el legado instalado; arquitectura lo descarto). Se eligio sin alias por seguridad — no lo decide este rol porque afecta a proyectos ajenos a esta tarea.

## Decision tomada en ausencia de Carlos (2026-12-19)
- (b) no aplica: Topoplanet y CivilBoots usan taskctl 0.23, no tc2; los avisos de tc2 plan no les llegan. Sin alias condicional.

