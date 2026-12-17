# Brainstorm — TASK-211, rol arquitectura (ronda 1)

- Rol: `brainstorm-arquitectura`
- Agente: a80b9f42c850c6d92

## Enfoque
La TASK-211 entrega solo documentación: una adenda en `docs/adr/F1-12-actualizacion-entre-versiones.md` con una tabla única que dice el destino de cada dato (traducido, legado o regenerado). Las filas que obligan a cambiar código (`formato2.rs`, `modelo.rs`, `desinstalar/`) no se implementan aquí: cada una nombra su tarea de seguimiento.
La tabla se apoya en las mismas claves que ya enumera el código (`CLAVES_V1`, `CLAVES_016`, `formato2::Destino`), para que un test posterior pueda cruzarla con el código sin traducir nombres.

## Piezas y límites
- Adenda «TASK-211» al final de F1-12 — se extiende. Ya hay precedente: las adendas TASK-171 y TASK-069a (líneas 884 y 888). No se abre un ADR nuevo porque el dueño de la migración es F1-12 (decisión 2).
- Tabla de inventario con columnas origen / clave o ruta / destino 2.0 / tipo (traducido|legado|regenerado) / cómo se comprueba / tarea de seguimiento — se crea nueva. Lo más parecido es la tabla `campos-tarea` de `docs/adr/F1-9-formato-de-tarea-plan-y-especificacion.md`, pero esa cubre solo el frontmatter. La nueva la cita para no duplicar filas y añade lo que F1-9 no trata: `revision/`, `planificacion/`, archivadas, `.git/taskcode/*`, BOARD, INDEX, CHANGELOG, hooks y status line.
- Columna «destino» con el vocabulario del código — se extiende. `formato2::Destino {Renombrar, Retirar, Conservar}` (`crates/tc2/src/migrar/formato2.rs:28`) ya clasifica la config. Propongo que la adenda declare `Retirar` incompatible con «sin pérdida» y que el seguimiento lo sustituya por `Legado`, en vez de crear un clasificador paralelo.
- Bloque legado en la tarea — no se crea un campo nuevo sin mirar antes lo que hay. `Tarea.desconocidas` (`modelo.rs:723`, F1-9 D4a) ya conserva claves literalmente. Mi posición es un mapa `legado:` explícito (así `revision_codex` y `ultimo_commit_revisado` no disparan el aviso de claves desconocidas de `doctor`). Queda como decisión de la adenda, con `desconocidas` como alternativa nombrada.
- Lo que hoy se pierde, con su sitio exacto en el código. En la tarea, `Tarea::desde_v1` retira `revision_codex` y `ultimo_commit_revisado` (`modelo.rs:681`). En la config, `formato2::config` con `Destino::Retirar` (`formato2.rs:197`). En la desinstalación, `desinstalar/proyecto.rs` y `maquina.rs`, que ya clasifican con `"taskcode-016"`. Que borren `.git/taskcode/` no lo he visto en código: ver suposiciones.
- Recuperación de Topoplanet — sección de la adenda, sin pieza nueva. El estado anterior a la migración es el primer padre del merge 80a9f67 (adenda 069a: el segundo padre, 321692d, es la migración). De ahí se recupera lo descartado con `git show 80a9f67^1:<ruta>`, sin herramienta nueva.

## Orden de construcción
1. Sacar el inventario bruto de las dos fuentes: el árbol de `80a9f67^1` de Topoplanet (tareas, `.taskcode/config.yml`, CHANGELOG, `.claude/`) más su `.git/taskcode/` local (`freno-ultimo-verde.json`, `puertas.log`, `progreso.json`, `progreso-contador`), y TaskCodeTwo.
2. Cruzar cada fichero y cada campo con `CLAVES_V1`, `CLAVES_016` y la tabla de F1-9, y marcar lo que ya tiene destino en código.
3. Escribir la tabla. Ninguna fila sin destino; las de tipo legado nombran su forma (mapa `legado:`, fichero en la rama de estado o «se queda en la historia de git»).
4. Escribir la sección de recuperación de Topoplanet y la lista de lo encontrado (criterio 2).
5. Dar de alta las tareas de seguimiento de código (`Destino::Legado`, el bloque `legado` en `desde_v1`, la desinstalación que conserva `.git/taskcode/`) y referenciarlas desde la tabla.

## Alternativa descartada
- Hacer el inventario como código (una constante o un fichero YAML que lea `actualizar --simular`) en esta misma tarea. Mezcla una decisión de la Fase 1 con su implementación, cuando los criterios de aceptación piden la adenda. Además fijaría la forma del bloque legado antes de decidirla.
- Un ADR nuevo «F1-xx inventario». Partiría en dos el dueño de la migración y obligaría a mantener sincronizados F1-9, F1-12 y el nuevo.

## Desacuerdos previstos
- Riesgos — si la tarea debe corregir ya `migrar.rs` y la desinstalación. Mi posición es que no: la tarea solo documenta, cada fila apunta a una tarea de seguimiento y las pérdidas siguen hasta entonces, nombradas.
- Dominio — si `revision_codex` y `ultimo_commit_revisado` van a «traducido» (por ejemplo a `roles.revision`) o a «legado». Yo los pongo en legado salvo que dominio muestre un campo de la 2.0 equivalente.

## Suposiciones no verificadas
- Que la desinstalación borra `.git/taskcode/` (lo dice el enunciado). En `desinstalar/proyecto.rs` y `maquina.rs` no he encontrado ninguna ruta `.git/taskcode`; hay que confirmar si la borra otra pieza o un script de la 0.16.
- Que `logs/` de Topoplanet (`servidor.log`, `maqueta.log`, `panel.log`) son del propio proyecto y no de TaskCode. Hay que mirar quién los escribe; si son del proyecto, la fila es «fuera de TaskCode, intacto».
- Que BOARD.md e INDEX.md se regeneran en la 2.0 (destino «regenerado») y no hay que conservarlos. Hay que mirar si `tablero.rs` produce el mismo contenido.
- Que 80a9f67^1 es el commit anterior a la migración en `develop` de Topoplanet. Hay que confirmarlo con `git log --first-parent` en el repo de Topoplanet.
- Que los hooks y la status line de la 0.16 los detecta ya `init/inventario.rs` (`status_line`, `rechazo_016`) y basta con citarlos. Hay que leer esas funciones enteras.
