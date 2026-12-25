# STATUS — Fazenda Apocalíptica

**Marco atual:** V002 — Qualidade do ciclo (versão 0.2.0). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU, mouse/teclado/gamepad reais e dispositivos reais pendente.
Todas as versões anteriores seguem validadas (suíte completa roda a cada versão).

## Concluído em V002
### Adicionado
- Áudio: autoload `Sfx` (barramentos Master/SFX/Ambient, pool 2D e 3D, loops), 41 sons sintetizados por `tools/gen_audio.py` (passos em 3 superfícies, pulo, queda, coleta, UI, construção, cabo, golpe, dano, comer, lâmpada, gerador, criatura, morte, batimento, trovão, vento, dia, noite, chuva). Volumes Mestre/Efeitos/Ambiente em `Settings`.
- Arte: 13 texturas pixeladas por material (`tools/gen_art.py`): grama, estrada, reboco, celeiro, telhado, madeira, feno, tronco, folhas, pedra, metal, pele da criatura, terra. Cenas regeneradas.
- Tema (`tools/gen_theme.py` → `resources/ui/theme.tres`): painéis, botões, foco e sliders cor de ferrugem; barras de vitais com moldura e pulso crítico; mira muda ao focar um interativo; etiqueta de relógio e dicas estilizadas.
- Sensação do jogador: tempo de coiote e buffer de pulo, passos por distância, balanço de câmera (opção), FOV ampliado ao correr, som e sinal de aterrissagem.
- Destaque do interativo em foco (overlay aditivo).
- Dicas contextuais (`Tutorial`, 9 dicas únicas, salvas no save).
- Dificuldade (`Difficulty`: Fácil/Normal/Difícil) escalando fome, dano e quantidade de criaturas.
- Navegação por gamepad no inventário (foco inicial no primeiro espaço).

Resultado da suíte completa: `tests=142 checks=1036 failed=0`

Para abrir esta versão ou uma anterior: `tools/version.sh checkout VXXX` (ver `docs/VERSIONS.md`).
