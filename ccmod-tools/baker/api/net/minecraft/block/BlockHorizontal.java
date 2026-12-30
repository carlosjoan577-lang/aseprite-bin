package net.minecraft.block;
import net.minecraft.block.material.Material;
import net.minecraft.block.properties.PropertyDirection;
import net.minecraft.util.EnumFacing;
public abstract class BlockHorizontal extends Block { public static final PropertyDirection field_185512_D = PropertyDirection.func_177712_a("facing", EnumFacing.Plane.HORIZONTAL); protected BlockHorizontal(Material m) { super(m); } }
