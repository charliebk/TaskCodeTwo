# Plan — TASK-068: F9-6 Auditoria externa repetida con el mismo encargo

(Es la respuesta del unico rol de brainstorm, arquitectura, volcada aqui por quien orquesta. Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar, el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 50 min (parte a del troceo; la tarea entera estimaba 100 min)

Senales: 2 dependencias ya cerradas (TASK-066, TASK-067b), 1 fichero nuevo de documentacion, 0-1 test de Rust, 2 capas (auditoria externa y verificacion por quien encarga). Pasa de 60 min: se trocea en a y b (ver `## Troceo`).

Forma: la tarea es un procedimiento y un documento, no una funcion nueva. Se repite el experimento de 2026-11-13 sobre TaskCode 2 y se compara con el.

1. **Encargo literal.** El texto integro del encargo original no se conserva en el repo (solo la cabecera de `docs/auditoria/AUDITORIA-EXTERNA-2026-11-13.md`). Se reconstruye desde esa cabecera y las tres preguntas del veredicto, y se guarda como bloque «Encargo literal» al principio del documento nuevo, para que F8-3 (auditoria por version mayor) lo reutilice. Contenido: agente sin el contexto de las sesiones; buscar solo lo negativo; tratar la documentacion del repo como afirmaciones del autor por comprobar; veredicto en tres preguntas (¿lo usarias?, ¿lo recomendarias a un equipo?, ¿puede llevar un proyecto grande con calidad profesional?); tabla de hallazgos (ID, severidad, area, resumen, evidencia, verificado); seccion «Lo que no pude verificar». Solo cambia el objeto auditado: el CLI Rust `crates/tc2` y `plugin/`, no la 0.16 en TS. Sin preguntas nuevas.
2. **Quien audita y con que aislamiento.** Un subagente de Claude Code con el modelo mas capaz (sin coste extra), sobre un clon limpio de `develop` en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\auditoria-f9-6\clon`, con `tareas/` (el original tambien las tenia), sin `docs/auditoria/*` ni memorias ni este plan, y con prohibicion de leer fuera del clon. Fugas que no se pueden cerrar (el `CLAUDE.md` global y la memoria automatica se cargan solos): se anotan como limite y un hallazgo que cite la memoria se marca contaminado. `CARGO_TARGET_DIR` propio dentro de esa carpeta; sin API de pago.
3. **Entregable.** `docs/auditoria/AUDITORIA-EXTERNA-<fecha>.md` con la estructura de la del 2026-11-13; texto del agente sin retocar; aparte, «Comprobado por quien lo encargo» con su propia columna «Verificado» (comando y salida) por hallazgo.
4. **Comparacion con 2026-11-13.** Una fila por H1..H27 con estado (resuelto / sigue / ya no aplica) y evidencia en tc2; despues los nuevos N1..Nn. «Ya no aplica» solo si el mecanismo no existe en tc2; «resuelto» solo con test o ejecucion que lo demuestre.
5. **Barrido de F9-5** (adenda F9-5 de F1-8: «el barrido no es exhaustivo… queda para F9-6»): punto aparte del encargo: «busca cualquier punto del codigo que ejecute contenido del repo (shell, git, hooks, `-c`) fuera de `proceso::orden_de_shell` y `Git::comando`». La prueba con modelo real y `/dev/null` en Unix siguen como no verificados.
6. **Si alguna pregunta sale «no».** No se fuerza: la tarea se cierra con el documento publicado y verificado; en `## Resultado` el criterio se declara no cumplido con las preguntas que salieron «no»; por cada CRITICO o ALTO verificado se abre una tarea de seguimiento, y F9-9 (publicar 2.0.0) queda bloqueada hasta cerrarlas y repetir la pregunta que fallo en otra tarea.

Orden: encargo (a) → auditoria volcada sin retocar (a) → verificacion (b) → comparacion y barrido (b) → `## Resultado` y seguimientos (b).

## Reutilizacion (Regla 4D)

- `docs/auditoria/AUDITORIA-EXTERNA-2026-11-13.md`: estructura, tabla y preguntas (solo el formato; queda intacta).
- `docs/auditoria/AUDITORIA-2026-12-04.md`: se cita como lectura previa, no se mezcla.
- `crates/tc2/tests/seguridad.rs` y `fixtures/inyeccion/casos.json` (SEG-01..09): evidencia de «resuelto».
- `proceso::orden_de_shell` y `Git::comando`: unicos puntos de lanzamiento declarados; los confirma el barrido.
- Nuevo: solo el documento y, como mucho, un test de barrido en `tests/seguridad.rs`. Sin script ni comando de auditoria (diluvio).

## Lo que el rol no cubrio

- Pruebas sin especialista de testing que las contraste.
- Que pasa si el auditor se niega, agota contexto o no compila: solo anotado como limite.
- Que «buscar solo lo negativo» equivalga al encargo original: suposicion no verificada.
- Falsos positivos: los cubre solo la verificacion de quien encarga.

## Riesgos aceptados y que los contiene

1. Una pregunta sale «no»: prima el resultado honesto; lo contiene la regla de cierre (seguimientos, F9-9 bloqueada).
2. El auditor no esta tan sin contexto como el original: prompt (no leer fuera del clon) y marcado de hallazgos contaminados.
3. El encargo reconstruido puede diferir: queda visible en el documento.
4. El auditor inventa hallazgos: ninguno cuenta sin reproducirlo con un comando.
5. El clon choca con otras compilaciones: target propio, sin solapar; la carpeta se borra al terminar.
6. El test de barrido es un grep fragil: defensa en profundidad; si es ruidoso, se descarta.

## Plan de pruebas

**Criterio 1 («Las tres preguntas responden sí»)**: comprobacion A (`rg` sobre el documento: tres respuestas con si/no explicito y cada CRITICO/ALTO con «Verificado» y comando; mutacion: borrar una respuesta o un «Verificado»); comprobacion B (quien encarga reproduce cada CRITICO y ALTO en un clon propio). Si una pregunta es «no», el criterio no pasa y eso es el resultado.

**Criterio 2 (F9-6 y RR-05)**: comprobacion C (`rg`: el encargo contiene las tres condiciones y las tres preguntas); comprobacion D (`rg -c '^\| H[0-9]+ '` da 27 en la comparacion); test E (Rust, unico nuevo, en `tests/seguridad.rs`): falla si aparece `Command::new` u orden de shell en `crates/tc2/src` fuera de una lista cerrada; mutacion: anadir un `Command::new("sh")` en otro modulo.

## Lo que necesita decision de una persona

Decidido por delegacion de Carlos (2026-12-13: «si necesita respuestas escoge la recomendada»), opcion recomendada en todas:

1. Encargo reconstruido desde la cabecera de la auditoria original.
2. Auditor: subagente de Claude Code con el modelo mas capaz, clon limpio de `develop` con `tareas/` y sin `docs/auditoria/*`, limites del aislamiento declarados.
3. Si una pregunta sale «no»: cerrar con el resultado, seguimientos por CRITICO/ALTO y F9-9 bloqueada por ellos.
4. Test E de barrido incluido (lista cerrada si `Command::new` tiene usos legitimos fuera de los dos modulos).
5. Troceo en a y b.

## Troceo

### Parte a: encargo y auditoria volcada sin retocar

Objetivo: dejar el encargo literal reconstruido y escrito, preparar el clon limpio y el aislamiento en `%LOCALAPPDATA%\pruebas-claude\taskcodetwo\auditoria-f9-6`, lanzar al subagente auditor y volcar su texto sin retocar en `docs/auditoria/AUDITORIA-EXTERNA-<fecha>.md`, con el veredicto en tres preguntas y la tabla de hallazgos. No toca codigo de produccion.

Duracion estimada: 50 min

- [ ] `docs/auditoria/AUDITORIA-EXTERNA-2026-12-13.md` abre con el bloque «Encargo literal» (agente sin contexto, solo lo negativo, documentacion como afirmaciones por comprobar, las tres preguntas y el barrido de F9-5) y los limites del aislamiento
- [ ] El texto del auditor va sin retocar, con el veredicto en las tres preguntas (si o no explicito) y la tabla de hallazgos `| ID | Severidad | Area | Resumen | Evidencia | Verificado |`

### Parte b: verificacion, comparacion, barrido y seguimientos

Objetivo: verificar cada hallazgo CRITICO y ALTO con un comando reproducible, completar la columna «Verificado», escribir la comparacion H1..H27 y los hallazgos nuevos, hacer el barrido adicional de F9-5 con el test E, anotar el resultado de cada pregunta en `## Resultado`, abrir las tareas de seguimiento por hallazgo y borrar la carpeta temporal tras comprobar que no queda nada sin subir.

Duracion estimada: 50 min

- [ ] Cada hallazgo CRITICO y ALTO tiene su fila en «Comprobado por quien lo encargo» con el comando y la salida que lo reproduce o lo descarta
- [ ] La comparacion tiene una fila por H1..H27 de la auditoria del 2026-11-13 (resuelto, sigue o ya no aplica, con evidencia) y los hallazgos nuevos
- [ ] Un test en `crates/tc2/tests/seguridad.rs` falla si `crates/tc2/src` lanza procesos fuera de la lista cerrada de modulos (mutacion: un `Command::new` en otro modulo da rojo)
- [ ] `## Resultado` dice el si o el no de cada pregunta y las tareas de seguimiento abiertas por CRITICO o ALTO verificado

## Troceo aceptado

Troceo aceptado por una persona el 2026-12-13: TASK-068a, TASK-068b, todas en la misma rama. Este plan es el de TASK-068a; las demas partes se planifican al empezarlas.
