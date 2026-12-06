# Plan — TASK-059: F8-2 Presupuesto de tokens por carril con desglose

(Es la respuesta del unico rol de brainstorm, arquitectura,
volcada aqui por quien orquesta.
Con un solo rol no hay unificador ni desacuerdos que resolver; en su lugar,
el plan senala lo que ese rol no cubrio.)

## Enfoque propuesto

Duracion estimada: 100 min (partes a+b del troceo; senales: FASES_TOKENS de 3 huecos en `metricas/fila.rs:28` y `tarea/coste.rs:49`; `pausa --sesion` solo escribe implementacion via `transcripcion::medir`; lote ya tiene tope manual en `lote/mod.rs:51-65`; D3a pide tres cifras en ADR F1-4 ~L458-465; Grok puede ser `sin-fuente` segun `AUDITORIA-2026-12-04.md:64-68`)

Extender el pipeline existente (frontmatter `tokens_*` + `## Coste` + `metricas::Fila` + config) para un desglose de **cinco** fases (diseno, implementacion, revision, verificacion, operaciones_git) y un **presupuesto por carril** en `.taskcode/config.yml`, sin inventar un segundo contador paralelo al del lote. La cifra de agente (diseno/implementacion/revision) debe cuadrar con la transcripcion Claude (`~/.claude/projects/*/…jsonl`); si el host no da usage, `tokens=sin-fuente` y no se finge 0. Operaciones Git se mide aparte (bytes de salida de comandos de fase / PoC A), no desde `message.usage`. Orden: modelo y lectura → topes por carril → escritura/medicion → evidencia contra transcripcion y cifras D3a.

## Reutilizacion (Regla 4D)

- `metricas::FASES_TOKENS` / `Fila::tokens` / `tokens_total` (`metricas/fila.rs:28-65`) — se **amplia** el array; no se crea otro agregador.
- `Coste::aplicar_a` + `Uso` (`tarea/coste.rs:246-315`) — unica escritura de filas `## Coste` y suma a `tokens_<fase>`; reutilizar para fases nuevas que tengan fuente de sesion.
- `transcripcion::{medir, sumar_uso, ventanas_en_curso}` (`transcripcion.rs:1-69`) — unica lectura de JSONL; hoy las ventanas son start→review (implementacion).
- `lote::{Presupuesto, gasto_del_lote, sobre_presupuesto}` (`lote/diario.rs:115+`, `lote/mod.rs:386+`, `lote/paso.rs:108+`) — tope de lote y tipica; el presupuesto **por carril** no sustituye esto: lo alimenta con el mismo `tokens_total` ampliado.
- `config::Lote::{presupuesto_tokens, tope_tokens_tarea}` (`config/mod.rs:317-324`, `claves.rs:536-543`) — precedente de topes; **no** vale como presupuesto por carril (es del lote, una cifra, sin desglose).
- `carril::Politica` / `politica_carriles` (`carril.rs`, `config/mod.rs:77-80`) — punto natural para `presupuesto_tokens` (total y/o por fase) endurecible solo hacia arriba, como el resto del suelo.

**Se crea (porque lo existente no cubre):**

- Claves `tokens_verificacion` y `tokens_operaciones_git` en el frontmatter (hoy solo tres en `tarea/modelo.rs:63-65`) y extension de `FASES_TOKENS` a 5.
- Tabla/campos de presupuesto por carril en config (p. ej. bajo `politica_carriles.<carril>` o `presupuesto_tokens_carril`), distinta de `lote.presupuesto_tokens`.
- Contador/registro de **operaciones Git** (bytes de stdout de contratos de fase) alineado con D3a cifra 2 (≤ 2 KB), no con usage de asistente.
- Contrato explicito `sin-fuente` cuando no hay JSONL (Grok Build).

**No se reutiliza como desglose:** el entero `--presupuesto-tokens` del lote solo — es tope manual agregado (`AUDITORIA-2026-12-04.md:97-99`); usarlo como «presupuesto por carril» seria Disfraz.

## Lo que el rol no cubrio

- Criterio «cuadra con la transcripcion»: la forma del desglose y la fuente Claude si; no se ha vuelto a ejecutar una medicion PoC-A sobre una tarea 2.0 real en esta ronda.
- Criterio F8-2 / D3a cifra 1 (0 llamadas git/gh de escritura del agente): es de observacion/hook (ADR D4a), no de schema de tokens; este plan fija donde se reporta, no el enforcer del hook.
- Casos limite de fuentes ambiguas / sesion en otra fase (los cubre parcialmente `coste.rs` fallos cerrados; no se reabren aqui como diseno de riesgos).
- Vocabulario de negocio de «verificacion» en tokens (¿agente leyendo CI vs minutos de CI de F8-1c?): anotado como decision humana abajo.

## Riesgos aceptados y que los contiene

- **Grok Build sin JSONL** (arquitectura / auditoria) — salida `sin-fuente`; el presupuesto no trata ausencia como 0; contiene: contrato de linea y tests de omision.
- **Solo implementacion se mide hoy al pausar** (`FASE_PAUSA` = `FASES_TOKENS[1]`, `coste.rs:47-49`) — diseno/revision/verificacion pueden quedar null hasta que exista ventana/fuente; contiene: null ≠ 0 (misma regla que `fila.rs:15`).
- **Operaciones Git ≠ usage de transcripcion** — desglose de 5 fases mezcla dos instrumentos; contiene: documentar en Resultado y en la tabla que `operaciones_git` sale de bytes de CLI (PoC A / D3a), no de `sumar_uso`.
- **Ampliar FASES rompe supuestos de array `[_; 3]`** en metricas/agregado/lote/informe — contiene: un solo punto `FASES_TOKENS` y compilar/tests de agregado/gasto.
- **Lote sigue con tope manual tipica** — no se rediseña F4-8 en esta tarea; contiene: limite explicito «F8-2 no sustituye `--presupuesto-tokens`».

## Plan de pruebas

Tests nuevos por criterio (1–3; mutacion que lo pondria rojo):

**Criterio 1 — Cuadra con la transcripcion**

- `desglose_implementacion_igual_a_medir`: fixture JSONL + ventanas start→review → `Coste`/`tokens_implementacion` = `transcripcion::medir`. Mutacion: sumar lineas sin filtrar por ventana.
- `sin_fuente_no_escribe_cero`: sin fichero de sesion (o host sin usage) → no toca `tokens_*` / informa `sin-fuente`. Mutacion: default `Some(0)`.
- Evidencia manual: una pausa real con `--sesion` frente al jsonl; diferencia anotada si la hay.

**Criterio 2 — Cumple F8-2 (presupuesto por carril + desglose 5 fases + D3a)**

- `fila_cinco_fases_y_total`: frontmatter con las 5 claves → `Fila.tokens` longitud 5 y `tokens_total` suma solo las con dato. Mutacion: seguir leyendo solo 3.
- `presupuesto_por_carril_desde_config`: carril `fix`/`funcionalidad` con topes distintos; exceso → rechazo/aviso determinista sin inventar gasto. Mutacion: leer `lote.presupuesto_tokens` en su lugar.
- `operaciones_git_por_bytes_no_usage`: N lineas de contrato de fase suman bytes → celda `operaciones_git` (y tope ≤ 2 KB en el informe de cifra D3a). Mutacion: meter esos bytes en `tokens_implementacion`.

## Lo que necesita decision de una persona

El checkpoint humano es obligatorio: este plan no vale hasta que alguien lo apruebe con `taskctl approve`.

1. **Donde viven los topes por carril** (recomendado: `politica_carriles.<carril>.presupuesto_tokens` total, opcional mapa por fase; endurecer solo hacia abajo el gasto permitido / hacia un tope mas estricto, coherente con F1-10).
2. **Que cuenta como `verificacion` en tokens** (recomendado para 2.0: tokens de agente en ventanas ligadas a checks/CI si hay transcripcion; si no, null/`sin-fuente` — **no** reutilizar minutos de CI de F8-1c como tokens).
3. **Alcance de medicion automatica en esta tarea**: ¿solo schema+presupuesto+lectura metricas (parte a) y dejar escritura de diseno/revision/git para parte b, o exigir las cinco escrituras ya?
4. Aceptar o no el troceo.

## Decisiones de la persona (2026-12-05)

- **No se trocea.** Motivo: la persona aprueba la tarea entera para no
  fragmentar el desglose (cinco fases + presupuesto + medicion) en dos
  revisiones; el troceo propuesto queda como orden de implementacion interno
  (primero modelo/metricas, despues medicion/evidencia), no como TASK-059a/b.
- Topes por carril: `politica_carriles.<carril>.presupuesto_tokens` (recomendado).
- `verificacion` en tokens: tokens de agente con transcripcion; si no hay
  fuente, null/`sin-fuente` (no minutos de CI).
- Alcance: las cinco escrituras en esta misma tarea, en el orden a→b del
  troceo propuesto.

## Troceo

### Parte a: modelo de desglose (5 fases) + presupuesto por carril + metricas

Duracion estimada: 55 min

- Extender `FASES_TOKENS`, frontmatter, `metricas::{fila, agregado, salida}` y `tokens_total` a cinco fases (null = sin dato).
- Config de presupuesto por carril + API pura de «gasto vs tope» reutilizable por lote/auto despues.
- `tc2 metricas` muestra el desglose; sin inventar fuentes nuevas de medicion.

### Parte b: medicion alineada a transcripcion + operaciones Git + evidencia D3a

Duracion estimada: 45 min

- Ventanas/fase o puntos de registro que hagan cuadrar diseno/implementacion/revision con JSONL donde exista; `sin-fuente` en otro host.
- Contador de salida visible de operaciones (cifra 2 D3a) → `tokens_operaciones_git` / informe.
- Evidencia: cifras frente a transcripcion y tabla D3a (0 git/gh escritura agente; ≤ 2 KB salida; totales vs 4,65 M / 9,91 M / 11,06 M en tarea comparable).
