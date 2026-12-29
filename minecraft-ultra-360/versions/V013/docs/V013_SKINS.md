# Skins que não apareciam (V013)

Relato: no console, arquivos `.png` em `Skins` e em `Skins/DLC` não apareciam na página Skins da V012.

Reproduzido no Xenia com skins de teste: a V012 mostrou só o Steve; a V013 mostrou todas as válidas.

| Causa encontrada na V012 | Correção |
|---|---|
| Conferência rígida: pintura no canto da folha ou transparência no corpo descartavam a skin sem avisar | Na pasta do jogo e em pastas `Skin`/`Skins` basta medida certa e um rosto |
| PNG entrelaçado e 512x512 recusados | Lidos |
| Nome com acento era convertido e o arquivo não abria | O nome vai e volta byte a byte |
| Falha ao abrir pasta não ficava registrada | O registro diz o código, a quantidade de itens e o motivo de cada recusa; a página também mostra |
| `Skins` só era achada listando `GAME:\` | `Skins`, `Skins\DLC`, `Skin` e `DLC` são abertas pelo nome; se a barra final for recusada, tenta sem ela |

Estados: HOST_TESTED, POWERPC_BUILD_TESTED, XENIA_TESTED. Nome com acento só foi conferido no teste de PC. Console: sem teste ainda, então qual das causas atingiu o arquivo do relato não está confirmado.
