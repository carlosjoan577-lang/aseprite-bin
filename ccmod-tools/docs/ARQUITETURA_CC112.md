# Arquitetura cc112 — compatibilidade 1.12.x sobre o CCJvm

## Premissas verificadas
- O `.xex` embute um jar Java 8 (classes versão 52) com a camada Forge **1.16.5** (`ccjvm/forge/*`, `net/minecraft/*`, `net/minecraftforge/*`) e uma mini `java/*`.
- Entidades de mods Java são objetos Java que estendem `ProxyMonster/…` (runtime) e falam com a entidade real em C++ via `ConsoleMob.*0` nativos.
- Blocos/itens/sons registrados chamam `ForgeNative.onRegister(registro, id, objeto)`.
- Modelos de entidade: o runtime executa `EntityModel.setRotationAngles/render` (1.16) gravando `MatrixStack` em `ccjvm.forge.EntityModels` e extrai `ModelRenderer.ccBoxes` (14 floats/caixa).

## Desenho
1. `Cc112Tool remap` move `net/minecraft/**` e `net/minecraftforge/**` do mod para `cc112/**` (classes do mod intactas).
2. `Cc112Tool link` lista classes/membros `cc112/**` que o mod referencia e nenhum shim define (backlog automático).
3. A camada `cc112` (Java 8, este diretório) implementa a API 1.12.2 por cima das classes do runtime 1.16.5:
   - tipos puros (matemática, enums, util) independentes;
   - Block/Item/TileEntity/Entity/Model: estendem ou envolvem (proxy) as classes 1.16 do runtime;
   - descritores 1.12 ≠ 1.16 (ex.: `getRegistryName()` devolve outro tipo) exigem redirecionamento no nível de instrução (tabela de call-sites no conversor).
4. O conversor gera a entrada `@Mod` 1.16 + `mods.toml` e chama o ciclo de vida 1.12 (`preInit/init/postInit`, `@EventHandler`, `@SidedProxy`, `@Mod.Instance`, `@EventBusSubscriber`), e embute a camada `cc112` no jar convertido (sem patch PowerPC).

## Estado (baseline FNaF + Bookworm)
- Faltavam 102 classes e 291 membros (ver `cc112/reports/link_fnaf_bookworm_baseline.txt`).
- Implementados e compilados (Java 8): ResourceLocation, EnumFacing(+Plane), MathHelper, Vec3i, Vec3d, AxisAlignedBB, BlockRenderLayer, EnumBlockRenderType, EnumDifficulty, EnumCreatureAttribute, EntityEquipmentSlot, PathNodeType.
- Escritos, ainda sem compilar (dependem de Entity/ItemStack): BlockPos, DamageSource, CreativeTabs.
- Nada testado no jogo.
