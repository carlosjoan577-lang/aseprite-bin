#!/usr/bin/env python3
"""Documentation bookkeeping per version (run from the project root).
  docs_version.py doc  VXXX "Title" 0.X.Y notes.md "RESULT line"   -> CHANGELOG, STATUS, MASTER_PLAN, project.godot version
  docs_version.py hash VXXX "Title"                                   -> appends the current HEAD to docs/VERSIONS.md
notes.md: first section "### Adicionado" etc. (becomes the changelog body) ; STATUS uses the same body."""
import subprocess, sys, re, datetime

cmd = sys.argv[1]
ver, title = sys.argv[2], sys.argv[3]
today = "2026-12-25"
if cmd == "doc":
    num, notes, result = sys.argv[4], open(sys.argv[5]).read().strip(), sys.argv[6]
    cl = open("docs/CHANGELOG.md").read()
    entry = f"## {num} — {ver} {title} ({today})\n{notes}\n\nTestes: `{result}`\n\n"
    cl = cl.replace("# Changelog\n\n", "# Changelog\n\n" + entry, 1)
    open("docs/CHANGELOG.md", "w").write(cl)
    status = (f"# STATUS — Fazenda Apocalíptica\n\n**Marco atual:** {ver} — {title} (versão {num}). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; "
              "validação manual com GPU, mouse/teclado/gamepad reais e dispositivos reais pendente.\n"
              "Todas as versões anteriores seguem validadas (suíte completa roda a cada versão).\n\n"
              f"## Concluído em {ver}\n{notes}\n\nResultado da suíte completa: `{result}`\n\n"
              "Para abrir esta versão ou uma anterior: `tools/version.sh checkout VXXX` (ver `docs/VERSIONS.md`).\n")
    open("docs/STATUS.md", "w").write(status)
    mp = open("docs/MASTER_PLAN.md").read().rstrip("\n") + f"\n| {ver} | {title} | Implementada (0.{num.split('.',1)[1]}) |\n"
    open("docs/MASTER_PLAN.md", "w").write(mp)
    p = open("project.godot").read()
    p = re.sub(r'config/version="[^"]*"', f'config/version="{num}"', p)
    open("project.godot", "w").write(p)
elif cmd == "hash":
    h = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], text=True).strip()
    v = open("docs/VERSIONS.md").read().rstrip("\n") + f"\n| {ver} | {h} | {title} |\n"
    open("docs/VERSIONS.md", "w").write(v)
