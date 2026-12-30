# V013: mobs recentes

`jogo/src/ia.rs` liga ao jogo os 85 mobs que `tools/pacote_mobs.py` lê (modelo, animação, pele, metas, saques e quem nasce em cada bioma). O pacote `ultra360_mobs.bin` é do jogador e fica fora do repositório e do XEX. Sem ele o jogo continua com as oito criaturas de sempre.

- Metas por prioridade com quatro travas (mover, olhar, mirar, pular), lidas do pacote.
- Combate entre criaturas, defesa do dono, bandos (lobo, abelha, piglin zumbi), golem contra monstros.
- À distância: esqueletos, saqueador, blaze, ghast (a bola de fogo pode ser rebatida), bruxa, brisa, shulker teleguiado, lhama, golem de neve, guardião, invocador com vex, estrondo do warden.
- Próprios: enderman olhado e teleporte, rangente que congela, fantasma que circula e mergulha, slime que se divide, axolote que finge de morto, peixe fora da água, abelha que morre depois de picar.
- Doma, sentar, seguir e vir de longe, montar cavalo, burro, mula, camelo, lhama, caminhante e ghast feliz; agachar desmonta.
- Ovos de geração (item 383, dano = número do mob) numa aba própria do criativo. Golem de ferro e de neve montados com abóbora.
- Vozes por `SITE=PASTA tools/pacote_sons.py`.

## Limites

- Cavalo não precisa de sela, porque o item não existe. Aldeão não faz trocas nem tem casa.
- Metas sem efeito no jogo ficam inativas: botar ovos no ninho, invadir horta, entregar flor, farejador desenterrar semente, vila.
- Efeitos de poção (veneno, lentidão, levitação) não existem; só o dano.
- Wither, dragão, vigia ancião e hostis montados não estão no pacote.
