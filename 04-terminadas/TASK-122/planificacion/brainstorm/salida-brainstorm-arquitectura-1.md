# Salida brainstorm arquitectura — TASK-122 (ronda 1)

## Enfoque
`--grafo` es un cuarto `Modo` de la orden `roadmap` existente (`crates/tc2/src/roadmap/mod.rs`). Lee el estado con el mismo `situacion_en` que `Imprimir` y saca por stdout un bloque Mermaid con todas las fichas, ordenadas por `s.orden.orden` (el orden de `next`). No pasa por `estado::transaccion` ni hace commit. La generacion nueva vive en `roadmap/generar.rs`, junto a `grafo_del_hito`, y reutiliza `Datos` y `mermaid::Nodo`.

## Piezas y limites
- `roadmap/mod.rs::orden`: `Modo::Grafo` y `[a] if a == "--grafo"`. La rama copia la de `Imprimir`: texto en stdout, avisos y frescura en stderr; con `--json` devuelve `texto=`.
- `roadmap/generar.rs`: `pub fn grafo(s: &Situacion) -> String` (aqui porque `Datos`, `deps` y `Datos::estado` son privados). Se extrae de `grafo_del_hito` (329-340) `fn clase(&self, f: &Ficha) -> &'static str` (viva, terminada, descartada) que usan los dos grafos (4D).
- `roadmap/mermaid.rs::bloque`: se parte en `pub fn dibujo(nodos, aristas) -> String` (sin limite) y `bloque` = `dibujo` + corte de `MAX_ARISTAS`/`MAX_CARACTERES`. Con `bloque` tal cual, un repo grande daria la nota «demasiado grande» y no el grafo completo (criterio 1).
- `i18n/catalogo/roadmap.rs::USO_ROADMAP` (es/en): `[--comparar | --escribir | --grafo]`.
- `situacion`, `siguiente.rs` y `estado` no se tocan. Coste: una llamada a `situacion::calcular`, O(N + aristas).

## Orden de construccion
1. Partir `mermaid::bloque` en `dibujo` + `bloque` (sin cambiar un byte del ROADMAP).
2. Extraer `Datos::clase`; `grafo_del_hito` lo usa (misma salida).
3. `generar::grafo(s)`: nodos en orden `paso`, luego atascadas, luego terminadas y descartadas por numero; aristas de `deps`; ilegibles como borde.
4. `Modo::Grafo` en `mod.rs` y `USO_ROADMAP`.

## Alternativa descartada
- Orden aparte (`tc2 grafo`): duplica despacho, frescura y avisos; el ADR F1-1 §3 lo llama `roadmap --grafo`.
- Filtrar el texto del ROADMAP: exige zona manual valida y mezcla un formato publicado con otro que no.

## Desacuerdos previstos
- «Sin escribir nada»: escribe lo mismo que `roadmap` sin opciones (ref `origin/taskcodetwo/tareas` y marca de sincronizacion F3-5b via `leer_fresco`), ningun commit ni fichero en `tareas/`.
- Zona manual rota: `--grafo` no la necesita; no rechaza con `roadmap-roto`, a lo sumo avisa por stderr como `next`.

## Suposiciones no verificadas
- «Coincide con el orden de `tc2 next`» = los nodos `lista` salen en el orden de `listas=` (mirar RF-04 en `docs/plan/REQUISITOS-FUNCIONALES.md`).
- `lib.rs` pasa `args` a `roadmap::orden` sin filtrar y no hay otra ayuda que liste opciones.
- `Personas` solo se usa en `con_quien` (se puede construir `Datos` con `Personas::default()`).

## Decisiones abiertas
- D1 Nodos: (a) todas las fichas, ilegibles como borde [recomendada]; (b) solo abiertas.
- D2 Tamano: (a) `dibujo` sin limite y aviso por stderr si pasa de lo que pinta GitHub [recomendada]; (b) `bloque` con nota; (c) sin limite ni aviso.
- D3 Agrupar: (a) `flowchart TD` plano con clase por nodo [recomendada]; (b) `subgraph` por hito.
- D4 Envoltura: (a) bloque con valla ```mermaid como el ROADMAP [recomendada]; (b) sin valla.
- D5 Combinaciones: `--grafo` con `--comparar`/`--escribir` da `uso`; `--grafo --json` da `ok` con `texto=` [recomendada].

## Estimacion
Unos 75 min de implementacion (10 + 10 + 30 + 15), sin pruebas.
