# Plan — TASK-088: F4-9 Progreso del lote en el terminal

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 60 min

Senales: 4 ficheros de produccion tocados (`progreso/`, `lote/mod.rs`, `estimacion/`) y uno nuevo pequeno, una extraccion de ~5 lineas, pruebas sobre el arnes E2E de lote existente, sin esquema versionado nuevo en la rama de estado.

**Donde encaja.** Un **fichero derivado propio del lote**, `progreso/lote-<nombre>.json`, en la misma carpeta que el progreso de tarea (`.git/taskcodetwo/progreso/`, `huella::CARPETA_PROGRESO`), escrito por `tc2 lote` (que es quien conoce `plan.orden`, `plan.fuera`, integradas, en curso y diario). La status line y `status --seguir` ya pasan por `progreso::linea_en` (`progreso/mod.rs:155`, `main.rs:48`): ahi se anade el tramo del lote, sin git ni tokens. No se toca `Progreso` ni su `VERSION`, ni el diario `lotes/<nombre>.yml` (tiene `deny_unknown_fields`: un campo nuevo haria `diario-ilegible` en binarios anteriores).

Linea objetivo (principal con la tarea en curso):
`TASK-012 · implementacion · … · faltan ≈50 min (p80 65) · n=6 repo · lote noche: tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈15:40 UTC (p80 17:05, p80 corto)`
Entre tareas (sin progreso de tarea) sale solo el tramo `lote noche: …`.

**Orden de construccion:**
1. `estimacion/estimar.rs`: `suma_remuestreada(listas: &[Vec<f64>], vueltas: usize) -> Option<Rango>`, pura y determinista (semilla fija, xorshift interno, sin dependencias nuevas), mas el aviso `P80_CORTO`. Es lo que pide el ADR F1-17 punto 8: hora de fin como intervalo p50/p80 remuestreado, nunca la suma de medianas.
2. `estimacion/mod.rs`: extraer `historico_de(g, dir, vista) -> Result<(Historico, Commits), Fallo>`; hoy la secuencia `estado::tareas` → `commits_de` → `historico` esta duplicada en `estimacion/mod.rs:250-252` y `progreso/mod.rs:251-254`, y el lote seria la tercera copia.
3. `progreso/lote.rs` (nuevo): `ProgresoLote {version, nombre, actual, posicion, total, faltan, apartadas: Vec<(id,motivo)>, pendientes: Option<Rango>, actual_total: Option<Rango>, sin_estimar, calculada}`; `calcular(...)` puro; `escribir`/`leer`/`borrar` con `escritura::atomica`, `lectura::con_tope` y `LIMITE`, validando al leer como `fichero::de_bytes`; `tramo(&ProgresoLote, restante_actual: Option<Rango>, ahora) -> String`, puro, saneado con `tablero::sanear`.
4. `progreso/mod.rs`: `linea_en` lee `lote-*.json` (el de `calculada` mas reciente) y anade el tramo; el restante de la tarea en curso sale de su propio fichero, que ya se lee; si no existe, se usa `actual_total`. Mas `escribir_lote_en(g, dir, &p)` y `quitar_lote(g, dir, nombre)`, mismo patron que `escribir_en` y `quitar`.
5. `lote/mod.rs`: `Lote::nuevo` conserva los `Cuerpo` de cada tarea (hoy se descartan en `.map(|(t, _)| t)` y `estimacion::objetivo` los necesita). El progreso del lote se escribe **solo cuando cambian los recuentos**: tras `crear-rama-lote`, `reservar` e `integrar` correctos. Se borra en `final`/`fin` y en cualquier `parar`. Si la escritura falla, la linea del lote lleva `progreso=no-escrito` (reutiliza `progreso::CLAVE` y `NO_ESCRITO`) y el paso sigue.
6. Adenda en `docs/adr/F1-17-progreso-y-estimacion.md`: fichero aparte para el lote (no en `Progreso`) y la status line abre como mucho un fichero mas.

**Coste:** el historico (O(N) tareas + un `git log`) se calcula unas 2 veces por tarea del lote, no en cada paso de `auto`; la suma remuestreada es k×vueltas (trivial); la status line abre el fichero de la tarea en curso mas uno de lote, con tope de bytes, sin recorrer el historico (L1).

## Reutilizacion (Regla 4D)

**Se usa tal cual:**
- `progreso::linea_en` y `progreso::seguir` (status line y `--seguir`): se extiende el primero, no se crea una segunda vista.
- `progreso::fichero::{carpeta, LIMITE}`, `escritura::atomica`, `lectura::con_tope`, `tablero::sanear`, `progreso::{CLAVE, NO_ESCRITO}`.
- `estimacion::{parecidas, objetivo, Rango, cuantil, mediana, P80, Real::total}`: la distribucion de cada pendiente son los `Real::total` de sus parecidas, la misma cascada de `estimar`.
- `progreso::linea::SEP` y `con_antiguedad`, `estimacion::minutos`, `fecha::instante` (hora `HH:MM` UTC).
- En `lote/mod.rs`: `Lote::nuevo`, `planificar::Plan::fuera`, `paso::Hechos`, `diario::Diario::integradas`.
- Pruebas: arnes E2E `lote_de_cinco_termina_con_un_pr` (`crates/tc2/tests/lote.rs:344`), `fichero::tests::ejemplo`, `calculo::tests::{historico, tarea, T0}` y el patron de `c9_seguir_con_reloj_y_parar_inyectados`.

**Se crea nuevo, y por que:**
- `suma_remuestreada`: no existe (buscado `remuestre|bootstrap|suma` en `crates/`); `estimar` da mediana y p80 de una tarea, no de una suma. Va en `estimacion`, donde viven las formulas («sin segunda formula», `calculo.rs:3`).
- `historico_de`: no es nuevo, es unificar una duplicacion existente (`estimacion/mod.rs:250-252`, `progreso/mod.rs:251-254`). No se tocan los sitios que reciben `leidas` y `commits` ya hechos dentro de una operacion (`alta.rs:434`, `estimacion/mod.rs:148`, `importar/mod.rs:157`, `toma/operacion.rs:228`) ni `doctor/estado.rs:79` (sin log a proposito).
- `progreso/lote.rs`: `Progreso` es por tarea y lo escriben `refrescar` y `start`; si el lote escribiera ahi habria dos escritores, y `refrescar` no conoce `plan.fuera` ni corre entre tareas.

## Lo que el rol no cubrio

- Criterio 1: la forma lo cubre; no se ha mirado si los numeros aciertan en un lote real (el p80 corto esta medido en ADR F1-17 PoC F: 46,2 % en ToolsaWeb), ni bordes (lote sin datos, reloj atrasado, fichero a medias o tocado a mano), ni lotes en paralelo (F9-4).
- Criterio 2: sin rol de dominio; las reglas de negocio se resuelven abajo en «Lo que necesita decision de una persona».
- Fuera de alcance: fallos, presupuesto, `--reanudar`, informe y apartar en rojo (TASK-087); metricas finales (TASK-090).
- No hubo roles de riesgos, testing ni dominio: el plan de pruebas es del rol de arquitectura.

## Riesgos aceptados y que los contiene

- **Fichero de lote huerfano** si se mata el proceso (arquitectura): el tramo anade «(dato de hace N min)» con `con_antiguedad` pasados 45 min (`UMBRAL_MIN`); la limpieza definitiva llega con `--reanudar` (TASK-087).
- **La status line abre un fichero mas** que la letra del ADR F1-17 p.8 (arquitectura): tope de bytes, en la practica un unico fichero de lote, y adenda en el ADR.
- **Hora de fin aproximada**: mezcla el restante en vivo de la actual con el p50/p80 remuestreado del resto (arquitectura): aviso `p80 corto` en la linea; la calibracion es de F8-7 / TASK-090.
- **Coste O(N) del historico en `tc2 lote`** (arquitectura): solo en crear, reservar e integrar.
- **Pendientes sin datos (`sin-datos`)** (arquitectura): la hora se da como cota «fin ≥HH:MM (k sin estimacion)»; nunca se inventa un numero (ADR F1-17 D3a).

## Plan de pruebas

Tests nuevos por criterio (presupuesto de 1 a 3 por criterio; si se pasa, el motivo):

**Criterio 1 — En un lote de 5 se ve cuantas faltan y cuando acabara (3 tests).**
- T1 `progreso::lote` (unidad): lote de 5 con 2 integradas, la 3.ª en curso y 1 en `fuera`, `historico()` conocido y reloj fijo → linea exacta «tarea 3 de 5 · faltan 3 · apartadas 1 · fin ≈HH:MM UTC (p80 HH:MM, p80 corto)». Mutacion: no restar integradas en `faltan`, o quitar el aviso `p80 corto`.
- T2 `estimacion::suma_remuestreada` (unidad): determinista (dos llamadas iguales); listas constantes → suma exacta; cinco listas `[0,0,100]` → p50 > 0 aunque la suma de medianas sea 0. Mutacion: devolver la suma de medianas, o semilla aleatoria.
- T3 E2E ampliando `lote_de_cinco_termina_con_un_pr`: tras `reservar` la 3.ª, `progreso::linea_en(clon, ahora)` contiene `lote <n>: tarea 3 de 5` y `fin`; tras `final` ya no contiene `lote`. Mutacion: no escribir en `reservar`, o no borrar en `final`/`fin`.

**Criterio 2 — Cumple F4-9 y RR-19: status line y `--seguir`, sin tokens, tarea actual y apartadas (3 tests).**
- T4 `orden_estado` (sin `Git` en la firma): en el principal con solo el fichero de lote sale el tramo solo; con el de una tarea, la linea de la tarea + ` · lote …`. Mutacion: `linea_en` ignora `lote-*.json`.
- T5 `seguir` con reloj y parada inyectados: al reescribir el fichero de lote (una integrada mas) emite una linea nueva con `faltan` uno menos. Mutacion: `seguir` cachea la linea del lote fuera de `linea_en`.
- T6 `progreso::lote::leer`: otra `version`, fichero a medias o nombre con ANSI/bidi → sin tramo o saneado, sin caracteres de control. Mutacion: quitar la validacion al leer o `sanear` del nombre.

Ninguno pesado (sin rendimiento ni escala; T3 reutiliza el E2E existente sin anadir tareas).

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

Decisiones (Carlos delega «opcion recomendada» para la cadena 088 → 058 → 087, 2026-11-30): se toman las propuestas del rol.
1. Hora de fin: `HH:MM UTC` desde `fecha::instante`, sin dependencia de zona horaria.
2. «Apartadas» hoy = las de `plan.fuera`; TASK-087 anadira las apartadas en rojo a la misma lista.
3. Al parar se borra el fichero de lote (el estado «parado» es de TASK-087).
4. Fichero aparte frente a ampliar `Progreso`, con adenda en el ADR F1-17.
5. «Faltan» incluye la tarea en curso (faltan = no integradas).
