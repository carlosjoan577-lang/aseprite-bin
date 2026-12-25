# Changelog

## 0.6.0 — V006 Regiões (2026-12-25)
### Adicionado
- Mapa ampliado com 3 regiões novas em cenas próprias (`scenes/regions/`): Vila Abandonada (leste, casas, igreja, praça), Depósito Industrial (oeste, armazém, silo, contêineres) e Pântano (norte, barraco, cais, árvores mortas). Cada uma tem 9 a 16 itens, bilhetes de história e 3 pontos de interesse.
- `RegionManager`: carrega e descarrega regiões por distância (histerese 130/170 m), detecta a região atual, descobre pontos de interesse a 18 m e lembra os itens pegos mesmo com a região descarregada. Estado salvo no save (`regions`), validado contra ids malformados e `..`.
- `RegionDef`/`RegionBook` (dados) e `resources/world/regions.tres`.
- HUD de navegação (`NavHud`): bússola com pontos descobertos, faixa com o nome da região ao entrar, aviso de descoberta e mapa em tela cheia (M) que mostra regiões só depois de visitadas.
- `Compass` (matemática pura), ação `map` (M / Back), dica de tutorial do mapa.
- Gerador `tools/gen_regions.py` e `tools/worldkit.py` (blocos reutilizáveis para gerar cenas).
- Testes: 8 de integração (dados, streaming, entrada/descoberta, persistência dos itens, saves inválidos, mapa, faixa).

Testes: `tests=190 checks=1534 failed=0`

## 0.5.0 — V005 Energia (2026-12-25)
### Adicionado
- Bateria (`Battery`): carrega com o excedente (eficiência 85%), descarrega no déficit, soma sua potência à oferta antes de contar sobrecarga, LED indica a carga. A energia armazenada vive no `PowerGrid` (fonte única), com `step(dt)` que avisa quando esvazia/enche.
- Disjuntor (`CircuitBreaker`): desarma sozinho quando a rede sobrecarrega e fica aberto até o jogador rearmar (E); liga/desliga manual.
- Refletor (60 W, raio repelente de 14 m para criaturas, mais luz); `Lamp.light_radius` entra na regra de luz das criaturas.
- Painel de energia (`PowerPanel` + `PowerPanelMenu` + `PowerReport`): oferta, demanda, geradores (combustível, integridade), baterias (carga e fluxo), disjuntores.
- Falha de gerador: abaixo de 50% de integridade a potência cai (até 25%); a rede recalcula ao receber dano.
- 4 novas peças (bateria, disjuntor, refletor, painel); `PowerGrid` ganhou `component`, `set_battery`, `step` e fluxo por nó; carga da bateria salva e validada.
- Testes: 5 unitários de rede com bateria e 8 de integração (carga, descarga até esvaziar, desarme e rearme, relatório e painel, gerador avariado, refletor, persistência).

Testes: `tests=182 checks=1401 failed=0`

## 0.4.0 — V004 Construção (2026-12-25)
### Adicionado
- 7 novas peças em dados: parede com porta, parede com janela, telhado, escada, cerca, baú construído (conteúdo salvo com a estrutura) e bancada; geometria composta com colisão fiel (a porta e a janela realmente têm abertura; a escada é subida pelo jogador).
- Encaixe: pisos e telhados alinham à célula 2x2 do vizinho; paredes, portas, janelas e cercas encaixam nas bordas dos pisos (`BuildSnap`, lógica pura testada sem física).
- Durabilidade por peça, ferramenta Reparar (tábua cura 40%, kit de reparo cura tudo), destruição ao chegar a zero, vida salva e validada no save.
- Criaturas atacam a construção que bloqueia o caminho até o jogador (dano 1,5x), então paredes importam.
- Bancada: estação de fabricação `workbench`; receita Kit de reparo só nela. O menu de inventário reconhece a estação por proximidade.
- Seleção de ferramenta por id (`select_named`); dica contextual de reparo.
- Teste de escala: 300 estruturas criadas, atualizadas e serializadas dentro de limites de tempo.
### Alterado
- O executor de testes agora detecta e remove mundos vazados entre testes (um teste que aborta por erro de script contaminava o seguinte). Isso revelou um teste da V002 que nunca executava suas verificações (corrigido).

Testes: `tests=169 checks=1286 failed=0`

## 0.3.0 — V003 Agricultura (2026-12-25)
### Adicionado
- 4 culturas em dados (`CropBook`): milho, batata, tomate e trigo, com tempos, consumo de água, uso de nutrientes e prazo de murcha. Canteiros escolhem a cultura pela semente carregada.
- Nutrientes do solo (0..1): ritmo de crescimento de 0,5x a 1,15x, colheita gasta, pousio regenera, adubo (fabricado de milho) restaura +0,5; prompt "Adubar solo" quando o solo está fraco.
- Água: regador com 6 cargas (`Player.water`, barra "Água" no HUD), poço (`WaterSource`) enche; regador vazio bloqueia a rega.
- Murcha: seca prolongada mata a planta; a enxada limpa; planta madura não murcha; regar zera o contador.
- Baú de armazenamento (`StorageChest` + `StorageMenu`): transferência de pilhas, pausa o jogo, persistente. Um baú no celeiro.
- Calendário (`Calendar`): dia da semana, semana/mês/ano; HUD mostra o dia da semana.
- Novos itens e receitas: batata assada, pão, salada, adubo; sementes e adubo espalhados; jardim com 9 canteiros.
- Save: água, baús, estado v2 do canteiro (cultura, nutrientes, seca), compatível com v1; dicas novas (poço, solo).
### Alterado
- `FarmPlot` ganhou o estado `WITHERED`; o canteiro não tem mais cultura fixa na cena. HUD passa a ligar-se ao jogador do próprio `Main`.

Testes: `tests=157 checks=1160 failed=0`

## 0.2.0 — V002 Qualidade do ciclo (2026-12-25)
### Adicionado
- Áudio: autoload `Sfx` (barramentos Master/SFX/Ambient, pool 2D e 3D, loops), 41 sons sintetizados por `tools/gen_audio.py` (passos em 3 superfícies, pulo, queda, coleta, UI, construção, cabo, golpe, dano, comer, lâmpada, gerador, criatura, morte, batimento, trovão, vento, dia, noite, chuva). Volumes Mestre/Efeitos/Ambiente em `Settings`.
- Arte: 13 texturas pixeladas por material (`tools/gen_art.py`): grama, estrada, reboco, celeiro, telhado, madeira, feno, tronco, folhas, pedra, metal, pele da criatura, terra. Cenas regeneradas.
- Tema (`tools/gen_theme.py` → `resources/ui/theme.tres`): painéis, botões, foco e sliders cor de ferrugem; barras de vitais com moldura e pulso crítico; mira muda ao focar um interativo; etiqueta de relógio e dicas estilizadas.
- Sensação do jogador: tempo de coiote e buffer de pulo, passos por distância, balanço de câmera (opção), FOV ampliado ao correr, som e sinal de aterrissagem.
- Destaque do interativo em foco (overlay aditivo).
- Dicas contextuais (`Tutorial`, 9 dicas únicas, salvas no save).
- Dificuldade (`Difficulty`: Fácil/Normal/Difícil) escalando fome, dano e quantidade de criaturas.
- Navegação por gamepad no inventário (foco inicial no primeiro espaço).

Testes: `tests=142 checks=1036 failed=0`

## 0.1.6 — V001.6 Persistência (2026-12-25)
### Adicionado
- Save/load completo (`SaveFile`, `GameState`): jogador, inventário, vitais, relógio, canteiros, coletáveis, portas, construções e rede, evento noturno e criaturas. Checksum SHA-256, escrita atômica, backup automático e fallback.
- F5 salva, F9 carrega (slot `slot1`); autosave (`auto`) no amanhecer; mensagens no HUD.
- Tela de título (Continuar com dia/hora do save, Novo jogo, Configurações, Sair) e pausa com Salvar, Carregar e Voltar ao título; `SettingsPanel` compartilhado.
- Testes: 132 testes / 923 verificações (13 novos): formato e corrupção do arquivo, roundtrip completo pelo disco, 28 saves inválidos recusados sem efeito, fluxo do título, 25 loads seguidos sem vazar nós, 5 dias simulados.
- Vídeo de persistência pelo robô (`playthrough.gd -- persist`).
### Alterado
- Coletáveis coletados ficam ocultos na árvore (antes eram liberados). Cena principal passou a ser `start.tscn`.

## 0.1.4 — V001.4 Construção e energia (2026-12-25)
### Adicionado
- Modo construção (B): ferramentas Peças / Cabo / Remover, prévia verde ou vermelha com o motivo, grade de 0,5 m, rotação, empilhar sobre peças, área elegível da fazenda (`BuildZone`).
- 5 peças em dados: Plataforma e Parede de tábuas, Gerador, Poste de lâmpada, Interruptor. Custos em materiais, reembolso na remoção.
- Energia: `PowerGrid` (lógica pura), `Generator` (combustível, abastecer com galão), `Lamp`, `PowerSwitch`, cabos com custo, comprimento máximo e sem laços, sobrecarga com desarme.
- Item Galão de combustível (3 no celeiro) e mais lenha e sucata espalhadas pelo mapa.
- `BuildManager.serialize/restore` validados (pronto para a V001.6).
- Ações: B construir, F/Q (roda do mouse) trocar ferramenta, R girar, botão esquerdo confirmar, direito cancelar; gamepad equivalente.
- Testes: 95 testes / 615 verificações (24 novos: rede elétrica, validação de colocação, remoção, cabos, combustível, sobrecarga, salvamento, modo construção por input real), tour visual `tour_build.gd`.
### Alterado
- `InteractResult` ganhou `payload`; `PowerGrid` limita 6 cabos por ponto; `ItemDef` ganhou `fuel_liters`.

## 0.1.3 — V001.3 Sobrevivência (2026-12-25)
### Adicionado
- Inventário por espaços (`Inventory`, `ItemDef` ampliado com categoria, pilha, peso e efeitos de uso, `ItemStack`), menu de inventário (Tab / botão Y): mover, juntar, trocar, dividir, usar.
- Fabricação atômica por receitas em dados (`RecipeDef`, `RecipeBook`, `Crafting`): Tábua e Milho assado.
- Sinais vitais (`PlayerVitals`, `VitalsConfig`): saúde, fôlego e fome, com HUD (barras e avisos), sprint e pulo que gastam fôlego, dano por fome, regeneração, morte e retorno provisório.
- `GameClock` (tempo simulado) como autoload.
- Agricultura: `CropDef` (milho), `FarmPlot` (preparar, plantar, regar, crescer, colher), horta de 4 canteiros na fazenda.
- Novos itens no mundo: 3 latas de conserva na casa, 3 pacotes de sementes, enxada e regador no celeiro.
- Testes: 71 testes / 405 verificações (34 novos: inventário, fabricação, vitais, canteiro, fluxo completo pela UI e pelo mundo), tour visual `tour_survival.gd`.
### Alterado
- `Collectible` aceita coleta parcial e recusa com inventário cheio; `Player.receive_item` devolve quantas unidades coube; `ItemDef` foi movido para `scripts/inventory/`.

## 0.1.2 — V001.2 Mundo e interação (2026-12-25)
### Adicionado
- Contrato de interação (`Interactable`, `InteractResult`), `PlayerInteractor` (raio da câmera), ação `interact` (E / botão X) e prompt/aviso no HUD.
- Objetos: `Door` (articulada, bloqueia o jogador, tranca, não fecha em cima do jogador), `Collectible` (+`ItemDef`, 3 itens: lenha, pedra, sucata), `Inspectable`.
- Degraus automáticos no jogador (`step_height` em `PlayerConfig`).
- Mundo greybox `farm.tscn` (agora a cena principal): estrada, casa com degrau de varanda, janela, porta da frente e porta dos fundos trancada, celeiro com portão duplo, 110 árvores, 15 coletáveis, caixa de correio, placa, bilhete na mesa, postes de luz.
- Testes: 37 testes / 202 verificações (15 novos de interação e degraus), tour visual `tour_farm.gd`.
### Alterado
- `main.tscn` carrega `farm.tscn`; testes de movimento da V001.1 passam a carregar `test_area.tscn` explicitamente, que ganhou escada de 6 degraus.

## 0.1.1 — V001.1 Fundação (2026-12-25)
### Adicionado
- Projeto Godot 4.4.1 (Compatibility), estrutura de pastas da arquitetura, cena de bootstrap `scenes/bootstrap/main.tscn`.
- Jogador em primeira pessoa (`CharacterBody3D`): movimento com aceleração/desaceleração, corrida (só para frente), pulo, gravidade, controle aéreo reduzido, olhar por mouse e analógico direito, limite de pitch, respawn ao cair do mundo.
- `PlayerConfig` (Resource) com os valores de ajuste; `Settings` (autoload) com sensibilidade, FOV, inverter Y e gamepad, salvos em `user://settings.cfg` com validação e versão.
- Cena de teste greybox: chão, parede, caixas, plataforma de 0,9 m, rampa de 25°, ladeira de 55° (não escalável), postes com luz, sol e céu de entardecer.
- HUD mínimo (mira, dicas, debug F3) e menu de pausa com configurações.
- Testes: 22 testes / 94 verificações (unidade e integração headless) e tour visual com Movie Maker.
- Documentação: ENVIRONMENT, DECISIONS, PLATFORMS, ASSETS, ROADMAP, STATUS, README; pacote de design copiado para `docs/design/`.
### Conhecido
Ver `docs/STATUS.md`.
