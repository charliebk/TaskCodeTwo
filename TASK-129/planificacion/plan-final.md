## Enfoque propuesto
Duracion estimada: 120 min (de la rama abierta al cierre con merge; senales: 0 ficheros de codigo, 1 ADR nuevo en docs/adr/ + indice README, 5 criterios, revision por pares)
Se crea docs/adr/F11-1-panel-web.md: alternativas (servidor embebido, pagina estatica, vista en plataforma, HTML sin JS de Topoplanet), decision y motivo (arquitectura: servidor sincrono `std::net` en 127.0.0.1:0 con Vue compilada y embebida; Node solo en xtask).
Orden: contrato JSON v1 (`version: 1`, un productor `panel::datos` para `/api/v1/panel` y `tc2 panel --json`), puerto y `panel.json`, seguridad en dos modos (lectura / trabajo), lista de bloques de Topoplanet con diferencias, y la costura de la TASK-223 solo descrita.
No se escribe codigo (Fase 11, tarea ADR). La implementacion queda para F11-2..F11-7 y TASK-223, en el orden de arquitectura.

## Reutilizacion (Regla 4D)
- `situacion::calcular` (situacion.rs:147), `metricas::fuente::{abrir,filas}` (fuente.rs:104,151), `progreso::calculo::calcular` (calculo.rs:42) — el ADR obliga a componerlos, no recalcular; si falta un dato se amplia el modulo dueno (arquitectura).
- `huella::CARPETA_COMUN` (huella.rs:60, resuelta desde git-common-dir en huella.rs:111) — `panel.json` va junto a `estado.lock` e `identidad.yml` (arquitectura); responde la duda de worktrees de riesgos (visto por el unificador con grep).
- `TcpListener::bind("127.0.0.1:0")` — descarga.rs:418 y el ayudante de tests/comun/http_mock.rs:96,109 (TASK-159 ya unifico los demas; queda git_push.rs:277 en linea) — precedente de bind sin puerto fijo.
- Nuevo: modulo `panel` (orden, datos, servidor) y `web/panel/` — no hay servidor HTTP en tc2 ni codigo del visor F10-15 aprovechable (Fase 10 descartada, segun arquitectura); el axum+tokio de Topoplanet no encaja en un tc2 sincrono.

## Desacuerdos entre roles, y como se resuelven
- Donde vive la confirmacion personal de la 223 — arquitectura: puerto `Confirmador` (Windows Hello) delante de `POST /api/v1/acciones` / riesgos: eso protege el boton y no la firma; el agente firma con `git commit -S` o usa el token `gh` ya desbloqueados (F1-6 l. 628-632, verificado) — gana riesgos — es la opcion segura y la unica que no es Disfraz 4D: el ADR escribe que un Confirmador delante del endpoint NO cumple RR-04 frente a un agente del mismo usuario; la eleccion final sube a decision humana.
- Alcance de la v1 y criterio "no escribe nada" — arquitectura: v1 de solo lectura y escritura como v1.1 del mismo servidor / riesgos: separar modo lectura y modo trabajo y decir que garantia conserva cada uno — gana riesgos — el modo lectura cumple el criterio literal sin endpoints de escritura montados; el de trabajo no se presenta como una ampliacion inocua.
- Reutilizar el panel vivo — arquitectura: pid vivo + `GET /api/v1/salud` con el token / riesgos: no basta el pid; preguntar id de proyecto y nonce porque Windows reutiliza pid y puerto — gana riesgos — es mas estricto y cubre el criterio "dos proyectos nunca chocan" ante ficheros viejos.
- Lotes de la 223 — arquitectura: lista de ids, una confirmacion, N transiciones / riesgos: confirmacion atada a ids y hash (`Plan-Blob`, F1-18 FI1) que se ven, rechazo del lote entero si algo cambia, cada tarea unidad reanudable con resultado propio — gana riesgos — merge en develop es sin retorno (riesgos); arquitectura no lo contradice, solo no lo cubre.
- Defensa frente al navegador — arquitectura: el token protege de DNS rebinding y otras pestanas / riesgos: ademas validar `Host` y `Origin`, sin CORS abierto, ningun GET que escriba — gana riesgos — el token esta en un fichero legible y en la URL; la validacion de cabeceras no depende de secretos.
- Coincidencia sin desacuerdo: ambos dicen que el token de `.git/taskcodetwo/panel.json` lo lee el agente y solo sirve frente a otros origenes; el ADR lo escribe sin rodeos.

## Riesgos aceptados y que los contiene
- Lo que la persona ve no es lo que se firma (plan v2 empujado entre pintar y clic) — riesgos — contrato: la peticion lleva el hash mostrado; si no coincide, rechazo.
- Confirmacion arrancada a la persona (aviso de Hello lanzado por el agente, tareas suyas en el lote) — riesgos — texto del aviso y lista no salen de datos que escribe el agente; queda como requisito de la 223.
- Lote de cierre a medias, merge sin `finish` — riesgos — unidad reanudable por tarea y resultado por tarea, nunca un "hecho" global (requisito para 223).
- Recalcular en cada GET lee todos los `tarea.md` y lanza `git log` — arquitectura — cache en memoria por (sha rama de estado, sha develop); riesgos lo descarto como suyo.
- Sin cubrir: lista de bloques de Topoplanet (tarjetas, por estado, por hito, por dia, coste por tarea, horas, bloqueadas, avisos) y sus diferencias — ningun rol la hizo (arquitectura solo cita `calculos.rs` como referencia) — la redacta el ADR leyendo herramientas/panel de Topoplanet; la revision la contrasta bloque a bloque.
- Sin cubrir: campos concretos del contrato JSON v1, `--puerto N`, refresco 60 s, tema claro/oscuro y precios.toml — ningun rol — el ADR los fija; precios desde la fuente de F8-1 existente, no un precios.toml nuevo sin buscar antes.
- Sin cubrir: "no expone secretos" (que no sale en el JSON: tokens, identidades, rutas de clave) — ningun rol — lista explicita en el ADR.
- Suposicion no verificada: `metricas::fuente::filas` da coste y horas suficientes para la paridad — arquitectura — comparar con `calculos.rs` de Topoplanet al redactar.
- Suposicion no verificada: `situacion::calcular` funciona igual sobre `Fuente016` — arquitectura — mirar antes de prometer paridad en proyectos 0.16.
- Suposicion no verificada: Windows Hello atable a la firma (`ed25519-sk`) o al token `gh`, y texto del aviso no controlable por el agente (`UserConsentVerifier`); equivalente en Linux/macOS — riesgos y arquitectura — se verifica en la 223, no en la 129.

## Plan de pruebas
Tests nuevos por criterio (tarea ADR sin codigo: las pruebas son comprobaciones del documento que reproduce el revisor):
- Criterio 1: el ADR tiene las 3 alternativas del enunciado + HTML sin JS, decision y motivo — contra docs/adr/F11-1-*.md — quitar una alternativa lo pone rojo — enunciado.
- Criterio 2: contrato v1 con `version: 1` y cada campo con su modulo dueno (situacion, metricas, progreso) — contra el ADR y los .rs citados — un campo sin dueno o un calculo duplicado — arquitectura.
- Criterio 3: los 8 bloques listados, cada uno con "se reproduce" o diferencia justificada — contra herramientas/panel de Topoplanet — omitir "avisos" o "bloqueadas" — unificador (hueco).
- Criterio 4: modo lectura sin endpoints de escritura, Host/Origin, token solo frente a origenes, lista de secretos que no salen; dice que un Confirmador delante del endpoint no basta para RR-04 — contra F1-6 l. 628-632 y F1-8 — suavizar esa frase — riesgos.
- Criterio 5: 127.0.0.1:0, `panel.json` en git-common-dir con url/puerto/pid/token/nonce/id de proyecto, reutilizar o avisar, `--puerto N` opcional — contra huella.rs — reutilizar solo por pid vivo — riesgos.
- Decision TASK-223 recogida (bandeja, lotes atados a hash, unidad reanudable) — contra tareas/TASK-223/tarea.md — falta la bandeja o el hash — riesgos y arquitectura.

## Lo que necesita decision de una persona
- Garantia RR-04 de la 223: (a) confirmacion en el camino de la firma/merge (FIDO `ed25519-sk` o similar, no verificado con llave real ni con Hello) o (b) Confirmador delante del endpoint con el ADR declarando una garantia mas debil que F1-6 D4a/D4b — recomendacion: (a); si no se verifica, la 223 no puede prometer "sin perder RR-04" y se reformula — es caro de deshacer y cambia la promesa de una decision de Carlos.
- Criterio 4 de la 129 ("no escribe nada") frente a la 223 — recomendacion: la 129 cumple el criterio en modo lectura y deja el modo trabajo como extension documentada con garantia propia; aceptar que el titulo "solo lectura" ya no describe el producto final — contradice el enunciado firmado.
- Proyectos 0.16 sin bandeja (la 223 lee de la rama de estado) — recomendacion: aceptarlo, el panel en 0.16 es solo lectura — afecta a TaskCodeTwo y CivilBoots, que siguen en 0.16.
- Aprobacion del plan entero con `tc2 approve` — checkpoint humano obligatorio; no se implementa sin ella.

## Decisiones de la persona (Carlos, 2026-12-19: "lo recomendado")
- Entera, sin trocear: es un solo documento ADR.
- Garantia RR-04 de la 223: opcion (a), la confirmacion personal va en el camino de la firma y del merge; si no se puede verificar, la 223 se reformula.
- La 129 cumple "no escribe nada" en modo lectura; el modo trabajo queda como extension documentada con su propia garantia.
- Proyectos 0.16 sin bandeja: el panel en 0.16 es solo lectura.
- Idea de Carlos del panel como gestor de tareas (ver el plan y decidir, arrancar una tarea o un lote, seguir su fase, leer hallazgos, cerrar, ordenar prioridades, dar de alta): el ADR la recoge como direccion del modo trabajo, con el limite de que el trabajo de agente lo hace Claude Code; su implementacion va en tareas nuevas del bloque del panel, no en la 129.