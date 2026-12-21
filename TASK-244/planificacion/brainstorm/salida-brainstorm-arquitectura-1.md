> Nota: salida reutilizada de la TASK-223 (ronda 1), troceada en 244 (bandeja), 245 y 246. A esta tarea le aplica solo la bandeja `pendiente_de_ti`, de solo lectura.

## Enfoque
Las acciones no se reimplementan en el servidor: el panel (hoy solo GET/HEAD) gana POST /api/v1/accion/{aprobar|cerrar} y delega en un subproceso `tc2 approve|finish` lanzado por el panel, el mismo camino de código que usa la terminal. La confirmación personal es un desafío fuera de banda que el agente no puede alcanzar (Windows Hello o diálogo del SO), emitido por una pieza propia y atado a un nonce de un solo uso por lote. Un lote de N tareas = una confirmación, N invocaciones secuenciales, N commits. La bandeja "Pendiente de ti" sale de `panel::datos` (ya lee la rama de estado); no hay un segundo lector.

## Piezas y limites
- `panel/servidor.rs::responder` — se extiende: hoy el 405 se devuelve antes de rutear (líneas 418-420, leídas). POST pasa por Host, Origin obligatorio (en POST pasa de opcional a exigido) y token, y solo entonces por `accion::manejar`; GET/HEAD siguen intactos — un solo punto de entrada, sin segundo servidor.
- `panel/datos.rs` — se extiende: campo `pendiente_de_ti` (tareas en fase approve y merge-pr). Reutiliza `situacion` y `Fase` (leídas en sus imports); subir `VERSION` solo si el contrato v1 lo exige (aditivo).
- `panel/accion.rs` — se crea nueva: valida el cuerpo (ids, verbo), comprueba la confirmación, ejecuta y devuelve un resultado por tarea. No existe nada parecido en el panel. Frontera: no conoce HTTP (recibe una struct) ni git (usa un trait `Ejecutor`).
- `panel/confirmacion.rs` — se crea nueva: trait `Confirmador { fn pedir(&self, verbo, &[id]) -> bool }`. Implementación real: Windows Hello (UserConsentVerifier) o diálogo nativo; implementación de pruebas inyectada por `TC2_PANEL_PRUEBA`, precedente de `VARIABLE_PRUEBA` en servidor.rs. Nada de código de confirmación viaja en la respuesta HTTP.
- Ejecutor de acciones — se extiende `plan::aprobar_en` (plan/mod.rs:288) y el finish existente; no se duplican. Se prefiere subproceso del propio binario (hereda `TC2_TOKEN_PERSONA` y la clave de firma del entorno del panel), porque approve ya aplica el rechazo RR-04 (catalogo plan.rs:94, leído) y la identidad de agente cae igual.
- Persistencia de lote — no se crea: sin estado, cada acción es una petición completa; reintentar es idempotente porque approve/finish ya rechazan lo ya hecho (suposición).
- ADR de la TASK-129 — se extiende por adenda (precedente: adenda al ADR F11-1 en la TASK-130, commit 96973691).

## Orden de construccion
1. `datos.rs`: `pendiente_de_ti` solo lectura + bandeja en el JSON, entregable sola.
2. `confirmacion.rs` con el trait, doble de prueba y la implementación de Windows.
3. `accion.rs` + subproceso: aprobar/cerrar de una tarea; los tests de agente (curl sin confirmación y token de agente) se rechazan aquí.
4. POST en `servidor.rs` con Origin obligatorio y cuerpo acotado; lote con una confirmación y N subprocesos secuenciales, parando en el primer fallo y reportando por tarea.
5. Adenda al ADR de la TASK-129; la UI de selección múltiple llega con la TASK-241 sobre el contrato ya fijado.

## Alternativa descartada
- Ejecutar approve/finish en proceso desde el hilo del servidor — acopla el servidor a `plan` y a la firma, y mezcla credencial de persona con un proceso que atiende red. El subproceso mantiene la frontera de identidad ya probada, a cambio de un arranque por tarea (coste lineal en N; aceptable con N pequeño).
- Confirmación por token/cookie ya existente — no vale: el agente con acceso a la máquina lee `panel.json` (vivo.rs, leído) y obtiene el token; el token autentica el origen, no a la persona.

## Desacuerdos previstos
- riesgos — POST con Origin obligatorio y cookie SameSite=Strict como defensa suficiente — mi posición: son defensa CSRF, no prueba de persona; la barrera de RR-04 es solo el canal fuera de banda, y no debe relajarse con un modo "sin confirmación" aunque sea solo para pruebas fuera de `TC2_PANEL_PRUEBA`.
- dominio/testing — si el lote debe ser atómico — mi posición: no hay atomicidad posible entre N commits firmados; se ofrece parada en el primer fallo y reporte parcial, no rollback.

## Suposiciones no verificadas
- El agente puede leer `panel.json` y ver el token — leer vivo.rs: ruta, permisos y contenido.
- Windows Hello es invocable desde Rust sin dependencias nuevas y se puede simular en CI — mirar `windows` crate y la política de dependencias del repo.
- `approve` y `finish` son invocables como subproceso no interactivo y detectan "sin terminal" como agente (catalogo identidad.rs:66, 100) — el panel lanzado desde una terminal real heredaría esa condición; confirmarlo, porque el subproceso sin tty podría rechazarse (TTY) y habría que pasar un indicador explícito.
- `finish` hace merge del PR y exige firma — leer ciclo/ para su firma pública y si el merge es una función aparte (`merge_pr` en plataforma, leído solo como trait).
- Nada del ADR F11-1/TASK-129 prohíbe POST (hoy "solo lectura": `MODO_LECTURA` en datos.rs) — leer docs/adr de F11-1; la TASK-129 debe recogerlo.
