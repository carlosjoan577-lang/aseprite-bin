package net.minecraft.block.state;
import com.google.common.collect.ImmutableMap;
import java.util.Collection;
import net.minecraft.block.Block;
import net.minecraft.block.material.Material;
import net.minecraft.block.properties.IProperty;
import net.minecraft.util.math.*;
import net.minecraft.world.IBlockAccess;
public interface IBlockState {
    Collection<IProperty<?>> func_177227_a(); <T extends Comparable<T>> T func_177229_b(IProperty<T> p); <T extends Comparable<T>, V extends T> IBlockState func_177226_a(IProperty<T> p, V v);
    <T extends Comparable<T>> IBlockState func_177231_a(IProperty<T> p); ImmutableMap<IProperty<?>, Comparable<?>> func_177228_b(); Block func_177230_c();
    default Material func_185904_a() { return func_177230_c().func_149688_o(this); } default AxisAlignedBB func_185900_c(IBlockAccess w, BlockPos p) { return func_177230_c().func_185496_a(this, w, p); }
    default boolean func_185914_p() { return func_177230_c().func_149662_c(this); } default boolean func_185917_h() { return func_177230_c().func_149686_d(this); }
}
