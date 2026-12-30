package net.minecraft.world;
import java.util.*;
import net.minecraft.block.state.IBlockState;
import net.minecraft.entity.Entity;
import net.minecraft.init.Blocks;
import net.minecraft.tileentity.TileEntity;
import net.minecraft.util.*;
import net.minecraft.util.math.*;
public class World implements IBlockAccess {
    public static final World CLIENT = new World(true), SERVER = new World(false); public boolean field_72995_K; public Random field_73012_v = new Random(0); public List<Entity> field_72996_f = new ArrayList<>(), field_73010_i = new ArrayList<>();
    public final Map<BlockPos, IBlockState> blocks = new HashMap<>(); public final Map<BlockPos, TileEntity> tiles = new HashMap<>(); public final List<IBlockState> sets = new ArrayList<>(); public final List<String> sounds = new ArrayList<>(); public boolean day; public long time;
    public World() { } public World(boolean r) { field_72995_K = r; } public void clear() { blocks.clear(); tiles.clear(); sets.clear(); sounds.clear(); }
    public IBlockState func_180495_p(BlockPos p) { IBlockState s = blocks.get(p); return s != null ? s : Blocks.field_150350_a.func_176223_P(); } public TileEntity func_175625_s(BlockPos p) { return tiles.get(p); } public boolean func_175623_d(BlockPos p) { return !blocks.containsKey(p); }
    public boolean func_180501_a(BlockPos p, IBlockState s, int f) { blocks.put(p, s); sets.add(s); return true; } public boolean func_175656_a(BlockPos p, IBlockState s) { return func_180501_a(p, s, 3); } public boolean func_72935_r() { return day; } public boolean func_72838_d(Entity e) { return true; } public long func_82737_E() { return time; } public long func_72820_D() { return time; }
    public void func_184133_a(net.minecraft.entity.player.EntityPlayer e, BlockPos p, SoundEvent s, SoundCategory c, float v, float t) { sounds.add(String.valueOf(s.func_187503_a())); }
}
