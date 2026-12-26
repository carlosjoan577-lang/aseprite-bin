package net.minecraft.block;
import java.util.*;
import net.minecraft.block.material.Material;
import net.minecraft.block.state.*;
import net.minecraft.creativetab.CreativeTabs;
import net.minecraft.entity.*;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.*;
import net.minecraft.tileentity.TileEntity;
import net.minecraft.util.*;
import net.minecraft.util.math.*;
import net.minecraft.world.*;
public class Block extends net.minecraftforge.registries.IForgeRegistryEntry.Impl<Block> {
    public static final AxisAlignedBB field_185505_j = new AxisAlignedBB(0, 0, 0, 1, 1, 1), field_185506_k = null;
    private CreativeTabs field_149772_a; public float field_149782_v, field_149781_w; public int field_149784_t; protected SoundType field_149762_H = SoundType.field_185851_d; protected final Material field_149764_J; public float field_149765_K = .6f;
    protected BlockStateContainer field_176227_L; private IBlockState field_176228_M; private String field_149770_b; protected boolean field_149789_z; public String tool; public int toolLevel;
    public Block() { this(Material.field_151576_e); }
    public Block(Material m) { field_149764_J = m; field_176227_L = func_180661_e(); func_180632_j(field_176227_L.func_177621_b()); }
    public Block(Material m, net.minecraft.block.material.MapColor c) { this(m); }
    protected BlockStateContainer func_180661_e() { return new BlockStateContainer(this); }
    public BlockStateContainer func_176194_O() { return field_176227_L; } protected final void func_180632_j(IBlockState s) { field_176228_M = s; } public final IBlockState func_176223_P() { return field_176228_M; }
    public Material func_149688_o(IBlockState s) { return field_149764_J; }
    public int func_176201_c(IBlockState s) { return 0; } public IBlockState func_176203_a(int m) { return func_176223_P(); } public IBlockState func_176221_a(IBlockState s, IBlockAccess w, BlockPos p) { return s; }
    public Block func_149672_a(SoundType s) { field_149762_H = s; return this; } public SoundType func_185467_w() { return field_149762_H; }
    public Block func_149713_g(int o) { return this; } public Block func_149715_a(float l) { field_149784_t = (int) (15 * l); return this; } public Block func_149752_b(float r) { field_149781_w = r * 3; return this; }
    public Block func_149711_c(float h) { field_149782_v = h; if (field_149781_w < h * 5) field_149781_w = h * 5; return this; } public Block func_149722_s() { return func_149711_c(-1); } public Block func_149675_a(boolean b) { field_149789_z = b; return this; }
    public int func_149750_m(IBlockState s) { return field_149784_t; } public int getLightValue(IBlockState s, IBlockAccess w, BlockPos p) { return func_149750_m(s); }
    public boolean func_149662_c(IBlockState s) { return true; } public boolean func_149686_d(IBlockState s) { return true; } public EnumBlockRenderType func_149645_b(IBlockState s) { return EnumBlockRenderType.MODEL; } public BlockRenderLayer func_180664_k() { return BlockRenderLayer.SOLID; }
    public boolean func_176205_b(IBlockAccess w, BlockPos p) { return !field_149764_J.func_76230_c(); }
    public AxisAlignedBB func_185496_a(IBlockState s, IBlockAccess w, BlockPos p) { return field_185505_j; } public AxisAlignedBB func_180646_a(IBlockState s, IBlockAccess w, BlockPos p) { return s.func_185900_c(w, p); } public AxisAlignedBB func_180640_a(IBlockState s, World w, BlockPos p) { return s.func_185900_c(w, p); }
    public void func_185477_a(IBlockState s, World w, BlockPos p, AxisAlignedBB e, List<AxisAlignedBB> l, Entity en, boolean b) { AxisAlignedBB a = func_180646_a(s, w, p); if (a != null) l.add(a); }
    public int func_149745_a(Random r) { return 1; } public Item func_180660_a(IBlockState s, Random r, int f) { return Item.func_150898_a(this); } public int func_180651_a(IBlockState s) { return 0; }
    public IBlockState func_180642_a(World w, BlockPos p, EnumFacing f, float x, float y, float z, int m, EntityLivingBase e) { return func_176203_a(m); } public IBlockState getStateForPlacement(World w, BlockPos p, EnumFacing f, float x, float y, float z, int m, EntityLivingBase e, EnumHand h) { return func_180642_a(w, p, f, x, y, z, m, e); }
    public void func_180633_a(World w, BlockPos p, IBlockState s, EntityLivingBase e, ItemStack i) { } public void func_176213_c(World w, BlockPos p, IBlockState s) { } public void func_180663_b(World w, BlockPos p, IBlockState s) { }
    public boolean func_180639_a(World w, BlockPos p, IBlockState s, EntityPlayer e, EnumHand h, EnumFacing f, float x, float y, float z) { return false; }
    public Block func_149663_c(String n) { field_149770_b = n; return this; } public String func_149739_a() { return "tile." + field_149770_b; }
    public Block func_149647_a(CreativeTabs t) { field_149772_a = t; return this; } public CreativeTabs func_149708_J() { return field_149772_a; }
    public void setHarvestLevel(String t, int l) { tool = t; toolLevel = l; }
    public boolean hasTileEntity(IBlockState s) { return this instanceof ITileEntityProvider; } public TileEntity createTileEntity(World w, IBlockState s) { return this instanceof ITileEntityProvider t ? t.func_149915_a(w, func_176201_c(s)) : null; }
    public float field(char c) { return c == 'h' ? field_149782_v : c == 'r' ? field_149781_w : field_149765_K; } public SoundType sound() { return field_149762_H; } public boolean ticks() { return field_149789_z; }
}
