"""Genera paridad-taskctl-metricas.json (TASK-058a, F8-1 parte a).

Escribe un corpus sintetico de `tarea.md` de la 0.16 (formato 1, con
`## Transiciones` y los nombres de sus informes de revision) en una carpeta
`tareas/0N-x/TASK-NNN/`, lo pasa por el `taskctl` del PATH y vuelca el
corpus con lo que dijo:

- `taskctl metricas --json --por-version --repo <dir>`: el objeto
  `porVersion` tal cual (n, rondas medias y tokens por version);
- `taskctl metricas --tokens --repo <dir>`: de la tabla por tarea, diseno,
  curso, revision (en minutos; `dia` si taskctl los dio en dias), rondas y
  tokens por fase.

Todo es inventado: ningun dato de los repos privados.

Uso (desde cualquier carpeta; `cargo test` no necesita Python ni taskctl):
    python -I -B generar-paridad.py               # reescribe el fixture
    python -I -B generar-paridad.py --comprobar   # 0 si es igual, 1 si no

La carpeta de trabajo (`%LOCALAPPDATA%/pruebas-claude/TaskCodeTwo/
paridad-f8-1`, o la de temporales si no hay `LOCALAPPDATA`) se borra al
empezar y al terminar.
"""
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

AQUI = Path(__file__).resolve().parent
FIXTURE = AQUI / "paridad-taskctl-metricas.json"
TRABAJO = Path(os.environ.get("LOCALAPPDATA") or tempfile.gettempdir()) / "pruebas-claude" / "TaskCodeTwo" / "paridad-f8-1"


def borrar(p):
    def quitar_ro(f, ruta, _):
        os.chmod(ruta, stat.S_IWRITE)
        f(ruta)
    if p.exists():
        shutil.rmtree(p, onerror=quitar_ro)


def taskctl(*args):
    """`taskctl` del PATH (su script de node, sin pasar por el .cmd)."""
    exe = shutil.which("taskctl")
    if exe is None:
        raise SystemExit("no esta taskctl en el PATH")
    script = Path(exe).with_suffix("")
    orden = ["node", str(script)] if script.is_file() else [exe]
    r = subprocess.run(orden + list(args), capture_output=True, encoding="utf-8")
    if r.returncode != 0:
        raise SystemExit(f"taskctl {' '.join(args)}: {r.returncode}\n{r.stderr}")
    return r.stdout


def iso(dia, hh, mm):
    return datetime(2026, 10, dia, hh, mm, 0, tzinfo=timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def tarea_md(n, estado, filas, tokens):
    """tarea.md de la 0.16 (formato 1) con `filas` = [(fecha, fase, version)]."""
    tok = ["null" if t is None else str(t) for t in tokens]
    trans = "".join(f"| {f} | {fase} | manual | persona | {v} |\n" for f, fase, v in filas)
    return (
        f"---\nid: TASK-{n:03d}\ntitulo: \"Tarea sintetica {n}\"\ntipo: feature\nsprint: 1\netiquetas: []\n"
        "complejidad: media\nmodelo_sugerido: sonnet\n"
        f"estado: {estado}\nplan_aprobado: true\nrama: feature/task-{n:03d}-sintetica\n"
        "asignado_a: ana@example.com\nagente_revisor: general-purpose\nskills_recomendados: []\n"
        "regla_seleccion_skill: null\nultimo_commit_revisado: null\nrevision_codex: false\n"
        f"tokens_diseno: {tok[0]}\ntokens_implementacion: {tok[1]}\ntokens_revision: {tok[2]}\n"
        "creado: 2026-10-01\nactualizado: 2026-10-01\ndependencias: []\n---\n"
        f"## Objetivo\n\nObjetivo de la tarea {n}.\n\n## Criterios de aceptacion\n- [x] C1\n\n"
        "## Transiciones\n\n| fecha | fase | modo | decidido_por | version |\n|---|---|---|---|---|\n"
        f"{trans}"
    )


V14, V16, V12, V9 = "0.14.0", "0.16.1", "0.12.0", "0.9.0"

# (n, carpeta, estado, filas, informes, tokens)
CORPUS = [
    (1, "04-terminadas", "terminada",
     [(iso(1, 9, 0), "plan", V14), (iso(1, 9, 20), "approve", V14), (iso(1, 9, 25), "start", V14),
      (iso(1, 10, 40), "review", V14), (iso(1, 11, 30), "review", V14), (iso(1, 11, 45), "finish", V14)],
     ["informe-revision-1.md", "informe-revision-2.md", "peticion-revision-1.md"], [1000, 20000, 9000]),
    # Racha de dos pausas en la implementacion.
    (2, "04-terminadas", "terminada",
     [(iso(2, 9, 0), "plan", V14), (iso(2, 9, 10), "start", V14), (iso(2, 9, 40), "pausa", V14),
      (iso(2, 10, 0), "pausa", V14), (iso(2, 11, 30), "start", V14), (iso(2, 12, 0), "review", V14),
      (iso(2, 12, 30), "finish", V14)],
     ["informe-revision-1-rust-wasm-reviewer.md", "informe-revision-1-code-quality-reviewer.md"],
     [2000, None, 4000]),
    # Reabierta: el ultimo finish (0.16.1) manda en la version.
    (3, "04-terminadas", "terminada",
     [(iso(3, 9, 0), "plan", V14), (iso(3, 9, 5), "start", V14), (iso(3, 9, 50), "review", V14),
      (iso(3, 10, 30), "finish", V14), (iso(3, 14, 0), "review", V16), (iso(3, 14, 40), "review", V16),
      (iso(3, 15, 0), "finish", V16)],
     ["informe-revision-1.md", "informe-revision-2-x.md", "informe-revision-3-x.md"], [3000, 30000, 12000]),
    # Plan repetido (cuenta el primero) y sin informes: rondas sin dato.
    (4, "04-terminadas", "terminada",
     [(iso(4, 8, 0), "plan", V16), (iso(4, 8, 30), "plan", V16), (iso(4, 9, 0), "start", V16),
      (iso(4, 9, 45), "review", V16), (iso(4, 10, 0), "finish", V16)],
     [], [None, None, None]),
    # Pausa en la revision y un hueco de 3 h sin eventos (sin tope).
    (5, "04-terminadas", "terminada",
     [(iso(5, 9, 0), "plan", V16), (iso(5, 9, 15), "start", V16), (iso(5, 12, 15), "review", V16),
      (iso(5, 12, 45), "pausa", V16), (iso(5, 14, 0), "review", V16), (iso(5, 14, 20), "finish", V16)],
     ["informe-revision-1.md", "informe-revision-2.md", "peticion-revision-2.md"], [500, 8000, None]),
    # Sin version en el finish: grupo aparte.
    (6, "04-terminadas", "terminada",
     [(iso(6, 9, 0), "plan", ""), (iso(6, 9, 30), "start", ""), (iso(6, 10, 0), "review", ""),
      (iso(6, 10, 10), "finish", "")],
     ["informe-revision-1.md"], [100, 200, 300]),
    # Filas de solo dia (anteriores a TASK-052): taskctl da dias.
    (7, "04-terminadas", "terminada",
     [("2026-10-07", "plan", ""), ("2026-10-07", "start", ""), ("2026-10-08", "review", ""),
      ("2026-10-08", "finish", V12)],
     ["informe-revision-1.md", "informe-revision-2.md"], [700, 7000, 1700]),
    # En curso: no entra en --por-version.
    (8, "02-en-curso", "en-curso",
     [(iso(8, 9, 0), "plan", V16), (iso(8, 9, 30), "start", V16)],
     [], [50, None, None]),
    (9, "04-terminadas", "terminada",
     [(iso(9, 9, 0), "plan", V9), (iso(9, 9, 40), "start", V9), (iso(9, 11, 0), "review", V9),
      (iso(9, 11, 5), "finish", V9)],
     ["informe-revision-1.md"], [900, 9000, 900]),
    (10, "04-terminadas", "terminada",
     [(iso(10, 9, 0), "plan", V12), (iso(10, 9, 30), "start", V12), (iso(10, 10, 30), "review", V12),
      (iso(10, 13, 0), "review", V12), (iso(10, 13, 30), "finish", V12)],
     ["informe-revision-1.md", "informe-revision-2.md", "informe-revision-3.md", "informe-revision-4.md"],
     [1100, 11000, 5100]),
]

INFORME = "# Informe de revision\n\nVeredicto: cambios solicitados\n"


def minutos(celda):
    """Minutos de una celda de `formatearDuracion`; `dia` si es en dias; None si `—`."""
    c = celda.strip()
    if c == "—":
        return None
    if c.endswith(" d"):
        return "dia"
    total = 0
    for parte in c.split():
        if parte.endswith("h"):
            total += int(parte[:-1]) * 60
        elif parte.endswith("m"):
            total += int(parte[:-1])
        elif parte.endswith("s"):
            if parte != "0s":
                raise SystemExit(f"segundos en el corpus: {c}")
        else:
            raise SystemExit(f"duracion que no se entiende (mas de un dia?): {c}")
    return total


def numero(celda):
    c = celda.strip()
    return None if c == "—" else int(c)


def tabla_por_tarea(texto):
    lineas = [l for l in texto.splitlines() if l.startswith("|")]
    cab = [c.strip() for c in lineas[0].strip("|").split("|")]
    filas = {}
    for l in lineas[2:]:
        celdas = dict(zip(cab, [c.strip() for c in l.strip("|").split("|")]))
        if not celdas.get("id", "").startswith("TASK-"):
            break
        filas[celdas["id"]] = {
            "diseno": minutos(celdas["diseno"]),
            "curso": minutos(celdas["curso"]),
            "revision": minutos(celdas["revision"]),
            "rondas": numero(celdas["rondas"]),
            "tokens": [numero(celdas["tok_diseno"]), numero(celdas["tok_curso"]), numero(celdas["tok_revision"])],
        }
    return filas


def contenido():
    """Los bytes del fixture: JSON con indentacion 1, claves ordenadas y LF."""
    borrar(TRABAJO)
    tareas = {}
    try:
        for n, carpeta, estado, filas, informes, tokens in CORPUS:
            d = TRABAJO / "tareas" / carpeta / f"TASK-{n:03d}"
            (d / "revision").mkdir(parents=True)
            texto = tarea_md(n, estado, filas, tokens)
            (d / "tarea.md").write_text(texto, encoding="utf-8", newline="\n")
            for i in informes:
                (d / "revision" / i).write_text(INFORME, encoding="utf-8", newline="\n")
            tareas[f"TASK-{n:03d}"] = {"carpeta": carpeta, "tarea": texto, "revision": informes}
        por_version = json.loads(taskctl("metricas", "--json", "--por-version", "--repo", str(TRABAJO)))["porVersion"]
        filas = tabla_por_tarea(taskctl("metricas", "--tokens", "--repo", str(TRABAJO)))
        version = taskctl("--version").strip()
    finally:
        borrar(TRABAJO)
    if set(filas) != set(tareas):
        raise SystemExit(f"la tabla de taskctl no tiene todas las tareas: {sorted(filas)}")
    datos = {"taskctl": version, "tareas": tareas, "filas": filas, "por_version": por_version}
    return (json.dumps(datos, ensure_ascii=False, indent=1, sort_keys=True) + "\n").encode("utf-8")


def main(args):
    if args not in ([], ["--comprobar"]):
        raise SystemExit("uso: python -I -B generar-paridad.py [--comprobar]")
    nuevo = contenido()
    if args:
        igual = FIXTURE.read_bytes() == nuevo
        print(f"{FIXTURE.name}: {'igual' if igual else 'DISTINTO'}")
        return 0 if igual else 1
    FIXTURE.write_bytes(nuevo)
    print(f"{FIXTURE.name}: escrito")
    return 0


sys.exit(main(sys.argv[1:]))
