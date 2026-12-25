# Viabilidade de plataformas (V001.1 — pesquisa inicial, sem builds)

Estado de cada alvo: **PC** em desenvolvimento · **Android** planejado, não verificado · **Xbox 360** pesquisa, sem caminho técnico identificado. Nada aqui foi exportado ou testado em aparelho.

## PC (Windows/Linux/macOS)
- Alvo principal. Hoje só rodou em Linux (headless e OpenGL por software). Windows/macOS e GPUs reais não foram testados.
- Renderer atual: Compatibility (D-002). Reavaliar Forward+ em V025.

## Android (V026)
- Godot 4.4 exporta para Android com: OpenJDK 17, Android SDK (platform-tools, build-tools, command-line tools, NDK/CMake conforme a doc) e export templates da **mesma versão** do editor (4.4.1). Fonte: documentação oficial "Exporting for Android" 4.4 (consultada via busca; páginas não abertas integralmente, confirmar versões exatas dos pacotes do SDK antes de montar o ambiente).
- Neste ambiente: JDK presente, **SDK e templates ausentes**. Nenhum APK foi gerado.
- Já preparado: renderer Compatibility, compressão de textura ETC2/ASTC habilitada no projeto.
- Pendente: controles/UI táteis (a UI atual é de mouse/teclado), perfis gráficos, orçamento de memória e luzes/sombras, testes em aparelhos reais (aquecimento).

## Xbox 360 (V027, somente pesquisa)
- O Godot não mantém exportação oficial para consoles: as SDKs são sob NDA; o fluxo oficial é registrar-se no fabricante, obter SDK e usar templates próprios ou middleware de terceiros (documentação "Console support in Godot").
- A Fundação Godot recebeu a tecnologia de port da W4 Games, com Xbox Series X|S e PS5 previstos (a imprensa fala em 2027). O sample Xbox da Microsoft para Godot (v0.2.0, jul/2026) **não** inclui Series X|S nem One. Em nenhuma fonte consultada aparece Xbox 360.
- Avaliação técnica própria (não confirmada por fonte): o Xbox 360 usa CPU PowerPC big-endian de 32 bits, 512 MB de RAM e GPU classe DirectX 9. O Godot 4 exige OpenGL ES 3.0 / Vulkan / Direct3D 12 e builds de 64 bits, então não há caminho direto. Um port exigiria outro runtime/backend e SDK legal (XDK, descontinuado), além de testes em hardware.
- **Conclusão:** nenhum compromisso. A V027 só deve iniciar port se existir runtime/backend legal, documentado e testável. A arquitetura mantém o gameplay desacoplado do renderer para não bloquear alternativas.

Fontes: godotengine.org/consoles, docs.godotengine.org/en/4.4/tutorials/platform/consoles.html, docs.godotengine.org/en/4.4/tutorials/export/exporting_for_android.html, developer.android.com/games/engines/godot/godot-export, godotengine.org/article/godot-foundation-receives-donation-of-console-porting-technology-from-w4-games, developer.microsoft.com/en-us/games/articles/2026/07/xbox-godot-sample-v0-2-0/.
