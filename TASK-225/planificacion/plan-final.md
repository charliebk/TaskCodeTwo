## Enfoque propuesto
Duracion estimada: 205 min (de la rama abierta al cierre con merge; senales: ~12 ficheros de codigo en 4 capas (salida, hallazgos/revision, ciclo, carril), 6 criterios, 4 partes; la estimacion de la tarea daba 95-144 min y arquitectura sumo ~205 min)
Se corrige en las costuras que ya existen, sin modulos nuevos (arquitectura): `Salida` (`lib.rs:108`, `contrato.rs`), `hallazgos/ronda.rs` + `revision/guardar.rs`, `tarea/coste.rs`.
Orden: A salida/auto/autorrevision-precondicion; B rondas locales y autorrevision 4D; C tokens por fase y `chore`; D devolver al plan, rama heredada y falsos de review.
Pasa de 60 min: se trocea en 4 partes (ver `## Troceo`). Este plan no vale hasta que una persona lo apruebe con `tc2 approve`.

## Reutilizacion (Regla 4D)
- `Salida` y `con_aviso` — `crates/tc2/src/lib.rs:108,309` (26 usos en 9 ficheros: config, hallazgos/orden, revision, roadmap x9, seleccion x3) — unica costura de stdout/stderr; auditar todos los usos antes de mover nada
- `Coste::aplicar_a` — `tarea/coste.rs` — ya escribe `tokens_<fase>`; el esquema no cambia (`alta.rs:843`)
- `informes_de_ultima_ronda` (filtra por `origen`, TASK-209c) y `abiertos.json` — `hallazgos/` — base de la ronda local y los abiertos sin CI
- `liberar.rs` — `ciclo/` — precedente para la orden de devolver al plan; lista de tipos en `carril.rs:684` para `chore`
- Nuevo: ninguna pieza ni modulo; solo una constante de formato 4D en el catalogo i18n (no una segunda regex) y una orden nueva de devolver al plan sobre las transiciones existentes.

## Desacuerdos entre roles, y como se resuelven
- Donde imprime `finish` su ok — arquitectura: stdout normal, codigo 0, probado por captura; la tty es fragil / riesgos: igual, un canal consola/tty es el cambio de contrato mas peligroso / el criterio 1 dice "en la terminal de la persona" — gana stdout normal sin tty (opcion mas segura segun la instruccion del encargo; coinciden los dos roles). El criterio se lee como "visible en la terminal por stdout"; si la persona queria tty, ver decisiones.
- Orden y troceo — arquitectura: 4 partes y 1, 3, 14, 6 dentro de ellas / riesgos: partes separadas para lo no cubierto por criterios (1, 3, 14, 6) porque cada contrato tocado multiplica el riesgo — gana arquitectura en el reparto, con un matiz de riesgos: A y D no comparten contratos, y 3 (identidad) se deja fuera como pide riesgos; 1, 14 y 6 quedan en su parte pero cada una con su propio commit y test.
- Friccion 3 — arquitectura no la nombra / riesgos tampoco (solo descarta 10, 11, 12 y doctor) — queda en "Sin cubrir".
- Salidas que faltaron: ninguna; llegaron arquitectura y riesgos (no se lanzo rol de rendimiento ni otros). Coinciden en casi todo y ambos partieron del mismo enunciado: coincidencia alta, no es consenso verificado.

## Riesgos aceptados y que los contiene
- Contrato de salida roto en silencio (5, 8) — riesgos — grep de consumidores (`plugin/`, `scripts/`, `crates/tc2/tests`) antes de tocar y test que fija stdout/stderr/codigo por orden afectada
- "Terminada" confundida con exito (9) — riesgos — decidir por estado persistido explicito, no por motivo vacio; conservar codigo distinto si alguien lo consume
- Devolver al plan (2) deja estado mixto si se corta — riesgos — un solo paso final, idempotente, rechaza con cambios sin commit o PR abierto, no toca rama ni artefactos
- Ronda duplicada o abiertos equivocados (15) — riesgos — ronda = maximo de origen local + 1 (arquitectura); validar tarea y ronda previa de `abiertos.json`
- Autorrevision permisiva (13) — riesgos — gramatica explicita, detalle opaco, error con formato y ejemplo
- Tokens malformados o falso positivo de `.gitignore` (16, 7) — riesgos — registro de mejor esfuerzo con aviso, nunca bloqueante; no apagar la deteccion real de desviacion
- Datos viejos — riesgos — campos nuevos opcionales, sin reescribir historicos
- Sin cubrir: friccion 3 (`tc2 identidad` sin `personas.yml`) — ningun rol — Resultado: corregirla en la parte D si cabe, o motivo de no hacerlo
- Sin cubrir: friccion 4 y avisos de doctor — arquitectura los manda a TASK-210; sin confirmar que 210 los recoja — comprobarlo y anotarlo en el Resultado
- Suposicion no verificada: terminar/ y desinstalar/ son los unicos stderr con codigo 0; `finish` ya acepta tokens; `abiertos.json` se escribe en local; la 1 no esta resuelta por otra tarea — arquitectura (solo leyo firmas) — mirar `con_aviso` en `alta.rs:607`, `confianza/mod.rs:405`, `ciclo/operacion.rs`, `git/rama.rs`
- Suposicion no verificada: PowerShell 5.1 y pwsh 7 tratan igual el stderr; hay consumidores del ok de finish; `tc2 auto` terminada hoy devuelve codigo != 0 — riesgos — probar en ambas shells y buscar consumidores

## Plan de pruebas
Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):
- `finish` y `desinstalar` ok: stderr vacio, linea ok en stdout, codigo 0 — captura del binario — volver a escribir el aviso en stderr — arquitectura/riesgos
- `auto` sobre tarea terminada: responde terminada, sin diagnostico de fallo ni `motivo=` vacio — fixture de tarea terminada — quitar el caso previo al dictamen — arquitectura
- `auto` con estado corrupto no se confunde con terminada — fixture con estado ausente — decidir por ausencia de motivo — riesgos
- `autorrevision` acepta linea 4D con detalle entre parentesis; el rechazo nombra formato y ejemplo; parentesis anidados/saltos se rechazan — unitario de `autorrevision.rs` — regex permisiva o error sin formato — arquitectura/riesgos
- Local: 2.a revision guarda ronda=2 y el prompt lleva los abiertos de `abiertos.json` sin CI; `abiertos.json` ajeno o corrupto falla claro — repo temporal — contador fijo a 1 — arquitectura/riesgos
- `finish` con tokens por fase los registra y F8-7 los muestra; tokens negativos/malformados avisan sin bloquear — tarea temporal — no llamar a `aplicar_a` — arquitectura/riesgos
- `new --tipo chore` y orden de devolver al plan (idempotente, rechaza con cambios sin commit) — tarea temporal — quitar `chore` de `carril.rs:684` — arquitectura/riesgos

## Troceo
### Parte a: salida limpia, `auto` terminada y precondicion de autorrevision (~45 min)
Fricciones 5, 8, 9, 14 y criterios 1-2. Primero el grep de consumidores del stderr/ok.
### Parte b: rondas locales y autorrevision 4D (~55 min)
Fricciones 15, 13 y criterios 3-4.
### Parte c: tokens por fase y `chore` (~50 min)
Fricciones 16, 6 y criterio 5.
### Parte d: devolver al plan, rama heredada y avisos falsos de review (~55 min)
Fricciones 2, 1, 7 y 3 si cabe; la tabla final (criterio 6) se cierra aqui: cada entrada corregida o con motivo. Fricciones 10-12 y doctor: 11 y 12 ya por TASK-224 (solo comprobar regresion), 10 menor documental, doctor a TASK-210.

## Lo que necesita decision de una persona
- Criterio 1 dice "en la terminal de la persona": se aplico stdout normal (opcion segura). ¿Hace falta de verdad escribir en la tty/consola? Si si, es un canal nuevo y un cambio de contrato (riesgos); no lo decide un rol.
- Aprobar el troceo en 4 partes y que la friccion 3 entre en la parte d o se descarte con motivo.
- Aprobacion del plan entero (`tc2 approve`): ninguna parte puede empezar sin ella.
