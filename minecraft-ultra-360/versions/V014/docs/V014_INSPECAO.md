# V014: inspeção de tudo que se coloca

`jogo/src/passeio.rs` coloca cada item com a própria função de usar do jogo, em uma plataforma plana ao meio-dia, e põe a câmera a 3 blocos mirando nele.

- **Medida (`mede_todos`, no computador):** para cada item compara a malha com a caixa de mirar e a de bater. Rodar com `FNAF=pacote SAI=arquivo cargo test -- --ignored mede_todos`.
- **Fotos (Xenia):** montar com `ULTRA_PASSEIO=1`. O XEX normal não tem o passeio.

## Achado e corrigido
- Pó de redstone, linha, cenoura, batata e bagas doces não podiam ser colocados.
- Flores, mudas, cogumelos, capins, cana, talos e ametista tinham todos a mesma caixa; agora cada um tem a do Java.
- Funil sem o bico na caixa. Vitória-régia alta demais.
- Mudas de acácia e carvalho escuro usavam as texturas de carvalho e abeto. Blocos de cogumelo saíam com o miolo em vez do chapéu. Camas agora usam a folha oficial da 1.21.4 nas 16 cores.
- Teste de regressão: `po_linha_e_plantas_viram_bloco`.

## Diferenças que ficam
- Portão, lampião, fogueira, repetidor, comparador, alavanca, gancho e fogo têm caixa diferente da malha. No Java também.
- Escada de mão não tem colisão. No Java ela tem 3/16 de espessura.
- Pétalas rosas são planas, sem as hastes.

## Alcance
917 itens na lista: 752 mudam algo no mundo e foram fotografados; os outros são ferramentas, comidas e ingredientes. As fotos foram revistas em folhas e ficam fora do repositório, por conterem arte de terceiros.
