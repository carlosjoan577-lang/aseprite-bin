# V017 — sobrevivência como no Java: vida, combate, clima, orbes, sono e fornalhas
XEX: `out/ultra360_v017.xex`, SHA-256 em `out/SHA256SUMS`. **Pacotes novos:** texturas (assinatura mudou; o da V016 não serve), sons (chuva e trovão) e `ultra360_nomes.txt`. Os outros são os da V016.

## O que mudou
- **Vida e fome:** 33 efeitos com nível, tempo e ícone; veneno e decomposição mudam os corações; maçã dourada, leite, mel, peixe podre e o resto da comida dão os efeitos do Java; armadura com dureza e firmeza.
- **Combate:** carga do golpe, golpe em área, crítico, Força e Fraqueza, e só a diferença de dano enquanto a vítima pisca.
- **Corpo:** nadar deitado com a braçada, rastejar em vão baixo, correnteza, magma, fogueira, sufocamento, queda sobre feno, cama e estalagmite.
- **Clima:** chuva, neve por bioma e altura, trovoada com raios, clarão, som, céu e neblina próprios.
- **Experiência** em orbes que se juntam e vão até o jogador.
- **Sono:** hora certa, monstros por perto, corpo deitado, tela que escurece, manhã seguinte e fim da chuva; fantasmas depois de três dias acordado.
- **Fornalha, alto-forno e defumador** com o filtro e a velocidade de cada um.
- **Nascimento:** limite de monstros como no Java; reprodução dá experiência.
- **Nomes oficiais em português**, lidos do arquivo de idioma do jogador por `tools/pacote_nomes.py`. Sem o pacote, valem os nomes próprios.

## Mundos antigos
O salvo ganhou linhas novas (clima, sono, efeitos, orbes); as que faltam assumem o padrão. Guarde cópia: voltar à V016 depois de salvar aqui não foi testado.

## Limitações
- Ainda faltam escudo, encantamentos e dados extras por item, vida nos oceanos, barcos, chat, comandos, estruturas, Nether e Fim. A lista está em `docs/ANALISE_FIDELIDADE.md`.
- Os sons novos não foram ouvidos: aqui não há saída de som.
- O custo da chuva e da neve no console não foi medido.
- Uma linha tracejada fina pode aparecer na água distante em certos ângulos.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XEX_BOOT_TESTED, XENIA_TESTED (14 de 14), REGRESSION_PASSED. Console e X360 Mobile: NÃO TESTADO. Números em `results/`.
