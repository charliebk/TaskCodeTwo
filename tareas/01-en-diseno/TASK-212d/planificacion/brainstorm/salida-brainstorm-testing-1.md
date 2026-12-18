# Brainstorm — TASK-212d, rol testing (ronda 1)

- Rol: `brainstorm-testing`
- Agente: aa1005c902adefc44

## Comprobabilidad del enfoque
Sin enfoque previo; respondo sobre los criterios. Sí se puede demostrar desde fuera con git real: el árbol y el padre del commit nuevo en el bare, el diff por tarea y el recuento `claves-anadidas=N`. Hay dos excepciones. La «relectura antes del commit» no deja huella que se pueda observar. El «aborto si la ref cambió» choca con `transaccion`, que ante un non-fast-forward reintenta y vuelve a ejecutar `aplicar` sobre la punta nueva (`estado/transaccion.rs:456`, `:274-279`).

## Pruebas que hacen falta
- Fixture «Topoplanet en pequeño»: `repo_aplicable` + `con_versionados_016`, migración, un commit que quita `legado:` de las tareas y un commit posterior que cambia `titulo` y el cuerpo de TASK-001. Después `--simular --desde <base>` → `--plan <h> --desde <base>`. Se asevera que `claves-anadidas=2×N` y que el padre del commit nuevo en el bare es exactamente la ref anterior, sin force. El `diff-tree --name-only` es justo la lista de `TASK-*/tarea.md`, que hay que escribir a mano: así sale si se cuela `ROADMAP.md` o `legado/`. El título y el cuerpo posteriores siguen byte a byte — git real — Mutación: construir la tarea desde el texto 0.16 y no desde la punta leída devuelve el título viejo y lo pone rojo; añadir el texto sin fusionar deja dos `legado:` y también lo pone rojo.
- En el mismo fixture, una tarea que ya trae `legado: {revision_codex: X}` con un valor distinto del origen: solo se añade `ultimo_commit_revisado` y X no cambia — git real — Mutación: sobrescribir las claves existentes con el valor del origen.
- Repetir `--simular` y `--plan` da `claves-anadidas=0`, `sin-cambios` y el bare con la misma ref. Además, todas las tareas se leen sin avisos con una orden lectora de tc2 — git real — Mutación: quitar el filtro «solo las que faltan» lo pone rojo (vuelve a añadir o duplica).
- Ref movida entre simular y aplicar: otro clon empuja a `taskcodetwo/tareas` (el patrón de `estado_remoto_por_delante`, `:2728`). `--plan <h>` sale con motivo y sin escribir, y el bare queda en el SHA del otro clon — git real con dos clones — Mutación: quitar la comparación con la ref guardada hace que `transaccion` haga fetch y publique encima, y se pone rojo.
- Base equivocada: hay que distinguir `--desde` sin tareas 0.16 (`sin-origen`), `--desde` sin migración en la rama (`sin-migracion`) y `--desde` que no es commit. En los tres casos: código 3, sin `claves-anadidas=`, `instantanea` y `for-each-ref` iguales en el clon y en el bare — git real — Mutación: aceptar una base vacía y seguir; tiene que salir rojo por la instantánea, no solo por el código.
- Ampliar `deshacer_excluyente` (`migrar.rs:1240`): `--simular --desde` y `--plan h --desde` pasan a ser válidos. Siguen siendo `uso` con `--deshacer` o `--informe` a la vez — unitario — Mutación: aceptar `--desde` con `--deshacer`.

## Lo que se rompe de lo existente
- `deshacer_excluyente`, filas `["--simular","--desde","a"]` y `["--plan",h,"--desde","a"]` (`migrar.rs:1272-1273`) — pasan de `uso` a buenas — es justo la forma de la CLI que fijó Carlos en 212a/212c.
- `ya_migrado_uso_y_cli` (`tests/actualizar_proyecto.rs:215`): `--simular` sin `--desde` en formato 2 tiene que seguir dando `sin-cambios` en una línea — no debe cambiar. Si cambia, es una regresión, no un ajuste.
- `informe_sin_escribir` (`:1419`) solo admite `--informe`. Se parametriza para reutilizarlo en el caso de base equivocada, en vez de copiarlo (4D).

## No cubierto a propósito
- Carrera dentro de la propia transacción (push rechazado → reintento sobre otra punta) — en caja negra exige un `pre-push` en el clon que empuje al bare una sola vez: frágil y lento. Solo compensa como unitario de `aplicar` sobre `EnMemoria` (`estado/prueba.rs:113`), y solo si la operación puede ver la ref esperada.
- La relectura como guarda aparte — solo se pone roja inyectando un serializador roto, y eso es código de prueba en el binario, que Carlos ya rechazó en 212c. Queda la postcondición «todas se leen».
- El cerrojo — es de `transaccion`, y sus tests ya lo cubren (sin verificar, ver suposiciones). Repetirlo aquí sería duplicación.

## Coste de mantenimiento
El fixture «migrado sin legado» se construye a mano quitando `legado:` de la rama, y se rompe en silencio si cambia el formato de `legado:`. Las listas esperadas tienen que seguir escritas a mano, nunca derivadas de `AL_LEGADO`/`FILAS` del código. El ensayo de Topoplanet no es repetible en CI: es evidencia de una vez, con su comando en el Resultado.

## Desacuerdos previstos
- Con arquitectura — si se usa `transaccion` tal cual — su reintento re-ejecuta `aplicar` sobre otra punta, justo lo contrario de «abortar si la ref cambió». Hace falta que `Operacion` vea la ref esperada (el trait `Estado` no expone `commit()`, `lectura.rs:17`) o rechazar en el primer reintento. Si no, el criterio no se puede probar.
- Con arquitectura y riesgos — la prueba de que no se pierde nada después de recuperar — `--informe` lee el commit de la migración, no la punta (`migrar/informe.rs:182-187`). Tras recuperar seguiría dando `perdidos=2400` en Topoplanet. O el informe aprende a ver la recuperación, o «no perdió datos» queda sin oráculo independiente: solo «claves-anadidas» y «repetir da 0», que salen de la misma orden.
- Con riesgos — el ensayo de Topoplanet — tiene que correr con `origin` apuntando a un bare local copiado en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\task-212d`. Si no, `transaccion` publica en el remoto real. Lo pongo como condición del ensayo, no como precaución.

## Suposiciones no verificadas
- Que 2400 = 2×1200 porque todas las tareas de Topoplanet carecen de las dos claves — mirar en la copia `80a9f67^1` cuántas traen `revision_codex`/`ultimo_commit_revisado` fuera del valor por defecto.
- Que `transaccion` con `Contexto.roadmap = Some` mete `ROADMAP.md` en el commit (`transaccion.rs:393`) — decidir si la recuperación lo pasa a `None`; la prueba de la lista exacta lo detecta.
- Que `RecuperarLegado` devuelve `exige_red() = true`; si no, sin red se guarda como pendiente y se re-ejecuta más tarde, saltándose el aborto — mirar `pendientes::listar` y añadir un caso sin red si es `false`.
- Que los tests de `estado` ya cubren el cerrojo ocupado (`motivo=cerrojo`) — buscar en `tests/estado_*.rs`.
- Que `--simular --desde` incluye la ref de `taskcodetwo/tareas` en el hash del plan — si no, la prueba de la ref movida debe esperar `plan-distinto` y no un motivo propio; patrón en `legado_cambiado_tras_simular_es_plan_distinto` (`:1709`).
