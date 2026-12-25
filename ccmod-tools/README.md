# ccmod-tools — ConsoleCraft (Xbox 360) mod compatibility work

Ferramentas e notas para estender o build ConsoleCraft (Minecraft Xbox 360 + CCJvm) com mods Java 1.12.x.
Nada aqui foi testado no jogo; só análise estática do build recebido.

## Ferramentas (tools/)
- `unxex.py <in.xex> <out.pe>` — decifra (chave devkit) e descompacta (basic) o XEX para PE em layout de memória (offset = VA - 0x82000000).
- `repack_pdb.py <in.pdb> <out.pdb>` — reempacota o PDB MSF de blocos 1024 B em 4096 B para o `llvm-pdbutil` abrir.
- `dis.py <VA> [bytes]` — desmonta PPC32 (llvm-mc) com `bl` resolvido por nomes do `.map`. Variável `CCWORK` aponta para a pasta de trabalho (espera `pdb/Minecraft.Client.pe`, `pdb/funcsizes.json`, `extract/X360_Release/Minecraft.Client.map`).
- `cpscan.py <dir> <out.json>` — varre `.class` de um mod e lista as classes/membros externos que ele usa.

## Achados-chave (ver docs/)
1. O `.xex` embute um **jar Java 8 de 1.033.072 bytes** (975 classes) em 6 partes (`g_ccjvmRuntimePart1..6`, tamanho em `g_ccjvmRuntimeJarSize`), com a camada Forge 1.16.5 (`ccjvm/forge/*`, `net/minecraft/*`, `net/minecraftforge/*`) e uma mini biblioteca `java/*`.
   A camada de compatibilidade 1.12.x pode ser escrita em Java e empacotada junto do mod convertido, sem patch PowerPC.
2. Menu principal: `CScene_Main::javaBuild` (0x82f0f518) usa visuais XUI nomeados (`btn_%ls_n/h`) e a tabela de botões em 0x829649b0 (6 entradas de 24 B: nome, x, y, w, h, id).
3. Layouts de modelo no runtime: `ccforge::ModelBox` (56 B), `ModelPartInfo` (60 B), `EntityModelInfo` (384 B).
