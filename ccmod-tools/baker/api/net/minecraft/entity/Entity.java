package net.minecraft.entity;
import java.util.*;
import net.minecraft.block.Block;
import net.minecraft.util.*;
import net.minecraft.util.math.*;
import net.minecraft.world.World;
public abstract class Entity {
    public World field_70170_p; public double field_70165_t, field_70163_u, field_70161_v, field_70169_q, field_70167_r, field_70166_s, field_70159_w, field_70181_x, field_70179_y; public float field_70177_z, field_70125_A, field_70126_B, field_70127_C, field_70130_N = .6f, field_70131_O = 1.8f, field_70138_W; public boolean field_70128_L, field_70122_E = true; public int field_70173_aa; protected Random field_70146_Z = new Random(0); protected boolean field_70178_ae; public int hurtTimes; public float hurtAmount;
    public final List<String> played = new ArrayList<>(); protected net.minecraft.network.datasync.EntityDataManager field_70180_af = new net.minecraft.network.datasync.EntityDataManager(this);
    public Entity(World w) { field_70170_p = w; } protected void func_70088_a() { } protected void func_70105_a(float w, float h) { field_70130_N = w; field_70131_O = h; } public World func_130014_f_() { return field_70170_p; }
    public void func_70071_h_() { ++field_70173_aa; } public boolean func_70097_a(DamageSource s, float a) { hurtTimes++; hurtAmount = a; return true; } public void func_184185_a(SoundEvent s, float v, float p) { if (s != null) played.add(s.func_187503_a() + "|" + v + "|" + p); } protected void func_180429_a(BlockPos p, Block b) { }
    public void func_70106_y() { field_70128_L = true; } public Entity func_184187_bx() { return null; } public boolean func_184218_aH() { return false; } public Entity riding; public boolean func_184220_m(Entity e) { riding = e; return true; } public List<Entity> func_184188_bt() { return new ArrayList<>(); } public void func_70107_b(double x, double y, double z) { field_70165_t = x; field_70163_u = y; field_70161_v = z; } public void func_70012_b(double x, double y, double z, float a, float b) { func_70107_b(x, y, z); }
    public boolean func_70027_ad() { return false; } public boolean func_70090_H() { return false; } public AxisAlignedBB func_174813_aQ() { double h = field_70130_N / 2; return new AxisAlignedBB(field_70165_t - h, field_70163_u, field_70161_v - h, field_70165_t + h, field_70163_u + field_70131_O, field_70161_v + h); } public EnumFacing func_174811_aO() { return EnumFacing.func_176733_a(field_70177_z); }
    public boolean fireImmune() { return field_70178_ae; } public void step() { func_180429_a(BlockPos.field_177992_a, net.minecraft.init.Blocks.field_150350_a); } public float eye() { return func_70047_e(); } public float func_70047_e() { return field_70131_O * .85f; } public int func_145782_y() { return 1; } public boolean func_70093_af() { return false; } public boolean func_82150_aj() { return false; } public boolean func_70089_S() { return !field_70128_L; }
}
