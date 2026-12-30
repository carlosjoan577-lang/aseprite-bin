package net.minecraft.util.math;
public class Vec3d {
    public final double field_72450_a, field_72448_b, field_72449_c; public static final Vec3d field_186680_a = new Vec3d(0, 0, 0);
    public Vec3d(double x, double y, double z) { field_72450_a = x; field_72448_b = y; field_72449_c = z; }
    public Vec3d func_72441_c(double x, double y, double z) { return new Vec3d(field_72450_a + x, field_72448_b + y, field_72449_c + z); } public Vec3d func_178788_d(Vec3d o) { return func_72441_c(-o.field_72450_a, -o.field_72448_b, -o.field_72449_c); }
    public double func_72436_e(Vec3d o) { Vec3d d = func_178788_d(o); return d.field_72450_a * d.field_72450_a + d.field_72448_b * d.field_72448_b + d.field_72449_c * d.field_72449_c; }
}
