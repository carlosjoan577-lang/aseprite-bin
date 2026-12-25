# Versões salvas (backup por versão)

Cada versão é um commit na branch `claude/kind-hypatia-5g4u8u` (o servidor não aceita enviar tags, então o
histórico da branch é o backup). Para abrir uma versão específica, sem mexer no seu trabalho atual:

```bash
tools/version.sh list             # mostra todas
tools/version.sh checkout V005    # cria uma pasta ../fazenda-V005 com aquela versão pronta para abrir no Godot
```
ou `git worktree add ../fazenda-V005 <hash>` manualmente. O projeto Godot fica em `games/fazenda-apocaliptica/`.

| Versão | Commit | Descrição |
|---|---|---|
| V001.1 | 91a8523 | Fundação |
| V001.2 | e4ddae0 | Mundo e interação |
| V001.3 | 5030dda | Sobrevivência |
| V001.4 | 1ac55d3 | Construção e energia |
| V001.5 | b9c386c | Horror |
| V001.6 | f0cc91e | Persistência |
| V002 | 59bcf1b | Qualidade do ciclo |
| V003 | 884a8c4 | Agricultura |
| V004 | a57608b | Construção |
| V005 | ede0e40 | Energia |
| V006 | 161db9c | Regiões |
