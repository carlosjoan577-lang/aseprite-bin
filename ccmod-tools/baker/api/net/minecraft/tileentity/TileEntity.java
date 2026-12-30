package net.minecraft.tileentity;
import net.minecraft.block.Block;
import net.minecraft.block.state.IBlockState;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;
public class TileEntity { protected World field_145850_b; protected BlockPos field_174879_c = BlockPos.field_177992_a; public World func_145831_w() { return field_145850_b; } public void func_145834_a(World w) { field_145850_b = w; } public BlockPos func_174877_v() { return field_174879_c; } public void func_174878_a(BlockPos p) { field_174879_c = p; } public boolean func_145830_o() { return field_145850_b != null; } public int func_145832_p() { IBlockState s = field_145850_b.func_180495_p(field_174879_c); return s.func_177230_c().func_176201_c(s); } public Block func_145838_q() { return field_145850_b.func_180495_p(field_174879_c).func_177230_c(); } }
