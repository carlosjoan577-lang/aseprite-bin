# V015: FNaF Universe (Dev Build 22, Forge 1.12.2)

O mod vem do JAR do jogador. `tools/pacote_fnaf.py fnaf.jar bookworm.jar ultra360_fnaf.bin` avalia o bytecode das classes de registro, modelos e animações e grava `ultra360_fnaf.bin` e `ultra360_fnaf_sons.bin`. Os dois ficam ao lado do XEX e fora do repositório.

**É conversão antecipada, não execução geral.** O conteúdo sai do bytecode do mod; as regras de comportamento foram lidas no código dele e escritas no motor (`jogo/src/fnaf.rs`, `ia.rs`, `bichos.rs`). A UMR ainda não executa os eventos do Forge. Outro mod 1.12.2 precisa do próprio trabalho.

## Mudou na V015: câmeras de segurança
**Esta função não existe no mod.** No Dev Build 22 o tablet é um item comum, sem classe própria com código, e o clique na câmera só chama a classe-mãe. O que existe são os modelos e três figuras de estática que nada usa. O comportamento foi escrito para este projeto (`jogo/src/vigia.rs`):
- LT com o Security Tablet na mão abre a câmera mais próxima; LT numa Security Camera abre aquela.
- LB e RB trocam de câmera, B guarda. A imagem gira devagar e o próprio jogador aparece nela.
- Estática do mod ao trocar. Câmera retirada ou fora dos chunks carregados: "SEM SINAL".
- O mundo não para enquanto se olha, e levar dano fecha o tablet.

## Mudou na V014
- Móveis largos têm caixa de mirar e de bater do tamanho da malha, inclusive fora da célula. Pirate's Cove é oca: dá para entrar.
- Foxy Head Light, Puppet Mask e outros não ficam mais afastados do lugar. Causa: a propriedade de direção do bloco era comparada por identidade e o modelo saía com o giro errado.
- As abas do mod ficam sempre à vista, do lado esquerdo da janela do criativo; BACK pula para elas.

## Funciona
- 53 criaturas com modelo, animação, pele, ovo e sons próprios. Bookworm entra só com o que o FNaF usa.
- De dia os hostis ficam imóveis. À noite caçam até 70 blocos; o golpe tira 50 e não muda com a dificuldade. No pacífico somem.
- Tormented Foxy agarra o jogador a menos de 3 blocos, com o grito; no mod ele também não tira vida.
- Animatrônicos baixos e em duto andam agachados, com velocidade reduzida.
- 43 blocos com modelo, giro, colisão, luz e dureza; 2 cadeiras em que se senta (agachar levanta); 2 itens; receitas; 4 abas no criativo.
- 42 eventos de som, 120 gravações.
- Aba Mods: desligado por padrão. Ligar o FNaF liga o Bookworm; desligar o Bookworm desliga os dois. Sem o arquivo, a linha avisa e não liga.
- Com o mod desligado, blocos e criaturas dele somem da tela mas continuam no mundo salvo.

## Limites
- Freddy de Peças e Serviços e Endo 01 têm as pernas abaixo do piso: o modelo do mod é assim, feito para sentar na beira de um bloco.
- Só as duas cadeiras têm função no Dev Build 22. Os outros 41 blocos sobrescrevem o clique, mas o código deles só chama a classe-mãe.
- O segundo item do mod não tem função, como no original. A tela de morte do mod (`GuiDeath`) é vazia e não foi convertida.
- No mod, as animações de Ryan, Withered Freddy e Unwithered Chica estão vazias; aqui também.
- `wall_wire.png` veio estragado no JAR; o fio sai na cor preta.
- Exige `ultra360_mobs.bin`.
- Sons não foram ouvidos: o Xenia de teste roda mudo.
