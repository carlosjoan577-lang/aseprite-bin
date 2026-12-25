# Changelog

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
