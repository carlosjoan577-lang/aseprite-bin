package net.minecraft.block;
import net.minecraft.block.material.Material;
import net.minecraft.block.state.IBlockState;
import net.minecraft.util.EnumBlockRenderType;
public abstract class BlockContainer extends Block implements ITileEntityProvider { protected BlockContainer(Material m) { super(m); } @Override public EnumBlockRenderType func_149645_b(IBlockState s) { return EnumBlockRenderType.INVISIBLE; } }
