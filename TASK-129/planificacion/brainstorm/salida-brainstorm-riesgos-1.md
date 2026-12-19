## Riesgos, de mayor a menor daño
- La confirmación personal no protege la firma: protege el botón — el agente se salta el panel y firma `approve` con `git commit -S` o usa el token `gh` de la persona, que el servidor tiene cargados o desbloqueados (en `ssh-agent`, en el llavero o en la memoria del proceso, todos del mismo usuario de Windows) — RR-04 queda en apariencia y es un caso claro de Disfraz de la regla 4D — Windows Hello o el toque FIDO tiene que pedirlo la propia operación de firma o de merge, no un endpoint HTTP que va delante; F1-6 ya deja este hueco abierto (líneas 628-632: «el agente puede firmar como ella»).
- Una confirmación que se imita o se arranca a la persona — el agente lanza por HTTP a 127.0.0.1 la petición que hace aparecer el aviso de Hello, o mete tareas suyas en el lote, y la persona confirma sin saber qué — se aprueban o se cierran tareas que nadie ha visto — el texto del aviso y la lista del lote no pueden salir de datos que escribe el agente, y la confirmación se ata a ids y hashes concretos que la persona tiene delante.
- Lo que la persona ve no es lo que se firma — el agente empuja un plan v2 a la rama de estado entre que el panel pinta el v1 y llega el clic — se aprueba un plan que nadie ha leído — la petición lleva el `Plan-Blob` o el hash que se mostró, y si no coincide con el actual se rechaza (criterio «vale la versión firmada» de F1-18 FI1).
- Un lote de cierre que se queda a medias — de N merges, el 3 falla por conflicto, CI en rojo o caída de red — quedan PRs mergeados sin `finish` o al revés; el merge no se deshace — cada tarea se procesa como una unidad reanudable sin repetir lo hecho, y el panel enseña el resultado de cada una, nunca un «hecho» global.
- El fichero de estado del panel apunta al proceso equivocado — tras un cuelgue queda un `pid`/puerto viejo; Windows reutiliza el pid o el puerto lo ocupa el panel de otro proyecto — antes de reutilizar se pregunta al endpoint por el id del proyecto y por un nonce del token; no basta con que el pid esté vivo.
- El token se filtra al agente — si el token va en el fichero de `.git/taskcodetwo/` o en la URL, el agente lo lee — con la TASK-223 deja de proteger nada — el token solo vale para leer; escribir exige además la confirmación personal, nunca solo el token.
- Peticiones desde el navegador (DNS rebinding o CSRF hacia `127.0.0.1:<puerto>`) — se valida `Host` y `Origin`, nada de CORS abierto y nada de GET que escriba.

## Puntos sin retorno
- Merge del PR en `develop` desde el botón Cerrar — `develop` no se reescribe; solo cabe un revert.
- Commit firmado de `approve`/`finish` en la rama de estado ya empujado.

## Descartado a propósito
- Que dos proyectos se peguen por el puerto — con `127.0.0.1:0` el sistema da un puerto libre; el riesgo real es el fichero de estado viejo.
- Rendimiento del refresco en vivo — es de arquitectura.
- Romper el contrato JSON v1 entre versiones de la página — la página la sirve el mismo binario.

## Desacuerdos previstos
- Con arquitectura — si el ADR mete Aprobar/Cerrar como endpoints del servidor de lectura protegidos solo con el token — no cumple RR-04 contra un agente en la misma máquina; la confirmación tiene que estar en el camino de la clave y del token de merge, o el ADR tiene que escribir sin rodeos que la garantía es más débil que la de F1-6 D4a/D4b.
- Con dominio — lote con una sola confirmación para cualquier N — sí, pero ligada a la lista exacta de ids y hashes que se ve; si cambia algo, se rechaza el lote entero.
- Con el criterio de seguridad de la 129 («no escribe nada en el repo ni en la rama de estado») — la decisión de la TASK-223 lo contradice; el ADR tiene que separar el modo de lectura del de trabajo y decir qué garantía conserva cada uno.

## Suposiciones no verificadas
- Que Windows Hello se pueda atar a la firma SSH o GPG o al token `gh`, y no solo pedirlo antes — mirar `ed25519-sk` con Hello en Windows 11 y la alternativa en Linux y macOS.
- Que el servidor necesite cargados la clave y el token de la persona mientras está vivo — depende de arquitectura.
- Que `.git/taskcodetwo/` se resuelva bien desde un worktree — usar `git rev-parse --git-common-dir`.
- Que la bandeja de la 223 lea solo la rama de estado de la 2.0 — los proyectos en la 0.16 se quedarían sin botones.
- Que el aviso de Hello deje mostrar un texto que el agente no controla — API `UserConsentVerifier`.

Fuentes: `docs/adr/F1-6-identidades-agente-revisor-persona.md` (D4a/D4b, l. 628-632), `docs/adr/F1-18-hito-de-decisiones.md` (FI1), `tareas/TASK-223/tarea.md`, `Topoplanet/herramientas/panel/src/main.rs` (puerto fijo 8790, sin token).
