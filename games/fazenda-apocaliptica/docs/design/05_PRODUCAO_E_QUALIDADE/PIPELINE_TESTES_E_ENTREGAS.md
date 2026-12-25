# PIPELINE, TESTES E ENTREGAS

## 1. Estados de implementação
Todo recurso deve estar marcado como:
- Planejado.
- Especificado.
- Em desenvolvimento.
- Implementado, ainda não validado.
- Validado.
- Adiado/cancelado, com justificativa.

## 2. Ciclo por versão
1. Ler requisitos e dependências.
2. Definir escopo e exclusões.
3. Implementar em módulos pequenos.
4. Validar importação e parser.
5. Executar testes automatizados disponíveis.
6. Testar fluxo real no jogo quando possível.
7. Corrigir regressões.
8. Atualizar documentação e changelog.
9. Criar backup/build de entrega.
10. Relatar limitações honestamente.

## 3. Testes essenciais
- Inicialização e encerramento.
- Movimento, colisão e interação.
- Inventário: adicionar/remover/dividir/mover e limites.
- Agricultura: crescimento, condições e persistência.
- Construção: posicionamento válido/inválido e salvamento.
- Energia: produção, consumo, armazenamento e lâmpadas.
- IA: percepção, estados, navegação e custo.
- Dia/noite e clima: transições e persistência.
- Save/load: round-trip, arquivo ausente/corrompido e migração.
- Rede: latência, desconexão, reconexão, autoridade e duplicação.
- Performance: FPS, memória, tempos de carregamento e picos.

## 4. Relatório de versão
Cada entrega deve informar:
- Versão e objetivo.
- Funcionalidades concluídas.
- Funcionalidades não concluídas.
- Arquivos principais.
- Como executar.
- Testes realmente executados e resultados.
- Problemas conhecidos.
- Limitações do ambiente.
- Próximo marco.

## 5. Segurança de trabalho
- Não apagar projeto ou arquivos do usuário sem autorização.
- Não executar comandos destrutivos sem explicar.
- Não instalar ferramentas sem verificar permissões e origem.
- Não colocar segredos, tokens ou credenciais no repositório.
- Manter cópias de segurança antes de refatorações grandes.
- Não afirmar compatibilidade de plataforma sem build e teste reais.

## 6. Critérios de aceitação
Um recurso só pode ser chamado de validado quando seus critérios forem observados em teste reproduzível. Um mockup não é sistema funcional; um arquivo de script não é prova de execução; uma build compilada não prova estabilidade.
