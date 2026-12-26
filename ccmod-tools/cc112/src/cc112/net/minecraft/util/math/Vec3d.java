package cc112.net.minecraft.util.math;

public class Vec3d {
    public static final Vec3d field_186680_a = new Vec3d(0, 0, 0);
    public final double field_72450_a, field_72448_b, field_72449_c;
    public Vec3d(double x, double y, double z) {
        field_72450_a = x == -0.0D ? 0.0D : x; field_72448_b = y == -0.0D ? 0.0D : y; field_72449_c = z == -0.0D ? 0.0D : z;
    }
    public Vec3d func_72441_c(double x, double y, double z) { return new Vec3d(field_72450_a + x, field_72448_b + y, field_72449_c + z); }
    public double func_72436_e(Vec3d v) { double a = v.field_72450_a - field_72450_a, b = v.field_72448_b - field_72448_b, c = v.field_72449_c - field_72449_c; return a * a + b * b + c * c; }
    public double func_72438_d(Vec3d v) { return Math.sqrt(func_72436_e(v)); }
    public String toString() { return "(" + field_72450_a + ", " + field_72448_b + ", " + field_72449_c + ")"; }
}
