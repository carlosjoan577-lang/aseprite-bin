# Plano mestre V002 a V030 (execução autônoma)

Pedido do usuário: desenvolver V002 até V024 completas e, de V025 em diante, o que for portabilidade/qualidade feita neste ambiente (PC); cada versão salva como commit listado em `VERSIONS.md`; além disso melhorar arte, sons, HUD temático e menu temático. Regra: sem declarar pronto sem teste; limites declarados em `STATUS.md`.

Escopo transversal (feito por etapas, não só no fim):
- Arte: texturas procedurais pixeladas estilo PS1 (geradas por `tools/gen_art.py`), props e criaturas com mais silhueta; revisões em V002, V011, V020.
- Áudio: sons sintetizados por `tools/gen_audio.py` (obra própria), `AudioManager` com barramentos; base em V002, mixagem/ambiente em V023.
- UI: tema (`resources/ui/theme.tres` gerado por `tools/gen_theme.py`), HUD e menus temáticos desde V002; acessibilidade em V022.

| Versão | Foco | Estado |
|---|---|---|
| V002 | Qualidade do ciclo | Implementada (0.2.0) |
| V003 | Agricultura | Implementada (0.3.0) |
| V004 | Construção | Implementada (0.4.0) |
| V005 | Energia | Implementada (0.5.0) |
| V006 | Regiões | Implementada (0.6.0) |
