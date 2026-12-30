package net.minecraft.util.math;
import net.minecraft.entity.Entity;
import net.minecraft.util.EnumFacing;
import java.util.*;
public class BlockPos extends Vec3i {
    public static final BlockPos field_177992_a = new BlockPos(0, 0, 0); public BlockPos(int x, int y, int z) { super(x, y, z); } public BlockPos(double x, double y, double z) { this(MathHelper.func_76128_c(x), MathHelper.func_76128_c(y), MathHelper.func_76128_c(z)); }
    public BlockPos(Vec3d v) { this(v.field_72450_a, v.field_72448_b, v.field_72449_c); } public BlockPos(Entity e) { this(e.field_70165_t, e.field_70163_u, e.field_70161_v); }
    public BlockPos func_177982_a(int a, int b, int c) { return new BlockPos(x + a, y + b, z + c); } public BlockPos func_177967_a(EnumFacing f, int n) { return func_177982_a(f.func_82601_c() * n, f.func_96559_d() * n, f.func_82599_e() * n); } public BlockPos func_177972_a(EnumFacing f) { return func_177967_a(f, 1); }
    public BlockPos func_177984_a() { return func_177982_a(0, 1, 0); } public BlockPos func_177977_b() { return func_177982_a(0, -1, 0); } public BlockPos func_177978_c() { return func_177982_a(0, 0, -1); } public BlockPos func_177968_d() { return func_177982_a(0, 0, 1); } public BlockPos func_177976_e() { return func_177982_a(-1, 0, 0); } public BlockPos func_177974_f() { return func_177982_a(1, 0, 0); }
    public static Iterable<BlockPos> func_177980_a(BlockPos a, BlockPos b) { List<BlockPos> l = new ArrayList<>(); for (int x = Math.min(a.x, b.x); x <= Math.max(a.x, b.x); x++) for (int y = Math.min(a.y, b.y); y <= Math.max(a.y, b.y); y++) for (int z = Math.min(a.z, b.z); z <= Math.max(a.z, b.z); z++) l.add(new BlockPos(x, y, z)); return l; }
}
