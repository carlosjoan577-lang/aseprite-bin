# V011 — anotações do teste da V010 no Xbox 360
A V010 abriu e entrou no mundo no console (fotos de 29/12/2026). Falta o registro para medir a fluidez.

- [x] Sol e lua: usar `terrain/sun.png` e `terrain/moon.png` no pacote pessoal e somar o brilho ao céu. Hoje é desenho do projeto, opaco.
- [x] Nuvens: subir de 128 para 192.
- [x] X no jogo: segunda mão de verdade (hoje só vibra).
- [x] Cama no inventário: hoje é um desenho do projeto, de lado e plano. Deve ser a cama do Java em 3D, inclinada, com travesseiro, coberta e pés. Conferir também a cama no chão.
- [x] Armadura de couro no inventário: capacete, calça e botas saem com buracos. No Java cada ícone tem duas camadas, a base tingida e o contorno sem tinta; só a base foi para o pacote. Juntar as duas, ou completar se a segunda não existir nos arquivos.
- [x] Texturas do projeto que ainda aparecem no lugar das do Minecraft: carneiro cru e assado (os originais estão no `JavaVanilla`, o conversor não achou a célula), cama, concreto, sol e lua. Conferir item por item. Feito, menos o concreto: não há a textura original nos arquivos.
- [x] Comidas que faltam: maçã dourada e encantada, cenoura dourada, batata venenosa, beterraba e sopa, coelho cru, assado e ensopado, bacalhau e salmão crus e assados, peixe tropical, baiacu, alga seca, bagas doces e luminosas, fruta do coro, frasco de mel, ensopado suspeito, torta de abóbora e bolo.
- [x] Água: espalha sem fim e rápido demais (foto numa ladeira de savana). Em `jogo.rs`, `corre` vai para os quatro lados sempre e sem espera. Fazer como no Java: procurar a descida mais próxima em até 4 blocos e correr só para lá; um passo a cada 5 ticks; no máximo 7 blocos no plano. Secar ao tirar a fonte.
- [x] Altura da água: a fonte aparece como degrau, com parede escura. Causa achada em `malha.rs`, `liquido`: `(id + 1) / 2` dá 4 para a corrente (8) e 5 para a fonte (9), então as duas são tratadas como líquidos diferentes. O certo é `id / 2`. Vale também para a lava (10 e 11).
- [x] Lava, corrida: confirmado no console o mesmo degrau da fonte. Alcance de 3 blocos e um passo a cada 30 ticks.
- [x] Lava, cor: sai vermelha. A célula 237 do atlas `JavaVanilla` é vermelha (média 209,17,3) em vez da laranja do Java. A laranja está na célula 237 do atlas `HexxitClassic` (217,105,26; a captura de referência dele dá 211,94,20). Usar essa no pacote pessoal.
- [x] Água e lava animadas: o conversor só guarda o primeiro quadro.
- [x] Som.
- [x] Animais imortais no fogo e na lava, e o fogo desenhado neles.
- [x] Blocos, itens e receitas que faltavam.
- [x] Redstone como a do Java.
- [x] Calcita: era a célula 761 (topo do carvalho pálido); a certa é a 261.
- [x] Campo de visão pulava ao apertar o botão de correr.
- [x] Arco e flecha: quadros, pose, aproximação, flecha em 3D.

Tudo conferido em testes e no Xenia. Falta o console.
