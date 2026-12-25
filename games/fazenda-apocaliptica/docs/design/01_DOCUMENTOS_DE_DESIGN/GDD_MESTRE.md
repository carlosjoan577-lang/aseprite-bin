# GDD MESTRE — FAZENDA APOCALÍPTICA
Versão do documento: 1.0 — Bíblia inicial de produção

## 1. Identidade
**Nome de trabalho:** Fazenda Apocalíptica.  
**Gêneros:** sobrevivência, horror sobrenatural, agricultura, construção, exploração e cooperação.  
**Perspectiva:** primeira pessoa como padrão.  
**Engine escolhida:** Godot 4.x, com versão estável exata fixada no início.  
**Plataformas pretendidas:** PC como plataforma principal; Android com adaptação; Xbox 360 como objetivo de pesquisa técnica condicionado à viabilidade real.

## 2. Fantasia central
O jogador tenta manter uma propriedade habitável em uma realidade rural transformada por um fenômeno chamado provisoriamente **O Eclipse**. O fenômeno não precisa ser um eclipse astronômico literal: ele altera a relação entre luz, escuridão e mundo físico. O jogador planta, cria, coleta, constrói, administra energia, explora regiões e decide como sobreviver às noites e aos eventos anômalos.

A fazenda não é apenas um menu ou base decorativa: deve ser um espaço persistente, modificável e útil. Preparação, produção, iluminação, abrigo e conhecimento do ambiente devem ter consequências jogáveis.

## 3. Pilares de experiência
1. **Construir e cuidar:** transformar uma propriedade simples em um lugar funcional.
2. **Produzir e administrar:** agricultura, animais, recursos, energia, armazenamento e comércio.
3. **Explorar e descobrir:** regiões distintas, estruturas abandonadas, recursos e fenômenos.
4. **Sobreviver:** administrar riscos, luz, clima, recursos, abrigo e ameaças.
5. **Sentir tensão:** horror atmosférico, sinais ambientais e criaturas com comportamento legível.
6. **Compartilhar a experiência:** modo solo completo e cooperação planejada para até quatro jogadores.

## 4. Tom e apresentação
O mundo é rural, antigo e parcialmente analógico. A tecnologia disponível deve parecer funcional, reparável e coerente com o cenário. A narrativa ambiental é prioritária: instalações, objetos, sons e mudanças no ambiente contam a história sem depender de longas exposições.

O jogo deve alternar momentos de trabalho calmo com exploração tensa e noites perigosas. Não tornar todas as horas igualmente intensas.

## 5. Mundo
Mundo aberto de tamanho médio, dividido em regiões densas e conectadas. O carregamento deve ocorrer por proximidade e relevância, sem exigir que o mapa inteiro esteja ativo.

### Regiões previstas
- **Campos rurais:** fazendas, pastagens, plantações, estradas e propriedades.
- **Floresta antiga:** vegetação densa, caminhos, recursos e visibilidade limitada.
- **Vila abandonada:** casas, comércios fechados, ruas e histórias ambientais.
- **Zona industrial:** instalações, depósitos, máquinas e fontes de materiais.
- **Pântanos:** áreas alagadas, passagens difíceis, neblina e recursos específicos.
- **Território anômalo:** espaço alterado pelo Eclipse, com regras ambientais incomuns.

Cada região precisa de identidade visual, recursos, pontos de interesse, perigos, áudio e condições de exploração próprios. Não criar regiões enormes e vazias apenas para aumentar a escala.

## 6. Tempo, dia/noite e progressão
- Relógio do mundo e ciclo de dia/noite.
- A noite deve alterar visibilidade, risco e comportamento de ameaças.
- Perigo cresce conforme avanço e estado do mundo, não apenas pelo número de dias.
- Preparação do jogador deve importar: luz, abrigo, recursos, conhecimento e decisões.
- Eventos especiais podem modificar temporariamente as regras do ambiente.
- O tempo de simulação deve ser independente do FPS e persistir corretamente após salvar/carregar.

## 7. Clima e estações
Quatro estações: primavera, verão, outono e inverno. O clima inclui chuva, neblina, vento, tempestades e eventos sobrenaturais.

O clima pode afetar:
- crescimento e saúde das plantações;
- disponibilidade de recursos;
- comportamento e bem-estar dos animais;
- visibilidade, som e navegação;
- consumo de energia e necessidade de iluminação;
- condições de exploração e perigos ambientais.

Eventos anômalos planejados incluem neblina incomum, instabilidade elétrica, escuridão anormal e interferências em equipamentos. Cada evento deve ter telegráficos visuais/sonoros compreensíveis e regras consistentes.

## 8. Personagens
Haverá personagens selecionáveis. Todos devem poder realizar as atividades fundamentais: plantar, construir, explorar, coletar e sobreviver. Diferenças entre personagens, se existirem, devem ser documentadas e equilibradas; não bloquear funções essenciais por escolha de personagem.

A identidade visual, roupas, silhueta, animações, retratos e opções de acessibilidade devem ser coerentes entre si.

## 9. Sistemas de jogo
Os sistemas completos estão detalhados em `SISTEMAS_E_REGRAS.md`. Em alto nível:
- jogador e câmera em primeira pessoa;
- interação contextual;
- inventário, equipamento e itens;
- coleta e fabricação;
- agricultura e animais;
- construção modular e persistente;
- eletricidade, geradores, baterias e iluminação;
- sobrevivência, saúde e resistência;
- criaturas e IA;
- defesa e combate como ferramentas de sobrevivência;
- veículos e máquinas agrícolas;
- economia mista;
- clima, estações e eventos;
- mundo aberto e streaming;
- progressão, descobertas e narrativa ambiental;
- multiplayer, mundos hospedados e servidores dedicados;
- salvamento, carregamento e recuperação.

## 10. Construção
Construção livre em áreas elegíveis, respeitando terreno, inclinação, colisão, espaço e regras de suporte. A colocação deve oferecer pré-visualização clara, validação e confirmação. Estruturas podem ser modulares, reparáveis e persistentes. O sistema deve suportar desde objetos simples até edifícios e instalações de fazenda.

## 11. Economia
Sistema misto:
- produção própria;
- coleta e fabricação;
- troca/escambo;
- dinheiro e comerciantes;
- descobertas, eventos e recompensas.

O dinheiro não pode ser a única forma de obter recursos. A economia deve incentivar escolhas sem obrigar repetição excessiva ou grind artificial.

## 12. Ameaças e horror
Famílias conceituais: Observadores, Errantes, Predadores e Anomalias. São categorias de design, não uma lista fechada de inimigos. Cada criatura precisa de silhueta, sinais, comportamento, limites, respostas ambientais e contrajogo compreensível.

O horror deve surgir de atmosfera, antecipação, som, iluminação, incerteza controlada e comportamento. Evitar depender apenas de sustos repentinos.

## 13. Veículos
Planejados: trator, caminhonete, reboque e máquinas agrícolas especializadas. Devem ter funções reais no ciclo de jogo: transportar, trabalhar o terreno, carregar recursos ou facilitar deslocamento. Considerar combustível, manutenção, durabilidade, carga e condição mecânica.

## 14. Multiplayer
Meta: até quatro jogadores. O jogo solo deve continuar plenamente viável. Planejar:
- mundo hospedado por um jogador;
- servidores dedicados;
- propriedade compartilhada;
- inventários individuais;
- recursos e estruturas persistentes;
- autoridade do host/servidor sobre alterações críticas;
- reconexão e recuperação de sessão;
- sincronização de clima, tempo, criaturas e eventos.

Tela dividida/local co-op é uma possibilidade separada, sujeita a validação técnica e de desempenho. Não prometer suporte misto local+online sem prova.

## 15. Direção visual
LowPoly estilizado inspirado na era PS1, modernizado com iluminação, sombras, materiais e atmosfera mais realistas. Ver `BIBLIA_VISUAL.md`. A prancha visual incluída é referência de direção, não especificação literal de todos os assets.

## 16. Plataformas
- **PC:** plataforma principal de desenvolvimento e validação.
- **Android:** exige interface tátil, perfis gráficos, otimização de memória, resolução, efeitos e controles.
- **Xbox 360:** objetivo condicionado a estudo de viabilidade. Godot 4 não possui exportação oficial convencional para Xbox 360. Não assumir compatibilidade nem gastar esforço em builds sem backend/runtime real e testes em hardware.
- **Outras plataformas:** avaliar individualmente, sem promessas antecipadas.

## 17. Escopo do primeiro protótipo
V001 deve provar um ciclo pequeno: entrar na propriedade, mover-se, interagir, coletar, plantar, alimentar uma lâmpada com gerador, enfrentar uma ameaça simples, sobreviver à noite e salvar o estado. Não é o jogo completo.

## 18. Princípios de produto
- Funcionalidade real antes de volume de conteúdo.
- Modo solo como experiência completa.
- Clareza de regras e feedback ao jogador.
- Sistemas extensíveis, mas sem abstração excessiva.
- Desempenho previsível.
- Acessibilidade e legibilidade.
- Honestidade sobre o que está implementado, testado ou apenas planejado.
