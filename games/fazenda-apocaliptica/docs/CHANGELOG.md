# Changelog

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
