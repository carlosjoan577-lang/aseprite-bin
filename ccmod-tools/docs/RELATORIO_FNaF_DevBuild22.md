# FNaF Universe Mod 1.12.2 DevBuild22 — relatório de análise (fase 1)

> Histórico: análise inicial. O caminho adotado depois (execução no computador e código nativo injetado) está em `../README.md`.

Fonte: `FNaFUniverseMod1.12.2_DevBuild22.7z` (2 partes, integridade OK), já vem como jar descompactado.
Ferramenta: `tools/cpscan.py` (lê o constant pool de cada .class). Dados brutos: `report.json`.

## Identidade
- modid `fnaf`, classe principal `net/soggymustache/fnaf/FNAFMain` (@Mod + `Handlers`).
- Dependência obrigatória: **bookworm** (`net/soggymustache/bookworm/*`) — o jar do Bookworm NÃO veio e é preciso.
- Nomes SRG (`func_xxxx`, `field_xxxx`): jar de release padrão 1.12.2, precisa da tabela SRG→nativo.

## Tamanho
- 497 classes, 941 arquivos. 150 PNG, 137 OGG, 96 JSON (43 blockstates, 106 models), 30 .tbl (Tabula), 27 .bkm (Bookworm), 1 lang, 1 sounds.json.
- 84 classes de blocos, 40 TileEntity (+40 renders + 40 models), 55 entidades em `entity/animatronic` (+113 renders, 46 models), 4 AI customizadas + 4 de navegação, 1 GUI handler, 3 telas.

## Superfície de API usada (o que o runtime precisa implementar)
- 118 classes externas, 357 membros distintos. 14 são `java/*`, 2 Guava, 1 log4j, 1 LWJGL GL11.
- Servidor/lógica: Entity, EntityLivingBase, EntityLiving, EntityCreature, EntityMob, IEntityMultiPart/MultiPartEntityPart,
  EntityAI* (Attack/Wander/Swimming/LookIdle/WatchClosest/HurtByTarget/MoveTowardsRestriction/Target), EntityMoveHelper, EntityJumpHelper,
  PathNavigateGround, PathFinder, WalkNodeProcessor, Path, PathPoint, PathNodeType, SharedMonsterAttributes, IAttributeInstance,
  Block, IBlockState, BlockStateContainer, PropertyDirection, Material, SoundType, TileEntity, ITileEntityProvider, Item, ItemBlock, ItemStack,
  World (16 membros), BlockPos, Vec3d, AxisAlignedBB, MathHelper, EnumFacing, DamageSource, SoundEvent, ResourceLocation, CreativeTabs.
- Forge: RegistryEvent.Register + IForgeRegistry.registerAll, GameRegistry.registerTileEntity, EntityRegistry.registerModEntity,
  NetworkRegistry.registerGuiHandler, MinecraftForge.EVENT_BUS, FMLCommonHandler, Configuration (load/save), Side.
- Cliente (a parte cara): ModelBase/ModelRenderer/ModelBox, RenderLiving, TileEntitySpecialRenderer, IRenderFactory, RenderingRegistry,
  ClientRegistry.bindTileEntitySpecialRenderer, ModelLoader, GlStateManager, Tessellator/BufferBuilder, GL11 display lists, Minecraft, GuiScreen/GuiButton,
  RenderGameOverlayEvent.Post.

## Riscos e pontos que pedem decisão
1. **Bookworm** (animação/modelos .bkm/CMF): é código do mod, precisa do jar. Pode ser portado junto como um segundo `.ccmod`.
2. **Modelos**: ModelBase/ModelRenderer da 1.12.2 são caixas (cubos) — mapeiam bem no renderer de entidades do console (`CCJavaMobRenderer` já existe). `GL11.glNewList/glCallList` (display lists) não existem no Xenos/D3D9: precisam ser emulados no nativo.
3. **IA/pathfinding custom** (WalkNodeProcessor, PathNavigateGround, EntityMoveHelper): precisa de nativos fiéis ao comportamento da 1.12.2 ou os animatrônicos andam diferente.
4. **Multipart** (`IEntityMultiPart`): o console não tem entidade multipart nativa; vira hitbox composta no `ConsoleMob`.
5. **Sons**: 137 OGG; o console toca XMA/WAV — o conversor deve transcodificar.
6. 55 entidades + 40 tile entities = muito conteúdo de uma vez; os limites atuais do loader (200 blocos, 256 itens) cobrem blocos/itens, mas o espaço de ids de entidade (`2500 + slot`) e o orçamento de memória do renderer precisam ser conferidos.

## Fase 2 — Bookworm 2.5.0 analisado (jar recebido)
- 30 classes, **só cliente**: animação (`Animation`, `AnimationHandler`, `CMFAnimator`), modelos (`ModelCMF`, `ModelCPF`, `BookwormModelBase/Renderer`) e GUI/toasts (não necessários no console).
- Usa Gson (parse de JSON), commons-compress (zip), commons-io, Guava, log4j, `scala.actors.threadpool.Arrays`, GL11.glColor4f, GlStateManager (15 membros), Tessellator, TextureManager, ResourceManager.
- Formatos: `.cmf`/`.cpf` (zip com JSON ofuscado por deslocamento de caracteres), `.bkm` (zip com `bkm.bkm` JSON: tw/th/cubes[name,txo,rot,off,pos,box,txm,par]), `.tbl` (Tabula, zip com `model.json`+`texture.png`).
- FNaF guarda animações como **uma pose completa por arquivo** (`walk1..walkN`) — ~49–173 KB de JSON por quadro. Candidato forte a conversão offline: geometria uma vez + deltas de rot/pos por quadro.

## Layouts do runtime existente (PDB) que o conversor deve alimentar
- `ccforge::ModelBox` (56 B): float x0,y0,z0,x1,y1,z1, gx,gy,gz, u,v, texW,texH; bool mirror.
- `ccforge::ModelPartInfo` (60 B): int id; wstring name; int role; float phase; bool vmAnimated; vector<ModelBox> boxes.
- `ccforge::EntityModelInfo` (384 B): key, modId, mod, entity, kind, reason, rendererClass, modelClass, rendererRef, modelRef, entityClass, stubRef, shadow, texture, textureSource, eyes, layers, scaleOps, restOps, parts, animate, animFlags, animReason, poseSteps, failures.
- Conclusão: hoje o console descobre caixas **executando** o modelo na VM (`poseSteps`, `vmAnimated`). O conversor offline pode entregar as caixas e poses já prontas, eliminando a execução de bytecode de render.

## União FNaF + Bookworm
- 123 classes externas (não-java), 411 membros distintos, 34 classes `java/*`. Lista em `union_members.json`.
