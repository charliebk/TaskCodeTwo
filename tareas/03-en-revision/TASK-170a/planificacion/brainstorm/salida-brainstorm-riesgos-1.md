# Salida de brainstorm — TASK-170, rol riesgos (ronda 1)

## Riesgos, de mayor a menor dano

- **Autorrevision obligatoria en `review` con un formato nuevo.** tc2 inventaria una linea «por ronda» cuando el formato ya existe: taskctl 0.20 escribe `## Autorrevision` con `- 4D — <sha>: ... N tests mutados, los N en rojo`, indexado por sha y no por ronda (tareas/04-terminadas/TASK-057b/tarea.md:52). La ADR F1-9 la declara opcional (RF-22; solo 33 de 159 tareas en ToolsaWeb la tienen). Bloquearia a quien no usa la skill auto, a las tareas ya en curso y a otros proyectos; ademas anotar la linea crea un commit y cambia el sha que cita. Mitigacion: leer el formato existente con el sha del ultimo commit de codigo; aceptar N=0 sin tests nuevos; exigirla solo si la fila `approve` de `## Transiciones` lleva una version igual o posterior a la que la introduce; adenda a F1-9.
- **Comprobar la autorrevision solo por presencia es un disfraz.** Copiar el patron de `regla_4d_completa` (hallazgos/mod.rs:2029) da por buena cualquier linea no vacia. Mitigacion: exigir que el sha cite un commit de la rama y que se lea el numero de mutantes; si no, rechazo con motivo propio.
- **Recuento 4D dentro de `roles` del frontmatter.** `roles.revision` tiene `deny_unknown_fields` (tarea/modelo.rs:328-362): un tc2 anterior dejaria de leer la tarea en la rama de estado compartida. Mitigacion: clave de nivel superior (las desconocidas se conservan, modelo.rs:405-408) o fichero aparte.
- **Candidatos de duplicacion como bloqueo, o tan ruidosos que nadie los lee.** Falsos positivos reales: en TASK-039 `nombre` frente a «45 mas», y por cuerpo `nombre`~`texto` al 100 % (un `match` de enum de literales); en los informes de 055 a 057 nadie cita un candidato. Fuera de Rust: `uses: actions/checkout@` 18 veces en workflows; d4-cmp.sh copiado entre TASK-138 y TASK-147; install.sh e install.ps1 pareja intencionada. Mitigacion: siempre pista, nunca bloqueo; descartar cuerpos triviales (un solo `match` de literales o una sola llamada); excluir `tareas/`; tope de candidatos con «y N mas».
- **CI: candidatos contra la base metidos en el prompt.** El workflow saca la base y nunca el head (revision-ia.yml:165-169) y recorta el diff con `head -c "$TOPE"` (:437): contra la base no se ve una copia entre dos ficheros nuevos del mismo diff, y los nombres del PR son datos no confiables. Mitigacion: comparar base mas diff; candidatos dentro de la cerca F6-7 con su propio tope.
- **Desviacion por rutas contra planes sin rutas limpias.** TASK-055c (plan-final.md:17-21) cita `revision/guardar.rs` sin el prefijo `crates/tc2/src`, mezcla rutas solo leidas y omite tarea.md, catalogo y adendas. Comparacion literal: todas se desvian; por sufijo laxo: ninguna. Ademas «anotar en el Resultado» antes de `review` choca con «obligatoria al cerrar» (tarea/cuerpo.rs:21). Mitigacion: en `review`, aviso y nunca bloqueo; bloqueo, si lo hay, en `finish`; plan sin alcance legible da «plan sin rutas», no rechazo.
- **Diluvio por complejidad sin datos.** 122 de ~159 terminadas tienen `complejidad: null`; carril.rs no tiene tabla de tamanos; el riesgo alto «se deriva del diff» (carril.rs:72): un diff grande sube el carril, el carril sube el umbral y el aviso nunca salta. Tests, fixtures y catalogo inflan. Mitigacion: aviso; umbral con el carril declarado; contar aparte tests y generados.

## Puntos sin retorno

- Escribir recuentos o campos nuevos en tarea.md y subirlos a la rama de estado: volver al binario anterior no limpia lo subido; dentro de `roles` rompe tc2 anteriores.
- Cambiar la plantilla de plan-final.md: `es_esqueleto` compara byte a byte (plan/aprobar.rs:104-115); los esqueletos publicados con la vieja dejan de reconocerse.

## Descartado a proposito

- Detectar de forma determinista comentarios que prometen lo que el codigo no hace: no fiable; basta la instruccion a las revisoras.
- Mecanismo propio para dos `review` a la vez: la transaccion de estado ya rechaza escrituras que chocan (supuesto).
- Coste del calculo contra todo el repo: de arquitectura; aqui solo el tope de tiempo en CI.

## Desacuerdos previstos

- Con arquitectura: portar el generador de taskctl 0.20 tal cual hereda su tasa de falsos positivos; sin filtro de triviales y sin tope, mejor no entregarlo.
- Con arquitectura y dominio, sobre que bloquea: duplicacion, desviacion y diluvio deterministas solo como aviso. Bloqueos solo en `approve` (seccion de reutilizacion con contenido y con el titulo que ya escribe taskctl, `## Reutilizacion (Regla 4D)`, presente en 68 planes) y en `review` (autorrevision con el formato existente).
- Con dominio: «mutante en verde y control en rojo» frente al formato real «los N en rojo»; leerlo literal rechazaria todas las autorrevisiones escritas.

## Suposiciones no verificadas

- Por donde escribe el agente `## Autorrevision` y `## Resultado` en tc2 (no hay orden en lib.rs).
- Que Topoplanet u otros proyectos usen ya `tc2 approve` y `tc2 review` (este repo usa taskctl 0.20, RR-14).
- Que la transaccion de estado serialice dos escrituras sobre la misma tarea (estado/transaccion.rs).
- Medicion entre auditorias: `docs/auditoria-4d-*.md` no recoge `docs/auditoria-4d.md` (108 casos); formatos de tabla distintos; 108 frente a 114 no mide una tendencia; riesgo de que el parser devuelva 0 en silencio.
- Que el tope de `tc2 hallazgos prompt` se aplique tambien a las secciones anadidas.
