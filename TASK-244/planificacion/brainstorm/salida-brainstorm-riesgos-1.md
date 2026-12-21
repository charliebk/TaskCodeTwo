> Nota: salida reutilizada de la TASK-223 (ronda 1), troceada en 244 (bandeja), 245 y 246. A esta tarea le aplica solo la bandeja `pendiente_de_ti`, de solo lectura.

## Riesgos, de mayor a menor dano
- Confirmacion personal imitable: el servidor (servidor.rs, leido) autentica solo con token+cookie, y el token esta en `panel.json` (vivo::escribir) y en la URL impresa; el agente corre como el mismo usuario del SO y puede leerlo — un POST con ese token pasa Host/Origin (el Origin es opcional: `is_some_and`, curl no lo manda) — el agente aprueba/cierra y RR-04 muere sin ruido — la confirmacion debe ser un factor que el agente no pueda producir (Windows Hello/TTY propio del proceso panel, nonce de un solo uso ligado a la accion y al lote), nunca el token ni la cookie.
- Firma/identidad delegada al panel: el panel arranca una vez y vive horas; si cachea `TC2_TOKEN_PERSONA` o la clave de firma en memoria/entorno, cualquier proceso del usuario que lo alcance actua con ella — falsificacion de identidad persistente — resolver la identidad por accion (identidad.rs tiene `quien_ejecuta`/`resolver` y cache con vigencia) y rechazar si decide `agente`; no heredar variables del entorno del padre sin comprobarlas.
- CSRF/DNS rebinding al pasar de GET a POST: hoy 405 en no-GET protege; al abrir POST, `Origin` ausente se acepta y `SameSite=Strict` no cubre curl local — una pagina web maliciosa o proceso local dispara aprobar — exigir Origin presente y propio en POST, cabecera personalizada, Content-Type JSON estricto, y el nonce de confirmacion en cuerpo.
- Lote a medias: N tareas con approve/finish secuenciales con una sola confirmacion; muerte del proceso (Ctrl+C, cierre del navegador, antivirus) en la k-esima — k hechas y N-k no, sin registro claro; en finish ademas merge del PR remoto hecho y finish no escrito (o al reves) — estado divergente rama de estado/PR — orden idempotente por tarea, informe por tarea (ok/fallo/no tocada), reintento que reconoce lo ya hecho; no abortar todo ni seguir ciegamente tras el primer fallo.
- Lista obsoleta (TOCTOU): la bandeja se lee de la rama de estado en un instante; la persona confirma minutos despues; mientras, otra terminal/companero aprueba o cambia el plan (plan_aprobado, hash/firmas) — aprobar un plan distinto al que vio, o doble approve — la confirmacion debe ligar tarea+version/sha del plan visto y revalidar justo antes de ejecutar; fallar si cambio.
- Concurrencia: servidor un hilo por conexion (MAX_CONEXIONES 64, cada hilo con su Git) — dos clics/dos pestañas/dos paneles lanzan approve y finish a la vez sobre la misma rama de estado y worktree `tareas/` — commits cruzados, lock de git, push rechazado — cerrojo en proceso por tarea y global para escrituras sobre la rama de estado; un solo escritor a la vez.
- Tiempos: las esperas son 5 s lectura/10 s escritura; finish (merge, push, firma, CI) puede tardar mucho — el navegador da timeout y la persona reintenta mientras la primera sigue — doble ejecucion — operacion asincrona con id de trabajo y estado consultable, no una peticion bloqueante.

## Puntos sin retorno
- Merge del PR en la plataforma (finish) — no se deshace desde tc2; solo con revert manual y la rama de estado ya firmada.
- Commit firmado de approve/finish publicado (push) — la historia de la rama de estado no se reescribe; la firma queda ligada a la persona aunque fuera un clic errado.
- Ejecucion del lote ya empezada — no hay rollback transaccional entre N tareas.

## Descartado a proposito
- Fuerza bruta del token (32 hex aleatorios, comparacion en tiempo constante, solo 127.0.0.1) — el problema es el acceso local, no el adivinarlo.
- Slowloris/agotar 64 conexiones — solo local, molesto, sin dano a datos.
- Plataformas distintas a Windows para Hello — se decide en dominio; solo avisar de que macOS/Linux necesitan su equivalente o quedan en solo lectura.

## Desacuerdos previstos
- Arquitectura — si propone que el panel ejecute approve/finish por llamada interna a funciones del crate dentro del proceso servidor: mi posicion es que el proceso servidor no debe tener la clave; mejor lanzar `tc2 approve`/`finish` como proceso hijo que pida la confirmacion y la clave por su cuenta (la regla RR-04 ya la verifica el comando).
- Arquitectura — modo de escritura en el mismo servidor y el mismo `panel.json` que el modo lectura (vivo.rs lleva `modo: MODO_LECTURA`): defiendo que el modo escritura no se pueda activar por reutilizacion de un panel vivo ya arrancado en lectura, y que la ficha reutilizada (`confirmado`) no herede capacidades.
- Posible: una sola confirmacion para el lote — acepto una, pero ligada al conjunto exacto (ids+versiones), no a "el lote actual".

## Suposiciones no verificadas
- El agente corre como el mismo usuario del SO y lee `panel.json` — confirmar ruta y permisos de `vivo::escribir` (dir comun de git) en vivo.rs.
- Windows Hello/equivalente es invocable desde un proceso sin sesion interactiva fiable y el agente no puede simularlo — probar un prompt realmente fuera de su alcance (UI segura del SO).
- `approve`/`finish` actuales son idempotentes ante repeticion — mirar tests/aprobar.rs y el ciclo de finish; no lo he leido.
- Las cifras del lote (N commits) pueden entrar en conflicto con la rama de estado compartida y push concurrente — mirar git/estado.rs.
- No he leido web.rs ni vivo.rs a fondo; los riesgos sobre ellos son hipoteticos.
