# V016 — subsolo atual, terreno distante corrigido e predefinições de gráficos
XEX: `out/ultra360_v016.xex`, SHA-256 `42452d013cce482172b55cb395a85024e2e231d2c6e762108a025c1230fcd6b4`. Pacote de texturas novo (os blocos do subsolo usam vagas que faltavam no da V015); os outros pacotes são os mesmos.

## O que mudou
- **Mundo de -64 a 319**, com ardósia, matriz em cinco camadas, salões, túneis, ravinas, água e lava subterrâneas, veios grandes de cobre e ferro, minérios por altura, geodos, salas de monstros com gerador e baú, cavernas exuberantes, de espeleotemas, de gelo, de enxofre e escuridão profunda. Código próprio em `jogo/src/subsolo.rs`.
- **19 blocos** do subsolo, com colisão, queda sem apoio e crescimento.
- **Terreno distante** até 128 chunks: sem fresta na água, sem buraco no meio e sem furos na divisa.
- **Predefinição de gráficos** (Desempenho, Equilibrado, Qualidade, Máximo, Personalizado) nos dois menus de vídeo. Não mexe em brilho, campo de visão, balanço da visão nem modo de imagem.
- **Modo de imagem:** o padrão é o do Xbox 360, sem tela de escolha. Emulador: Configurações de vídeo → Imagem, ou segurar BACK ao abrir. O `ultra360_imagem.cfg` da V015U continua valendo.
- Aviso na tela quando a pasta não aceita gravação.
- Coelho e esqueleto wither com a caixa de colisão no tamanho certo.
- Corrigido no caminho: com mais seções por chunk, marcas de "refazer" sem dono faziam o entorno nunca ficar pronto.

## Mundos antigos
Mundos da V015 abrem no mesmo lugar e mantêm o que foi construído ou cavado. O subsolo em volta passa a ser o novo. Guarde cópia: depois de salvo aqui, não foi testado voltar à V015.

## Limitações
- A geração custa cerca de 5 vezes a da V015 no PC. No console não foi medida: pode haver tropeços curtos ao andar por terreno novo.
- O lugar das cavernas de gelo e de enxofre usa ruído próprio; não há parâmetros oficiais conhecidos aqui.
- Sem minas abandonadas, cidades antigas, Warden, sensor de sculk nem azaleia marcando cavernas na superfície.
- Uma linha tracejada fina pode aparecer na água distante em certos ângulos.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XEX_BOOT_TESTED, XENIA_TESTED (14 de 14), REGRESSION_PASSED. Console e X360 Mobile: NÃO TESTADO. Números em `results/`.
