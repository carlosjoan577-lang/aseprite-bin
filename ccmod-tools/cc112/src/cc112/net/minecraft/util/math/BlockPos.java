package cc112.net.minecraft.util.math;

import java.util.ArrayList;
import java.util.List;

public class BlockPos extends Vec3i {
    public static final BlockPos field_177992_a = new BlockPos(0, 0, 0);
    public BlockPos(int x, int y, int z) { super(x, y, z); }
    public BlockPos(double x, double y, double z) { this(MathHelper.func_76128_c(x), MathHelper.func_76128_c(y), MathHelper.func_76128_c(z)); }
    public BlockPos(cc112.net.minecraft.entity.Entity e) { this(e.field_70165_t, e.field_70163_u, e.field_70161_v); }
    public BlockPos(Vec3d v) { this(v.field_72450_a, v.field_72448_b, v.field_72449_c); }
    public BlockPos func_177982_a(int x, int y, int z) { return (x | y | z) == 0 ? this : new BlockPos(func_177958_n() + x, func_177956_o() + y, func_177952_p() + z); }
    public BlockPos func_177984_a() { return func_177982_a(0, 1, 0); }
    public BlockPos func_177977_b() { return func_177982_a(0, -1, 0); }
    public static Iterable<BlockPos> func_177980_a(BlockPos a, BlockPos b) {
        int x0 = Math.min(a.func_177958_n(), b.func_177958_n()), y0 = Math.min(a.func_177956_o(), b.func_177956_o()), z0 = Math.min(a.func_177952_p(), b.func_177952_p());
        int x1 = Math.max(a.func_177958_n(), b.func_177958_n()), y1 = Math.max(a.func_177956_o(), b.func_177956_o()), z1 = Math.max(a.func_177952_p(), b.func_177952_p());
        List<BlockPos> l = new ArrayList<BlockPos>();
        for (int y = y0; y <= y1; y++) for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) l.add(new BlockPos(x, y, z));
        return l;
    }
}
