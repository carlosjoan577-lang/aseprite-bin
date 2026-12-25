# Decisões técnicas

Formato: contexto, alternativas, escolha, consequência. Datas em 2026-12-25 salvo indicação.

## D-001 — Godot 4.4.1-stable fixada
- Contexto: o GDD exige versão estável exata fixada após inspecionar o ambiente.
- Alternativas: versões mais novas, não disponíveis/validadas aqui.
- Escolha: 4.4.1-stable (build oficial), registrada em `project.godot` (`config/features`) e `docs/ENVIRONMENT.md`.
- Consequência: mudar de versão exige revalidar importação e testes e registrar nova decisão.

## D-002 — Renderer `gl_compatibility` por enquanto
- Contexto: só existe renderização OpenGL por software neste ambiente; Android (V026) pede perfil leve; a estética (PS1 modernizada) não exige Forward+.
- Alternativas: Forward+ (PC), Mobile (Vulkan). Não testáveis aqui.
- Escolha: Compatibility em PC e Mobile. Gameplay desacoplado do renderer, como pede a arquitetura.
- Consequência: reavaliar em V025 (perfil PC) com GPU real; sombras/efeitos avançados podem exigir mudar.

## D-003 — Local do projeto: `games/fazenda-apocaliptica/`
- Contexto: o repositório já organiza projetos em `games/<nome>/`.
- Escolha: seguir a convenção do repositório. A documentação-fonte do pacote fica em `docs/design/` (cópia do "Pacote Mestre/Bíblia").
- Consequência: o roadmap original (`docs/design/03_ROADMAP_COMPLETO`) permanece intacto; o estado vivo está em `docs/ROADMAP.md`.

## D-004 — Testes sem framework externo
- Contexto: GUT/GdUnit não estão instalados e a regra pede verificar origem antes de instalar dependências.
- Escolha: runner próprio mínimo (`tests/run_tests.gd`, `tests/test_suite.gd`), headless, exit code 0/1.
- Consequência: sem relatórios elaborados ou mocks. Migrar para GdUnit4 é viável se a suíte crescer (nova decisão, com verificação da origem).

## D-005 — Valores de gameplay em Resource
- `PlayerConfig` (`resources/characters/player_default.tres`) guarda velocidade, aceleração, pulo, altura dos olhos, limite de pitch e limite de queda. Valores atuais são provisórios e serão balanceados em playtest.

## D-006 — Input registrado em código
- Contexto: remapeamento é desejável (spec §1) e editar `project.godot` à mão para eventos é frágil.
- Escolha: `InputSetup.register_defaults()` (tabela de ações) chamado pelo autoload `Settings`. Teclas por `physical_keycode` (independe de layout).
- Consequência: ações não aparecem no editor do Godot. O remapeamento (V022) pode sobrescrever entradas individuais e persisti-las.

## D-007 — Autoload único: `Settings`
- Preferências validadas (limites, NaN/INF rejeitados) e salvas em `user://settings.cfg`, arquivo versionado (`FILE_VERSION = 1`); arquivo ausente, corrompido ou de versão desconhecida volta aos padrões. Ciclo de vida: carrega em `_ready`, salva a cada alteração aceita.

## D-008 — Interpolação de física adiada
- Física a 60 Hz sem interpolação. Ativar `physics_interpolation` exigiria tratar a rotação da cabeça/yaw fora do tick de física. Reavaliar quando houver veículos/animações (V013) ou se o jitter aparecer em hardware real.

## D-009 — Sem step-up automático
- `CharacterBody3D` do Godot não sobe degraus. Degraus altos bloqueiam. A área de teste só tem rampa (25°) e plataforma saltável. Degraus/escadas serão tratados em V001.2 (casa/celeiro), com solução e testes próprios.

## D-010 — Textos de UI em pt-BR via `tr()`
- Strings passam por `tr()` desde já (sem tabela de tradução). Localização completa fica para V022.

## D-011 — Contradições encontradas na documentação (registradas conforme regra 6 do prompt mestre)
1. Os dois ZIPs ("Pacote Inicial Oficial" e "Bíblia Completa") têm design/arquitetura/roadmap idênticos; só `LEIA-ME.md` e `PROMPT_MESTRE_CLAUDE.md` diferem (o primeiro diz "primeiro envio", o segundo "pacote mestre"). Nada conflitante nas regras; usado o pacote "Bíblia/Mestre" como fonte, com o prompt do Inicial lido também.
2. A prancha visual traz um texto embutido pedindo para implementar "TODO o jogo" como "protótipo jogável completo", e cita "GDD 0.3". O GDD tem versão 1.0 e o roadmap manda implementar por marcos. **Seguido: GDD e roadmap.** A prancha também diz "construção livre em qualquer região" e "combate com armas e ferramentas"; o GDD limita construção a áreas elegíveis e `SISTEMAS_E_REGRAS` fala em ferramentas de sobrevivência. Valem GDD/Sistemas; o item será revisitado em V001.4/V001.5, com confirmação se necessário.
3. A prancha mostra 4 personagens nomeados (Mateus, Ana, Rafael, Carla) que o GDD não define. Tratados como conceito, não como requisito.

## D-012 — Contrato de interação (V001.2)
- Contexto: SISTEMAS_E_REGRAS §2 pede elegibilidade, texto de ação e execução padronizados.
- Escolha: `Interactable` (base) com `get_prompt`, `get_block_reason`, `interact`; resultado em `InteractResult`. Distância e estado são validados dentro do objeto no momento da execução, nunca só pelo raio. O jogador usa `PlayerInteractor` (RayCast3D da câmera, só camada 3 "interactable"). Subclasses atuais: `Door`, `Collectible`, `Inspectable`.
- Consequência: novos objetos (cama, gerador, plantação) só sobrescrevem `_state_block_reason` e `_perform`. Todo interagível tem `object_id` único (testado), base para a persistência da V001.6.

## D-013 — Degraus automáticos (resolve D-009)
- Escolha: `Player._try_step_up`: se o movimento horizontal do tick é bloqueado por face baixa, o corpo sobe `step_height` (0,4 m, em `PlayerConfig`), avança uma sonda de 0,12 m para passar da quina do degrau, e desce até o piso. Rampas caminháveis (normal.y > 0,75) e paredes (continuam bloqueadas após subir) não disparam.
- Limitação: a sonda causa um avanço único de até ~12 cm ao subir um degrau; sem suavização de câmera ainda.

## D-014 — Porta: folha física + volume de interação
- A folha é `AnimatableBody3D` (camadas 1+3) animada por Tween em processo de física; um `StaticBody3D` fino só na camada 3 cobre o vão, para a porta continuar mirável quando aberta (folha de lado para o jogador). A porta recusa fechar com o jogador no vão e aceita `locked`.

## D-015 — Mundo da V001.2 é greybox gerado por script
- `tools/gen_farm.py` (+ `tools/tscn.py`) gera `scenes/world/farm.tscn`: terreno plano 220x220, estrada, casa, celeiro, 110 árvores (semente fixa), coletáveis e marcadores de teste. Placeholder, sem arte final. O terreno plano é uma decisão provisória; relevo (heightmap) fica para quando houver conteúdo que o peça.
- Árvores são nós individuais (≈330 nós no total); trocar por MultiMesh/instanciamento é tarefa de otimização (V025).

## D-016 — Inventário por espaços (V001.3)
- `Inventory` (RefCounted): N espaços (20, em `PlayerConfig.inventory_slots`), pilha por item (`ItemDef.stack_size`). `add` devolve a sobra; `remove` é tudo-ou-nada; `move` junta/troca; `split`. Probes "e se" (`simulate`, `can_add_all`, `Crafting.block_reason`) restauram o estado sem emitir `changed` (uma versão inicial emitia e a UI entrou em recursão infinita; há teste cobrindo o fluxo pela UI).
- Peso é dado no item (`weight`), mas **não é limite** ainda. A capacidade é só por espaços. Não há registro id->ItemDef: será necessário na V001.6 (save).
- A UI de inventário **pausa o jogo** (um jogador). Rever na V016 (multiplayer).
- Itens não podem ser descartados pela UI (evita perder itens essenciais por clique errado). Soltar no mundo fica para depois.

## D-017 — Tempo simulado: autoload `GameClock`
- Segundo autoload (D-007 previa só `Settings`). Emite `ticked(sim_delta)`; fome, saúde e plantações integram por `sim_delta`, nunca por quadro; ticks longos são divididos em passos de no máximo 1 s (resultado igual a muitos ticks pequenos, testado). `advance()` permite testes e a recuperação de tempo ao carregar um save (V001.6). Pausa junto com a árvore. `time_scale` = 1 por enquanto; dia/noite virá na V001.5.

## D-018 — Sinais vitais
- `PlayerVitals` + `VitalsConfig` (dados). Fome e saúde em tempo simulado; fôlego em tempo real (segue as ações). Sprint e pulo gastam fôlego; ao zerar, o jogador fica "sem fôlego" e só volta a correr acima de 25%. Fome zerada causa dano contínuo; saúde regenera com fome >= 50%. Comer com tudo cheio é recusado e o item é mantido.
- Morte (provisória, até a V001.5 definir ameaças): acorda na entrada da fazenda com 50% de saúde e fome, mantendo o inventário.
- Todos os números são placeholders de balanceamento (V002).

## D-019 — Agricultura mínima
- `CropDef` (dados) + `FarmPlot` (interagível). Fluxo: preparar solo (enxada) -> plantar (semente) -> regar (regador) -> crescer só enquanto úmido -> colher (3 milhos + 1 semente). Simplificações declaradas: regador sempre cheio (sem fonte de água), sem nutrientes, sem murchar. Estado serializável (`to_dict/from_dict`, validado) para a V001.6.

## D-020 — Receitas como dados
- `RecipeDef`/`RecipeBook` em .tres; `Crafting.craft` é atômico (reverte se as saídas não couberem) e já aceita `station` (bancadas na V001.4). Receitas atuais: Tábua, Milho assado.

## D-021 — Colocação: regras no `BuildManager`, não no controle
- Fluxo da spec §7: peça -> prévia -> validar -> materiais -> confirmar -> instanciar. `BuildManager.place` valida tudo (alcance 6 m, área elegível `BuildZone` na camada 6, colisão por consulta de caixa nas camadas mundo/jogador/construção, materiais), na ordem em que a mensagem é mais útil, e devolve o motivo exato. `BuildController` só mira (raio da câmera, grade de 0,5 m, rotação de 90°), mostra a prévia verde/vermelha e repassa. Qualquer outro chamador (teste, futuro servidor) tem as mesmas regras.
- Peças podem ser empilhadas sobre peças (camada 5 "buildable"). Não há encaixe magnético ainda; só grade e rotação.
- Remover devolve 100% do custo (e dos cabos ligados); recusa se o inventário não comportar o reembolso. Combustível no tanque do gerador removido é perdido.

## D-022 — Energia: lógica pura separada da apresentação
- `PowerGrid` (RefCounted, sem nós): fonte, consumidor, interruptor. Redes = partes conexas; interruptor aberto é beco sem saída. Produção = fontes ligadas; demanda = consumidores ativos. Demanda > produção = **sobrecarga**: a proteção desarma e ninguém na parte recebe energia (regra simples e legível; disjuntor reativável e consumo parcial ficam para a V005). Laços são recusados na ligação; no máximo 6 cabos por ponto.
- Dispositivos (`Generator`, `Lamp`, `PowerSwitch`) só apresentam o veredito (`apply_power`). Lâmpada sem energia apaga (testado). O `BuildManager` reavalia a rede a cada mudança (construir, remover, cabo, ligar/desligar, falta de combustível).
- Ids de estrutura são nomes de nó (`build_0001`): o Godot reescreve caracteres inválidos em nomes (`.` virava `_` e quebrou o mapeamento id->nó numa versão inicial).

## D-023 — Combustível e gerador
- 100 W de saída; queima 0,004 L/s + 0,0002 L/s por W de carga, em tempo simulado, exato para ticks longos (ao esvaziar no meio do tick, só queima até zerar). Tanque de 20 L; galão de 10 L só é aceito se couber inteiro (nada se desperdiça). Duas interações separadas no gerador (ligar/desligar e abastecer) como filhos `DeviceInteractable`.

## D-024 — Salvamento já previsto
- `BuildManager.serialize()/restore()` (versão 1) valida versão, ids únicos, peças do catálogo, números finitos e a topologia (sem laços); falha deixa o mundo intacto. Estado dos dispositivos (`fuel`, `running`, `closed`) vai junto. Ainda não ligado a nenhum arquivo de save (V001.6).
- O catálogo é carregado com `load()` em `_ready` e não `preload`: catálogo -> cenas das peças -> scripts que citam `BuildManager` formaria um ciclo de carga (aconteceu).

## D-025 — Ciclo dia/noite por tempo simulado
- `DayClock` (puro) converte tempo simulado em hora; `DayCycle` (nó do mundo) escuta `GameClock.ticked`, emite `phase_changed`/`day_started` e dirige sol, céu, ambiente e névoa. Dia de 24 h de jogo = 1440 s simulados (1 h de jogo = 60 s reais com escala 1); começa às 17:00 para o primeiro entardecer vir logo. Fases: noite 20-5, amanhecer 5-7, dia 7-18, entardecer 18-20. Noite fria e azul, nunca preta (bíblia visual §9: "evitar escuridão total"). `set_hour` só avança (nunca volta no tempo).

## D-026 — Percepção explícita e sem regra invisível
- Visão: alcance 22 m, cone de 120°, linha de visão por raio contra o mundo (paredes e estruturas bloqueiam). Presença próxima: 2,5 m, mesmo de costas, mas não através de parede. Audição: eventos sonoros (`SoundEvent.make`) com raio; só o plano horizontal conta. Fonte de som atual: a clava (raio 14 m). Luz: lâmpadas acesas criam uma zona de 8 m onde a criatura não entra (recua 4 s). Lâmpada apagada não protege (testado). Matemática pura em `Perception`, testada sem cena.

## D-027 — Criatura protótipo "Errante" sem navmesh
- Estados: inativa, patrulha, investigar, perseguir, procurar, recuar, voltar, atordoada, derrotada. Movimento por direção + deslizamento em parede, sem malha de navegação (o pátio é aberto e o objetivo da V001.5 é provar o ciclo, não pathfinding). Detecção de travamento: sem progresso por 2,5 s desiste de perseguir/investigar. Não abre portas. Limite conhecido: obstáculos côncavos grandes a prendem; navmesh entra quando o mapa tiver edifícios a atravessar (V002).
- Ataque telegrafado: olhos brancos e 0,7 s de preparação; o golpe só acerta se o jogador ainda estiver no alcance e visível, então dá para esquivar. Dano 18 por golpe (1,6 s de intervalo).

## D-028 — Defesa básica: clava
- Botão esquerdo (RT no gamepad) fora do modo construção. Alcance 2,4 m, cone de 40°, 25 de dano, custa 10 de fôlego, recarga 0,75 s e faz barulho. A criatura tem 60 de vida: 3 golpes; atordoa ao ser atingida e foge abaixo de 40%. Sem durabilidade ainda (V004: manutenção/risco da spec §12). Combate é ferramenta, não pilar: a luz é a defesa principal.

## D-029 — Evento noturno
- `NightDirector` envia criaturas ao anoitecer (1 na 1ª e 2ª noite, +1 a cada duas noites, máximo 3), avisa no entardecer, e ao amanhecer elas recuam e somem. Se o jogador "apaga", elas se afastam (a consequência provisória da V001.3 continua: acordar na entrada). Spawns e rotas são Marker3D do mundo.

## D-030 — Formato de save: envelope + checksum + escrita atômica
- `user://saves/<slot>.sav`: JSON `{magic, version, game, saved_at, day, hour, checksum, payload}`; `payload` é o estado como *string* JSON, e o SHA-256 cobre exatamente os bytes gravados (reserializar mudaria `3` para `3.0` e quebraria o checksum). Escrita: arquivo temporário, save anterior vira `.bak`, renomeia. Leitura cai no `.bak` se o principal estiver corrompido e avisa. Slots só aceitam `[a-z0-9_]{1,24}` (sem caminho). Limite de 8 MiB. Sem criptografia: save não é segredo.
- Slots: `slot1` manual (F5/F9 e menu de pausa), `auto` no amanhecer de cada dia. "Continuar" abre o mais recente legível.

## D-031 — Estado do jogo por ids estáveis, validado antes de aplicar
- `GameState.capture/validate/apply`: jogador (posição, olhar, vitais, inventário por id de item), relógio, canteiros, coletáveis, portas, construções e evento noturno. Tudo é resolvido por id (`object_id`, id de item/peça), nunca por caminho informado pelo arquivo. `apply` valida TUDO primeiro (tipos, finitude, faixas, tamanhos, ids existentes, topologia da rede, limite de 8 criaturas); só depois muda o mundo. Teste: 28 variações corrompidas deixam o mundo byte a byte igual.
- Coletáveis pegos agora ficam na árvore, ocultos e inertes (`set_collected`), em vez de `queue_free`, para um save anterior poder trazê-los de volta. Criaturas são salvas por posição, giro e vida e voltam patrulhando (a percepção as reposiciona em um quadro); estado fino da IA não é salvo.
- Mundos sem `DayCycle/NightDirector/BuildManager` (a área de testes) respondem "Este mundo não tem save".

## D-032 — Entrada do jogo e menus
- Cena principal agora é `start.tscn`: título (Continuar, Novo jogo, Configurações, Sair) e, ao iniciar, `main.tscn` entra como filho; "Voltar ao título" libera o jogo. Testes e tours instanciam `main.tscn` direto. `SettingsPanel` é compartilhado entre título e pausa. "Novo jogo" não apaga saves.

## D-033 — Áudio e arte procedurais
- Todos os sons e texturas são gerados por scripts (`tools/gen_audio.py`, `tools/gen_art.py`), obra própria sem licença externa. WAV é importado sem compressão (o padrão QOA quebra pontos de loop); os `.import` são pré-gravados pelo gerador. `Sfx` é autoload; som ausente é no-op silencioso.
- Texturas 64x64 com filtro nearest e UV triplanar de mundo (estética PS1). Troca por arte final é só substituir o PNG.

## D-034 — Agricultura
- Cultura é dado (`CropDef` + `CropBook`); o canteiro planta a primeira cultura cuja semente o jogador carrega. Nutrientes e água são simulados em tempo de simulação (mesma integral para ticks grandes ou pequenos). Água é uma contagem de cargas no jogador (não por item) para não criar estado por pilha de inventário. `FarmPlot` carrega `CropBook` de forma preguiçosa (preload criaria ciclo de carga).

## D-035 — Encaixe e durabilidade
- O encaixe é uma função pura (`BuildSnap`) alimentada com a lista de vizinhos do `BuildManager`; peças declaram `snap_grid` (família de piso/telhado) ou `snap_edge` (bordas). Estruturas têm vida; quem causa dano (criaturas, eventos futuros) chama `take_damage`, o `BuildManager` destrói e limpa a rede. Baú construído guarda o conteúdo no estado da estrutura; baús do mundo continuam no bloco `chests` do save.

## D-036 — Bateria e disjuntor
- A bateria é um nó do `PowerGrid` com taxa e capacidade; a energia armazenada fica só no grid. A soma de geração + descarga disponível decide a sobrecarga. O disjuntor é uma chave que o `BuildManager` abre quando a sua parte da rede está sobrecarregada, repetindo a solução até estabilizar (máximo 3 passes); sem disjuntor, a sobrecarga continua apagando tudo (V001.4).

## D-037 — Regiões em cenas com streaming por distância
- Cada região é uma cena própria, instanciada pelo `RegionManager` na posição do centro; a fazenda continua sempre carregada. Itens pegos nas regiões são salvos pelo gerenciador (existem só enquanto a região está carregada). Sem navmesh nem LOD ainda: o custo de carregar foi medido em teste (< 3 s em render por software).

