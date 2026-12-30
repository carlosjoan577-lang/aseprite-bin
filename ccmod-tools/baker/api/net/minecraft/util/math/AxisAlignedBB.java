package net.minecraft.util.math;
public class AxisAlignedBB {
    public final double field_72340_a, field_72338_b, field_72339_c, field_72336_d, field_72337_e, field_72334_f;
    public AxisAlignedBB(double a, double b, double c, double d, double e, double f) { field_72340_a = Math.min(a, d); field_72338_b = Math.min(b, e); field_72339_c = Math.min(c, f); field_72336_d = Math.max(a, d); field_72337_e = Math.max(b, e); field_72334_f = Math.max(c, f); }
    public AxisAlignedBB(BlockPos p) { this(p.x, p.y, p.z, p.x + 1, p.y + 1, p.z + 1); }
    public AxisAlignedBB func_72314_b(double x, double y, double z) { return new AxisAlignedBB(field_72340_a - x, field_72338_b - y, field_72339_c - z, field_72336_d + x, field_72337_e + y, field_72334_f + z); } public AxisAlignedBB func_72321_a(double x, double y, double z) { return func_72314_b(x, y, z); } public AxisAlignedBB func_186662_g(double d) { return func_72314_b(d, d, d); }
    public AxisAlignedBB func_72317_d(double x, double y, double z) { return new AxisAlignedBB(field_72340_a + x, field_72338_b + y, field_72339_c + z, field_72336_d + x, field_72337_e + y, field_72334_f + z); }
}
