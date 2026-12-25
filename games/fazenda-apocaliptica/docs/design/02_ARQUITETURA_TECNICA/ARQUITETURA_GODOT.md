# ARQUITETURA TÉCNICA — GODOT

## 1. Premissas
Godot 4.x, fixar a versão estável realmente instalada. GDScript como linguagem principal; C# ou GDExtension somente quando houver justificativa medida. Não assumir APIs: consultar documentação correspondente à versão real.

## 2. Camadas
- **Presentation:** cenas, UI, câmera, animações, áudio, VFX.
- **Gameplay:** jogador, interação, agricultura, construção, inventário, veículos, combate.
- **Simulation:** relógio, clima, eletricidade, economia, mundo e IA.
- **Services:** persistência, rede, configurações, localização e adaptadores de plataforma.

## 3. Estrutura sugerida
```text
project.godot
addons/
assets/{models,textures,materials,audio,animations,fonts}/
scenes/{bootstrap,player,world,buildings,farming,vehicles,creatures,ui}/
scripts/{core,player,interaction,inventory,farming,building,electricity,lighting,survival,combat,vehicles,weather,economy,world,multiplayer,persistence}/
resources/{items,recipes,crops,characters,buildings,creatures,vehicles}/
shaders/{environment,water,vegetation,materials,effects}/
tests/{unit,integration,multiplayer}/
docs/
```

## 4. Cenas principais
- Bootstrap/Main: inicialização e carregamento.
- Player: CharacterBody3D, colisão, câmera, ponto de interação, equipamento e áudio.
- World: regiões, iluminação, clima e pontos de interesse.
- UI: HUD, inventário, pausa e configurações.
Manter cenas pequenas e reutilizáveis.

## 5. Dados
Usar Resources ou formatos de dados apropriados para itens, receitas, culturas, construções, criaturas e veículos. IDs estáveis e validação na carga. Não acoplar dados de gameplay à hierarquia visual da cena.

## 6. Eventos e dependências
Usar sinais/eventos para comunicação desacoplada. Evitar singletons globais excessivos. Autoloads apenas para serviços realmente globais, como Session/Save/Settings/Time, e documentar seu ciclo de vida.

## 7. Mundo e streaming
Dividir mapa em regiões/células. Carregar por proximidade e relevância dos jogadores. Não descarregar região ainda necessária por outro jogador. Persistir alterações por ID de região/entidade. Usar LOD, MultiMesh e colisões simplificadas conforme necessidade.

## 8. Física e simulação
Física em passos apropriados. Agricultura, energia e economia usam ticks simulados, não cálculos completos a cada frame. IA atualiza por relevância/distância. Evitar acumular grandes deltas após pausa ou retorno de suspensão.

## 9. Renderização
PC: selecionar renderer após teste na máquina disponível. Android: avaliar Mobile renderer e perfil de qualidade específico. Xbox 360: Godot 4 não oferece exportação oficial convencional; exigir prova técnica independente antes de prometer suporte. Manter lógica de gameplay desacoplada do renderer.

## 10. Rede futura
Avaliar MultiplayerPeer, ENetMultiplayerPeer, MultiplayerSynchronizer e RPC na versão instalada. Servidor/host autoritativo para operações importantes. Não confiar em clientes. Projetar IDs e serviços para permitir rede sem reescrever todo o jogo.

## 11. Persistência
Formato versionado, IDs estáveis, gravação segura, backup e validação. Separar world state, players, buildings, farming, economy e settings. Fazer testes de round-trip e recuperação.

## 12. Segurança e integridade
Validar entradas de save e rede, evitar caminhos arbitrários, limitar tamanhos de dados, validar propriedade/autoridade e impedir duplicação de itens por repetição de requisições.

## 13. Performance
Perfil por plataforma. Instancing de vegetação, LOD, oclusão quando aplicável, limite de luzes/sombras, IA por relevância, streaming e sincronização seletiva. Medir antes de otimizar às cegas.

## 14. Decisões técnicas
Toda decisão relevante deve ser registrada em `docs/DECISIONS.md`: contexto, alternativas, escolha, consequência e data. Mudanças de arquitetura devem ser incrementais e justificadas.
