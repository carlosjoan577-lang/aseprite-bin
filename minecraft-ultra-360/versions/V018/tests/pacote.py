#!/usr/bin/env python3
"""Pacote de texturas testado com jars falsos, feitos aqui, nos dois padrões de nome. Nada do Minecraft é usado."""
import io, os, struct, subprocess, sys, tempfile, zipfile, zlib
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path.insert(0, R + "/tools")
import texturas, pacote_texturas as P
from PIL import Image
erros = 0
def ve(n, c):
    global erros; print(("PASSOU " if c else "FALHOU ") + n); erros += not c
with tempfile.TemporaryDirectory() as d:
    for nome, qual, pl in (("nomes recentes", 0, ""), ("nomes da 1.12.2", -1, "s")):
        with zipfile.ZipFile(d + "/j.jar", "w") as z:
            for i, (k, op) in enumerate(P.N.items()):
                b = io.BytesIO(); Image.new("RGBA", (16, 48), (i % 251, 7, 9, 255)).save(b, "PNG"); c = "assets/minecraft/textures/%s%s/%s.png" % (op[qual][0], pl, op[qual][1])
                if c not in z.namelist(): z.writestr(c, b.getvalue())
        r = subprocess.run([sys.executable, R + "/tools/pacote_texturas.py", d + "/j.jar", d + "/p.bin"], capture_output=True, text=True); a = open(d + "/p.bin", "rb").read()
        ve(nome + ": todas achadas", r.returncode == 0); m, n, s, c = struct.unpack(">4sIII", a[:16]); ve(nome + ": cabeçalho", (m, n, s, c, len(a)) == (b"UTX5", len(texturas.T), texturas.assinatura(), zlib.crc32(a[16:]), 16 + 512 * 1024 * 4 + 3 * 512 * 256 * 4 + 8192 + sum(k for _, k in texturas.FITAS) * 1024))
        o = list(P.N).index("graveto"); i = list(texturas.T).index("graveto"); ve(nome + ": lugar e cor certos", a[16 + (i // 32 * 16 * 512 + i % 32 * 16) * 4:][:4] == bytes([255, o % 251, 7, 9]))
    with zipfile.ZipFile(d + "/v.jar", "w") as z: z.writestr("x", "y")
    ve("jar sem texturas é recusado", subprocess.run([sys.executable, R + "/tools/pacote_texturas.py", d + "/v.jar", d + "/q.bin"], capture_output=True).returncode == 1 and not os.path.exists(d + "/q.bin"))
c = __import__("numpy").arange(64 * 64 * 4).reshape(64, 64, 4) % 251; b = texturas.bau_java(c)
ve("baú do Java: tampa por cima, caixote embaixo e fecho", (b["bau_frente"][2, 1] == c[14, 14]).all() and (b["bau_frente"][15, 14] == c[42, 27]).all() and (b["bau_trava"][5, 7] == c[1, 1]).all() and (b["bau_topo"][1, 1] == c[0, 14]).all())
sys.exit(erros != 0)
