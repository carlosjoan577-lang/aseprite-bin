//! Blocos em tabela: o que falta da 1.12.2 e os recentes. Cada linha é
//! `número;nome;forma;texturas;dureza;ferramenta;nível;som;luz;ícone`, com texturas pelo nome do atlas:
//! uma só, `tampa,lado`, `baixo,cima,lado` ou `baixo,cima,lado,frente`. `!` antes marca pilar, que deita.
use crate::{blocos::*, tex};
use alloc::{format, string::String, vec::Vec};
const TABELA: &str = "
212;Gelo fino;Cubo;gelo;.5;P;0;V
739;Alga;Cruz;alga_topo;0;-;0;G;0;alga_item
740;Alga (caule);Cruz;alga_pe;0;-;0;G
741;Relva marinha;Plantacao;grama_mar;0;T;0;G
742;Relva marinha alta;Plantacao;grama_mar_baixo;0;T;0;G
743;Pepino-do-mar;Pepino;pepino_mar;0;-;0;S;6;pepino_item
755;Pepino-do-mar (2);Pepino;pepino_mar;0;-;0;S;9
756;Pepino-do-mar (3);Pepino;pepino_mar;0;-;0;S;12
757;Pepino-do-mar (4);Pepino;pepino_mar;0;-;0;S;15
744;Coral tubo;Cruz;coral_tubo;0;-;0;G
745;Coral cérebro;Cruz;coral_cerebro;0;-;0;G
746;Coral bolha;Cruz;coral_bolha;0;-;0;G
747;Coral fogo;Cruz;coral_fogo;0;-;0;G
748;Coral chifre;Cruz;coral_chifre;0;-;0;G
749;Leque de coral tubo;Leque;leque_tubo;0;-;0;G
750;Leque de coral cérebro;Leque;leque_cerebro;0;-;0;G
751;Leque de coral bolha;Leque;leque_bolha;0;-;0;G
752;Leque de coral fogo;Leque;leque_fogo;0;-;0;G
753;Leque de coral chifre;Leque;leque_chifre;0;-;0;G
23;Ejetor;Cubo;fornalha_topo,fornalha_topo,fornalha_lado,ejetor_frente;3.5;P;1;P
158;Liberador;Cubo;fornalha_topo,fornalha_topo,fornalha_lado,liberador_frente;3.5;P;1;P
25;Bloco musical;Cubo;bloco_nota;0.8;M;0;M
27;Trilho elétrico;Trilho;trilho_eletrico;0.7;P;0;F
28;Trilho detector;Trilho;trilho_detector;0.7;P;0;F
66;Trilho;Trilho;trilho;0.7;P;0;F
157;Trilho ativador;Trilho;trilho_ativador;0.7;P;0;F
29;Pistão grudento;Pistao;pistao_base,pistao_grude,pistao_lado;0.5;-;0;P
33;Pistão;Pistao;pistao_base,pistao_topo,pistao_lado;0.5;-;0;P
34;Braço do pistão;Cabeca;pistao_topo,pistao_topo,pistao_lado;0.5;-;0;P
36;Bloco em movimento;Movendo;pistao_lado;-1;-;0;P
52;Gerador de criaturas;Cubo;gerador_criaturas;5;P;1;F
55;Fio de redstone;Fio;fio_cruz;0;-;0;P
69;Alavanca;Alavanca;alavanca;0.5;-;0;M
70;Placa de pressão de pedra;Placa;pedra;0.5;P;1;P
72;Placa de pressão de carvalho;Placa;tabuas_carvalho;0.5;M;0;M
147;Placa de pressão leve (ouro);Placa;bloco_ouro;0.5;P;1;M
148;Placa de pressão pesada (ferro);Placa;bloco_ferro;0.5;P;1;M
71;Porta de ferro;Porta;porta_ferro_baixo,porta_ferro_cima,porta_ferro_baixo;5;P;1;F
74;Minério de redstone;Cubo;minerio_redstone;3;P;3;P;9
75;Tocha de redstone;Tocha;tocha_apagada;0;-;0;M
76;Tocha de redstone;Tocha;tocha_redstone;0;-;0;M;7
77;Botão de pedra;Botao;pedra;0.5;P;0;P
143;Botão de carvalho;Botao;tabuas_carvalho;0.5;M;0;M
84;Toca-discos;Cubo;tabuas_carvalho,toca_discos_topo,toca_discos;2;M;0;M
92;Bolo;Bolo;bolo_base,bolo_topo,bolo_lado;0.5;-;0;L;0;bolo_item
93;Repetidor;Rele;repetidor;0;-;0;M;0;repetidor_item
94;Repetidor;Rele;repetidor_on;0;-;0;M;0;repetidor_item
149;Comparador;Rele;comparador;0;-;0;M;0;comparador_item
150;Comparador;Rele;comparador_on;0;-;0;M;0;comparador_item
96;Alçapão de carvalho;Alcapao;alcapao_carvalho;3;M;0;M
167;Alçapão de ferro;Alcapao;alcapao_ferro;5;P;1;F
99;Bloco de cogumelo marrom;Cubo;cog_bloco_marrom;0.2;M;0;M
100;Bloco de cogumelo vermelho;Cubo;cog_bloco_vermelho;0.2;M;0;M
101;Grades de ferro;Painel;grades;5;P;1;F
102;Painel de vidro;Painel;vidro;0.3;-;0;V
160;Painel de vidro colorido;Painel;vidro_branco;0.3;-;0;V
104;Talo de abóbora;Cruz;talo;0;-;0;M
105;Talo de melancia;Cruz;talo;0;-;0;M
106;Vinha;Vinha;vinha;0.2;T;0;G
110;Micélio;Cubo;terra,micelio_topo,micelio_lado;0.6;A;0;G
115;Verruga do Nether;Plantacao;verruga_0;0;-;0;M;0;verruga_item
116;Mesa de encantamentos;Encanta;encanta_base,encanta_topo,encanta_lado;5;P;1;P;7
118;Caldeirão;Caldeirao;caldeirao_dentro,caldeirao_topo,caldeirao_lado;2;P;1;F;0;caldeirao_item
120;Moldura do portal do Fim;Moldura;pedra_fim,fim_topo,fim_lado;-1;-;0;V;1
122;Ovo de dragão;Ovo;ovo_dragao;3;-;0;P;1
123;Lâmpada de redstone;Cubo;lampada;0.3;-;0;V
124;Lâmpada de redstone;Cubo;lampada_acesa;0.3;-;0;V;15
131;Gancho de armadilha;Gancho;gancho;0;-;0;M
132;Linha de armadilha;Linha;linha_armadilha;0;-;0;M;0;linha
138;Sinalizador;Farol;obsidiana,farol,vidro;3;-;0;V;15
140;Vaso de flor;Vaso;vaso;0;-;0;P;0;vaso_item
141;Cenouras;Plantacao;cenouras_0;0;-;0;G
142;Batatas;Plantacao;batatas_0;0;-;0;G
207;Beterrabas;Plantacao;beterrabas_0;0;-;0;G
145;Bigorna;Bigorna;bigorna,bigorna_topo,bigorna;5;P;1;F
146;Baú com armadilha;Bau;bau_base,bau_topo,bau_lado;2.5;M;0;M
151;Sensor de luz do dia;Sensor;sensor_lado,sensor_topo,sensor_lado;0.2;M;0;M
178;Sensor de luz invertido;Sensor;sensor_lado,sensor_topo,sensor_lado;0.2;M;0;M
153;Minério de quartzo;Cubo;minerio_quartzo;3;P;1;P
154;Funil;Funil;funil_fora,funil_topo,funil_fora;3;P;1;F;0;funil_item
165;Bloco de slime;Cubo;slime;0;-;0;G
171;Tapete;Tapete;la_branco;0.1;-;0;L
198;Haste do Fim;Haste;haste_fim;0;-;0;M;14
202;Pilar de púrpura;Cubo;!purpura_pilar_topo,purpura_pilar;1.5;P;1;P
208;Caminho de terra;Arada;terra,caminho_topo,caminho_lado;0.65;A;0;G
218;Observador;Cubo;observador_lado,observador_topo,observador_lado;3;P;1;P
531;Bloco de cobre bruto;Cubo;cobre_bruto;5;P;2;P
532;Bloco de ferro bruto;Cubo;ferro_bruto;5;P;2;P
533;Bloco de ouro bruto;Cubo;ouro_bruto;5;P;3;P
534;Minério de cobre;Cubo;minerio_cobre;3;P;2;P
535;Minério de carvão em ardósia;Cubo;ardosia_carvao;4.5;P;1;P
536;Minério de ferro em ardósia;Cubo;ardosia_ferro;4.5;P;2;P
537;Minério de cobre em ardósia;Cubo;ardosia_cobre;4.5;P;2;P
538;Minério de ouro em ardósia;Cubo;ardosia_ouro;4.5;P;3;P
539;Minério de redstone em ardósia;Cubo;ardosia_redstone;4.5;P;3;P
540;Minério de lápis-lazúli em ardósia;Cubo;ardosia_lapis;4.5;P;2;P
541;Minério de diamante em ardósia;Cubo;ardosia_diamante;4.5;P;3;P
542;Minério de esmeralda em ardósia;Cubo;ardosia_esmeralda;4.5;P;3;P
544;Minério de ouro do Nether;Cubo;minerio_ouro_nether;3;P;1;P
545;Detritos ancestrais;Cubo;nether_talhado,detritos_lado;30;P;4;P
546;Ardósia talhada;Cubo;ardosia_talhada;3.5;P;1;P
547;Tijolos de ardósia rachados;Cubo;ardosia_rachada;3.5;P;1;P
548;Ladrilhos de ardósia rachados;Cubo;ladrilhos_rachados;3.5;P;1;P
549;Tufo polido;Cubo;tufo_polido;1.5;P;1;P
550;Tijolos de tufo;Cubo;tufo_tijolos;1.5;P;1;P
551;Tufo talhado;Cubo;tufo_talhado;1.5;P;1;P
552;Pedra-negra polida talhada;Cubo;pedra_negra_talhada;1.5;P;1;P
553;Tijolos de pedra-negra rachados;Cubo;pedra_negra_rachada;1.5;P;1;P
554;Pedra-negra dourada;Cubo;pedra_negra_ouro;1.5;P;1;P
555;Basalto polido;Cubo;!basalto_polido_topo,basalto_polido;1.25;P;1;P
557;Solo das almas;Cubo;solo_almas;0.5;A;0;A
558;Bloco de verrugas distorcidas;Cubo;verruga_distorcida;1;-;0;M
559;Nylium carmesim;Cubo;netherrack,nylium_carmesim,nylium_carmesim_lado;0.4;P;1;P
560;Nylium distorcido;Cubo;netherrack,nylium_distorcido,nylium_distorcido_lado;0.4;P;1;P
561;Terra enraizada;Cubo;terra_raizes;0.5;A;0;T
562;Bloco de mel;Cubo;mel_topo,mel_lado;0;-;0;G
563;Bloco de favo;Cubo;favo;0.6;-;0;M
564;Cobre exposto;Cubo;cobre_exposto;3;P;2;F
565;Cobre desgastado;Cubo;cobre_desgastado;3;P;2;F
566;Cobre exposto cortado;Cubo;cobre_exposto_cortado;3;P;2;F
567;Cobre desgastado cortado;Cubo;cobre_desgastado_cortado;3;P;2;F
568;Cobre talhado;Cubo;cobre_talhado;3;P;2;F
569;Bulbo de cobre;Cubo;bulbo;3;P;2;F
571;Ametista germinante;Cubo;ametista_brota;1.5;P;1;V
570;Sculk;Cubo;sculk;0.2;-;0;G
572;Hifa carmesim;Cubo;!tronco_topo_carmesim,tronco_carmesim;2;M;0;M
573;Hifa distorcida;Cubo;!tronco_topo_distorcido,tronco_distorcido;2;M;0;M
574;Tronco de carvalho pálido;Cubo;!tronco_topo_palido,tronco_palido;2;M;0;M
575;Tábuas de carvalho pálido;Cubo;tabuas_palidas;2;M;0;M
576;Tronco descascado de carvalho;Cubo;!desc_topo_carvalho,desc_carvalho;2;M;0;M
577;Tronco descascado de abeto;Cubo;!desc_topo_abeto,desc_abeto;2;M;0;M
578;Tronco descascado de bétula;Cubo;!desc_topo_betula,desc_betula;2;M;0;M
579;Tronco descascado de selva;Cubo;!desc_topo_selva,desc_selva;2;M;0;M
580;Tronco descascado de acácia;Cubo;!desc_topo_acacia,desc_acacia;2;M;0;M
581;Tronco descascado de carvalho escuro;Cubo;!desc_topo_escuro,desc_escuro;2;M;0;M
582;Tronco descascado de cerejeira;Cubo;!desc_topo_cereja,desc_cereja;2;M;0;M
583;Hifa carmesim descascada;Cubo;!desc_topo_carmesim,desc_carmesim;2;M;0;M
584;Hifa distorcida descascada;Cubo;!desc_topo_distorcido,desc_distorcido;2;M;0;M
585;Tronco descascado de carvalho pálido;Cubo;!desc_topo_palido,desc_palido;2;M;0;M
586;Barril;Cubo;barril_base,barril_topo,barril_lado,barril_topo;2.5;M;0;M
587;Alto-forno;Cubo;fundidor_topo,fundidor_topo,fundidor_lado,fundidor_frente;3.5;P;1;P
588;Alto-forno;Cubo;fundidor_topo,fundidor_topo,fundidor_lado,fundidor_aceso;3.5;P;1;P;13
589;Defumador;Cubo;fornalha_topo,defumador_topo,defumador_lado,defumador_frente;3.5;P;1;P
590;Defumador;Cubo;fornalha_topo,defumador_topo,defumador_lado,defumador_aceso;3.5;P;1;P;13
591;Bancada de cartografia;Cubo;tabuas_escuro,cartografia_topo,cartografia_lado,cartografia_frente;2.5;M;0;M
592;Bancada de arco e flecha;Cubo;tabuas_betula,flechas_topo,flechas_lado,flechas_frente;2.5;M;0;M
593;Bancada de ferraria;Cubo;ferraria_topo,ferraria_topo,ferraria_lado,ferraria_frente;2.5;M;0;M
594;Tear;Cubo;tabuas_carvalho,tear_topo,tear_lado,tear_frente;2.5;M;0;M
595;Colmeia;Cubo;colmeia_topo,colmeia_topo,colmeia_lado,colmeia_frente;0.6;M;0;M
596;Ninho de abelhas;Cubo;ninho_topo,ninho_topo,ninho_lado,ninho_frente;0.3;M;0;M
597;Magnetita;Cubo;magnetita_topo,magnetita_lado;3.5;P;1;P
598;Alvo;Cubo;alvo_topo,alvo_lado;0.5;-;0;G
599;Fogueira;Fogueira;fogueira_lenha,fogueira_acesa,fogueira_lenha;2;M;0;M;15;fogueira_item
600;Lampião;Lampiao;lanterna;3.5;P;1;F;15;lanterna_item
601;Lampião das almas;Lampiao;lanterna_almas;3.5;P;1;F;10;lanterna_almas_item
602;Tocha das almas;Tocha;tocha_almas;0;-;0;M;10
604;Corrente;Corrente;corrente;5;P;1;F;0;corrente_item
605;Grade de cobre;Cubo;grade_cobre;3;P;2;F
606;Arbusto de bagas doces;Cruz;bagas_0;0;-;0;G
607;Fungo carmesim;Cruz;fungo_carmesim;0;-;0;G
608;Fungo distorcido;Cruz;fungo_distorcido;0;-;0;G
609;Raízes carmesins;Cruz;raizes_carmesim;0;-;0;G
610;Raízes distorcidas;Cruz;raizes_distorcidas;0;-;0;G
611;Aglomerado de ametista;Espeto;cristal_ametista;1.5;P;1;V;5
193;Porta de abeto;Porta;porta_abeto_baixo,porta_abeto_cima,porta_abeto_baixo;3;M;0;M
194;Porta de bétula;Porta;porta_betula_baixo,porta_betula_cima,porta_betula_baixo;3;M;0;M
195;Porta de selva;Porta;porta_selva_baixo,porta_selva_cima,porta_selva_baixo;3;M;0;M
196;Porta de acácia;Porta;porta_acacia_baixo,porta_acacia_cima,porta_acacia_baixo;3;M;0;M
197;Porta de carvalho escuro;Porta;porta_escuro_baixo,porta_escuro_cima,porta_escuro_baixo;3;M;0;M
612;Porta de cerejeira;Porta;porta_cereja_baixo,porta_cereja_cima,porta_cereja_baixo;3;M;0;M;0;porta_cereja_item
613;Porta carmesim;Porta;porta_carmesim_baixo,porta_carmesim_cima,porta_carmesim_baixo;3;M;0;M;0;porta_carmesim_item
614;Porta distorcida;Porta;porta_distorcida_baixo,porta_distorcida_cima,porta_distorcida_baixo;3;M;0;M;0;porta_distorcida_item
615;Porta de cobre;Porta;porta_cobre_baixo,porta_cobre_cima,porta_cobre_baixo;3;P;1;F;0;porta_cobre_item
616;Porta de carvalho pálido;Porta;porta_palida_baixo,porta_palida_cima,porta_palida_baixo;3;M;0;M;0;porta_palida_item
617;Alçapão de abeto;Alcapao;alcapao_abeto;3;M;0;M
618;Alçapão de bétula;Alcapao;alcapao_betula;3;M;0;M
619;Alçapão de selva;Alcapao;alcapao_selva;3;M;0;M
620;Alçapão de acácia;Alcapao;alcapao_acacia;3;M;0;M
621;Alçapão de carvalho escuro;Alcapao;alcapao_escuro;3;M;0;M
622;Alçapão de cerejeira;Alcapao;alcapao_cereja;3;M;0;M
623;Alçapão carmesim;Alcapao;alcapao_carmesim;3;M;0;M
624;Alçapão distorcido;Alcapao;alcapao_distorcido;3;M;0;M
625;Alçapão de cobre;Alcapao;alcapao_cobre;3;P;1;F
626;Alçapão de carvalho pálido;Alcapao;alcapao_palido;3;M;0;M
760;Lama;Cubo;n_mud;.5;A;0;T
761;Lama compactada;Cubo;n_packed_mud;1;P;0;T
762;Tijolos de lama;Cubo;n_mud_bricks;1.5;P;1;P
763;Tronco de mangue;Cubo;!n_mangrove_log_top,n_mangrove_log;2;M;0;M
764;Tábuas de mangue;Cubo;n_mangrove_planks;2;M;0;M
765;Tronco descascado de mangue;Cubo;!n_stripped_mangrove_log_top,n_stripped_mangrove_log;2;M;0;M
766;Alçapão de mangue;Alcapao;n_mangrove_trapdoor;3;M;0;M
767;Folhas de mangue;Cubo;n_mangrove_leaves;.2;T;0;G
768;Folhas de carvalho pálido;Cubo;n_pale_oak_leaves;.2;T;0;G
769;Folhas de azaleia;Cubo;n_azalea_leaves;.2;T;0;G
770;Folhas de azaleia florida;Cubo;n_flowering_azalea_leaves;.2;T;0;G
771;Folhas de choupo laranja;Cubo;n_orange_poplar_leaves;.2;T;0;G
772;Folhas de choupo vermelho;Cubo;n_red_poplar_leaves;.2;T;0;G
773;Folhas de choupo amarelo;Cubo;n_yellow_poplar_leaves;.2;T;0;G
774;Tronco de choupo;Cubo;!n_poplar_log_top,n_poplar_log;2;M;0;M
775;Tábuas de choupo;Cubo;n_poplar_planks;2;M;0;M
776;Tronco descascado de choupo;Cubo;!n_stripped_poplar_log_top,n_stripped_poplar_log;2;M;0;M
777;Alçapão de choupo;Alcapao;n_poplar_trapdoor;3;M;0;M
778;Bloco de bambu;Cubo;!n_bamboo_block_top,n_bamboo_block;2;M;0;M
779;Tábuas de bambu;Cubo;n_bamboo_planks;2;M;0;M
780;Mosaico de bambu;Cubo;n_bamboo_mosaic;2;M;0;M
781;Bloco de bambu descascado;Cubo;!n_stripped_bamboo_block_top,n_stripped_bamboo_block;2;M;0;M
782;Alçapão de bambu;Alcapao;n_bamboo_trapdoor;3;M;0;M
783;Bloco de resina;Cubo;n_resin_block;0;-;0;P
784;Tijolos de resina;Cubo;n_resin_bricks;1.5;P;1;P
785;Tijolos de resina talhados;Cubo;n_chiseled_resin_bricks;1.5;P;1;P
786;Bloco de musgo pálido;Cubo;n_pale_moss_block;.1;-;0;G
787;Luz de sapo ocre;Cubo;!n_ochre_froglight_top,n_ochre_froglight_side;.3;-;0;V;15
788;Luz de sapo verdejante;Cubo;!n_verdant_froglight_top,n_verdant_froglight_side;.3;-;0;V;15
789;Luz de sapo perolada;Cubo;!n_pearlescent_froglight_top,n_pearlescent_froglight_side;.3;-;0;V;15
790;Cinábrio;Cubo;n_cinnabar;1.5;P;1;P
791;Cinábrio polido;Cubo;n_polished_cinnabar;1.5;P;1;P
792;Tijolos de cinábrio;Cubo;n_cinnabar_bricks;1.5;P;1;P
793;Cinábrio talhado;Cubo;n_chiseled_cinnabar;1.5;P;1;P
794;Enxofre;Cubo;n_sulfur;1.5;P;1;P
795;Enxofre polido;Cubo;n_polished_sulfur;1.5;P;1;P
796;Tijolos de enxofre;Cubo;n_sulfur_bricks;1.5;P;1;P
797;Enxofre talhado;Cubo;n_chiseled_sulfur;1.5;P;1;P
798;Enxofre potente;Cubo;n_potent_sulfur;1.5;P;1;P
799;Calcita polida;Cubo;n_polished_calcite;.75;P;1;P
800;Tijolos de calcita polida;Cubo;n_polished_calcite_bricks;.75;P;1;P
801;Pilar de calcita;Cubo;!n_calcite_pillar_top,n_calcite_pillar_side;.75;P;1;P
802;Tijolos de tufo talhados;Cubo;n_chiseled_tuff_bricks_top,n_chiseled_tuff_bricks;1.5;P;1;P
803;Tijolos de gelo compactado;Cubo;n_packed_ice_bricks;.5;P;0;V
804;Gelo compactado talhado;Cubo;n_chiseled_packed_ice;.5;P;0;V
805;Tijolos de neve;Cubo;n_snow_bricks;.4;A;0;N
806;Ardósia reforçada;Cubo;n_reinforced_deepslate_bottom,n_reinforced_deepslate_top,n_reinforced_deepslate_side;55;-;0;P
807;Catalisador de sculk;Cubo;n_sculk_catalyst_bottom,n_sculk_catalyst_top,n_sculk_catalyst_side;3;-;0;P;6
808;Tijolos do Nether rachados;Cubo;n_cracked_nether_bricks;2;P;1;P
809;Cobre exposto talhado;Cubo;n_exposed_chiseled_copper;3;P;2;F
810;Cobre desgastado talhado;Cubo;n_weathered_chiseled_copper;3;P;2;F
811;Cobre oxidado talhado;Cubo;n_oxidized_chiseled_copper;3;P;2;F
812;Bloco de alga seca;Cubo;n_dried_kelp_bottom,n_dried_kelp_top,n_dried_kelp_side;.5;-;0;G
813;Bloco de coral tubo;Cubo;n_tube_coral_block;1.5;P;1;P
814;Bloco de coral cérebro;Cubo;n_brain_coral_block;1.5;P;1;P
815;Bloco de coral bolha;Cubo;n_bubble_coral_block;1.5;P;1;P
816;Bloco de coral fogo;Cubo;n_fire_coral_block;1.5;P;1;P
817;Bloco de coral chifre;Cubo;n_horn_coral_block;1.5;P;1;P
818;Bloco de coral tubo morto;Cubo;n_dead_tube_coral_block;1.5;P;1;P
819;Bloco de coral cérebro morto;Cubo;n_dead_brain_coral_block;1.5;P;1;P
820;Bloco de coral bolha morto;Cubo;n_dead_bubble_coral_block;1.5;P;1;P
821;Bloco de coral fogo morto;Cubo;n_dead_fire_coral_block;1.5;P;1;P
822;Bloco de coral chifre morto;Cubo;n_dead_horn_coral_block;1.5;P;1;P
823;Rosa do Wither;Cruz;n_wither_rose;0;-;0;G
824;Flor-tocha;Cruz;n_torchflower;0;-;0;G
825;Olho-florido aberto;Cruz;n_open_eyeblossom;0;-;0;G
826;Olho-florido fechado;Cruz;n_closed_eyeblossom;0;-;0;G
827;Dente-de-leão dourado;Cruz;n_golden_dandelion;0;-;0;G
828;Arbusto de vaga-lumes;Cruz;n_firefly_bush;0;-;0;G;2;vagalumes_item
829;Moita;Cruz;n_bush;0;-;0;G
830;Capim seco baixo;Cruz;n_short_dry_grass;0;-;0;G
831;Capim seco alto;Cruz;n_tall_dry_grass;0;-;0;G
884;Estalactite;Espeto;espeleo_cima_0;1.5;P;0;P;0;espeleo_item
885;Espinho de enxofre;Espeto;espinho_cima_0;1.5;P;0;P;0;espinho_item
886;Azaleia;Azaleia;azaleia_planta,azaleia_topo,azaleia_lado;0;-;0;G
887;Azaleia florida;Azaleia;azaleia_planta,azaleia_flor_topo,azaleia_flor_lado;0;-;0;G
888;Trepadeira das cavernas;Cruz;trepa;0;-;0;G
889;Trepadeira com bagas luminosas;Cruz;trepa_bagas;0;-;0;G;14
890;Tapete de musgo;Tapete;musgo;0.1;-;0;G
891;Flor de esporos;Esporo;esporo_base,esporo,esporo;0;-;0;G;0;esporo
892;Líquen brilhante;Vinha;liquen;0.2;T;0;G;7
893;Raízes penduradas;Cruz;raizes_teto;0;-;0;G
894;Folha-gota grande;Gota;gota_talo,gota_topo,gota_lado;0.1;-;0;G
895;Talo de folha-gota;Cruz;gota_talo;0.1;-;0;G
896;Veio de sculk;Vinha;veio_sculk;0.2;-;0;G
897;Veio de sculk no chão;Chao;veio_sculk;0.2;-;0;G
898;Broto pequeno de ametista;Espeto;broto_ametista_p;1.5;P;0;V;1
899;Broto médio de ametista;Espeto;broto_ametista_m;1.5;P;0;V;2
543;Broto grande de ametista;Espeto;broto_ametista_g;1.5;P;0;V;4
556;Cristal de gelo;Espeto;cristal_gelo;0.5;P;0;V
603;Pingente de gelo;Espeto;pingente_0;0.5;P;0;V;0;pingente_item";
/// `material;bloco;escada;laje;muro`. Zero é o que não existe ou já tem linha própria. Textura, dureza e som vêm do bloco.
const CORTES: &str = "tijolos do Nether;112;114;0;700|selva;5:3;136;0;0|acácia;5:4;163;0;0|carvalho escuro;5:5;164;0;0|arenito vermelho;179;180;182;701|púrpura;201;203;205;0|cerejeira;502;635;670;0|madeira carmesim;524;636;671;0|madeira distorcida;525;637;672;0|carvalho pálido;575;638;673;0|pedregulho de ardósia;506;639;674;702|ardósia polida;507;640;675;703|tijolos de ardósia;508;641;676;704|ladrilhos de ardósia;509;642;677;705|pedra-negra;513;643;678;706|pedra-negra polida;514;644;679;707|tijolos de pedra-negra;515;645;680;708|cobre cortado;519;646;681;0|prismarinho;168;647;682;709|tijolos de prismarinho;168:1;648;683;0|prismarinho escuro;168:2;649;684;0|granito;1:1;650;685;710|diorito;1:3;651;686;711|andesito;1:5;652;687;712|granito polido;1:2;653;688;0|diorito polido;1:4;654;689;0|andesito polido;1:6;655;690;0|pedra bruta;1;656;691;0|pedregulho com musgo;48;657;692;722|tijolos de pedra com musgo;98:1;658;693;713|tijolos do Fim;206;659;694;714|tijolos vermelhos do Nether;215;660;695;715|tufo;510;661;696;716|tufo polido;549;662;697;717|tijolos de tufo;550;663;698;718|cobre cortado oxidado;521;664;699;0|pedregulho;4;0;0;139|tijolos;45;0;0;719|tijolos de pedra;98;0;0;720|arenito;24;0;0;721|tijolos de lama;762;840;841;842|mangue;764;843;844;0|choupo;775;845;846;0|bambu;779;847;848;0|mosaico de bambu;780;849;850;0|tijolos de resina;784;851;852;853|cinábrio;790;854;855;856|cinábrio polido;791;857;858;859|tijolos de cinábrio;792;860;861;862|enxofre;794;863;864;865|enxofre polido;795;866;867;868|tijolos de enxofre;796;869;870;871|calcita polida;799;872;873;874|tijolos de calcita polida;800;875;876;877";
/// `nome;tábua;cerca;portão`.
const CERCAS: &str = "tijolos do Nether;112;113;0|carvalho;5;0;107|abeto;5:1;188;183|bétula;5:2;189;184|selva;5:3;190;185|carvalho escuro;5:5;191;186|acácia;5:4;192;187|cerejeira;502;627;631|madeira carmesim;524;628;632|madeira distorcida;525;629;633|carvalho pálido;575;630;634|mangue;764;878;879|choupo;775;880;881|bambu;779;882;883";
fn estado(s: &str) -> Estado { let (a, b) = s.split_once(':').unwrap_or((s, "0")); e(a.parse().unwrap_or(0), b.parse().unwrap_or(0)) }
fn num(s: &str) -> usize { s.parse().unwrap_or(0) }
pub fn textura(n: &str) -> Option<u16> { tex::NOMES.iter().position(|v| *v == n).map(|v| v as u16) }
fn forma(s: &str) -> Option<Forma> {
    use Forma::*; Some(match s { "Cubo" => Cubo, "Cruz" => Cruz, "Tocha" => Tocha, "Porta" => Porta, "Bau" => Bau, "Plantacao" => Plantacao, "Arada" => Arada, "Painel" => Painel, "Alcapao" => Alcapao, "Tapete" => Tapete, "Fio" => Fio, "Rele" => Rele, "Alavanca" => Alavanca, "Botao" => Botao, "Placa" => Placa, "Trilho" => Trilho,
        "Pistao" => Pistao, "Cabeca" => Cabeca, "Funil" => Funil, "Caldeirao" => Caldeirao, "Bolo" => Bolo, "Vinha" => Vinha, "Lampiao" => Lampiao, "Corrente" => Corrente, "Gancho" => Gancho, "Linha" => Linha, "Sensor" => Sensor, "Bigorna" => Bigorna, "Moldura" => Moldura, "Vaso" => Vaso, "Fogueira" => Fogueira, "Haste" => Haste, "Encanta" => Encanta, "Movendo" => Movendo, "Espeto" => Espeto, "Azaleia" => Azaleia, "Esporo" => Esporo, "Chao" => Chao, "Gota" => Gota, "Farol" => Farol, "Ovo" => Ovo, "Leque" => Leque, "Pepino" => Pepino, _ => return None })
}
fn linha(l: &str) -> Option<(usize, Bloco)> {
    let c: Vec<&str> = l.split(';').collect(); let f = forma(c[2])?; let (pilar, t) = (c[3].starts_with('!'), c[3].trim_start_matches('!')); let t = t.split(',').map(textura).collect::<Option<Vec<u16>>>()?;
    let (tex, frente) = match t[..] { [a] => ([a; 6], NENHUMA), [a, b] => ([a, a, b, b, b, b], NENHUMA), [a, b, c] => ([a, b, c, c, c, c], NENHUMA), [a, b, c, d] => ([a, b, c, c, c, c], d), _ => return None };
    let ferramenta = match c[5] { "P" => Ferramenta::Picareta, "M" => Ferramenta::Machado, "A" => Ferramenta::Pa, "T" => Ferramenta::Tesoura, _ => Ferramenta::Nenhuma };
    let som = match c[7] { "M" => Som::Madeira, "T" => Som::Terra, "G" => Som::Grama, "A" => Som::Areia, "L" => Som::La, "V" => Som::Vidro, "F" => Som::Metal, "N" => Som::Neve, _ => Som::Pedra };
    let icone = match c.get(9) { Some(n) => textura(n)?, None => NENHUMA };
    Some((num(c[0]), Bloco { nome: c[1].into(), forma: f, tex, dureza: c[4].parse().ok()?, ferramenta, nivel: num(c[6]) as u8, luz: c.get(8).map_or(0, |v| num(v) as u8), opaco: if f == Forma::Cubo { 15 } else { 0 }, som, pilar, frente, icone, ..Bloco::vazio() }))
}
pub fn poe(r: &mut Registro) {
    for l in TABELA.lines().filter(|l| !l.is_empty()) { if let Some((n, b)) = linha(l) { r.blocos[n] = b; } else { debug_assert!(false, "linha que não entendi: {l}"); } }
    const C: [&str; 16] = ["branca", "laranja", "magenta", "azul-clara", "amarela", "lima", "rosa", "cinza", "cinza-clara", "ciano", "roxa", "azul", "marrom", "verde", "vermelha", "preta"];
    // as cores da terracota vitrificada têm cada uma o seu número na 1.12.2; as camas novas também
    for (i, n) in ["branco", "laranja", "magenta", "azul_claro", "amarelo", "lima", "rosa", "cinza", "cinza_claro", "ciano", "roxo", "azul", "marrom", "verde", "vermelho", "preto"].into_iter().enumerate() {
        r.blocos[235 + i] = Bloco { nome: format!("Terracota vitrificada {}", C[i]), forma: Forma::Cubo, tex: [textura(&format!("vitrificada_{n}")).unwrap_or(0); 6], dureza: 1.4, ferramenta: Ferramenta::Picareta, nivel: 1, opaco: 15, ..Bloco::vazio() };
        let t = tex::LEITO_BRANCO_PES_TOPO + 6 * i as u16; let id = if i == 14 { CAMA } else { CAMAS + i as u16 }; r.blocos[id as usize] = Bloco { nome: format!("Cama {}", C[i]), forma: Forma::Cama, tex: [tex::TABUAS_CARVALHO, t, t + 2, t + 2, t + 2, t + 2], dureza: 0.2, som: Som::La, ..Bloco::vazio() };
    }
    // debaixo da água a planta deixa passar tanta luz quanto a água
    for id in 739..=758 { r.blocos[id].opaco = 1; } r.blocos[212].opaco = 3; r.blocos[212].transparente = true;
    let mut copia = |id: usize, nome: String, forma: Forma, base: Estado| { if id == 0 { return; } let b = r.de(base).clone(); r.blocos[id] = Bloco { nome, forma, opaco: 0, luz: 0, base, pilar: false, frente: NENHUMA, ..b }; };
    for l in CORTES.split('|') { let c: Vec<&str> = l.split(';').collect(); let b = estado(c[1]); copia(num(c[2]), format!("Escada de {}", c[0]), Forma::Escada, b); copia(num(c[3]), format!("Laje de {}", c[0]), Forma::Laje, b); copia(num(c[4]), format!("Muro de {}", c[0]), Forma::Muro, b); }
    for l in CERCAS.split('|') { let c: Vec<&str> = l.split(';').collect(); let b = estado(c[1]); copia(num(c[2]), format!("Cerca de {}", c[0]), Forma::Cerca, b); copia(num(c[3]), format!("Portão de {}", c[0]), Forma::Portao, b); }
    let m = &mut r.blocos; for (id, o) in [(165, 0), (562, 0), (605, 0), (52, 0)] { m[id].opaco = o; } for id in [165, 562] { m[id].transparente = true; }
    for id in [104, 105] { m[id].tinta = Tinta::Talo; } m[106].tinta = Tinta::Folha; for id in 767..=773 { m[id].opaco = 1; } m[767].tinta = Tinta::Folha; m[829].tinta = Tinta::Folha; m[55].tinta = Tinta::Fio;
}
/// Blocos de cada corte, para as receitas: (bloco, escada, laje, muro) e (tábua, cerca, portão).
pub fn cortes() -> impl Iterator<Item = (Estado, [u16; 3])> { CORTES.split('|').map(|l| { let c: Vec<&str> = l.split(';').collect(); (estado(c[1]), [num(c[2]) as u16, num(c[3]) as u16, num(c[4]) as u16]) }) }
pub fn cercas() -> impl Iterator<Item = (Estado, [u16; 2])> { CERCAS.split('|').map(|l| { let c: Vec<&str> = l.split(';').collect(); (estado(c[1]), [num(c[2]) as u16, num(c[3]) as u16]) }) }
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn toda_linha_e_entendida() {
        for l in TABELA.lines().filter(|l| !l.is_empty()) { assert!(linha(l).is_some(), "{l}"); } let r = Registro::novo(); let mut ids: Vec<usize> = TABELA.lines().filter(|l| !l.is_empty()).map(|l| num(l.split(';').next().unwrap())).collect(); let n = ids.len(); ids.sort(); ids.dedup(); assert_eq!(n, ids.len());
        for (b, v) in cortes() { assert!(!r.de(b).nome.is_empty()); for i in v { assert!(i == 0 || !r.blocos[i as usize].nome.is_empty()); } } assert!(tex::NOMES.len() <= tex::ALTO * 2); assert!(r.blocos.iter().filter(|b| !b.nome.is_empty()).count() > 380);
    }
}
