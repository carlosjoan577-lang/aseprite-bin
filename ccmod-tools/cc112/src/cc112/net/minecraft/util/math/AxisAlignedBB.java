package cc112.net.minecraft.util.math;

public class AxisAlignedBB {
    public final double field_72340_a, field_72338_b, field_72339_c, field_72336_d, field_72337_e, field_72334_f;
    public AxisAlignedBB(double x1, double y1, double z1, double x2, double y2, double z2) {
        field_72340_a = Math.min(x1, x2); field_72338_b = Math.min(y1, y2); field_72339_c = Math.min(z1, z2);
        field_72336_d = Math.max(x1, x2); field_72337_e = Math.max(y1, y2); field_72334_f = Math.max(z1, z2);
    }
    /** expand(x,y,z): grows the box by the given amount in each direction. */
    public AxisAlignedBB func_72314_b(double x, double y, double z) {
        return new AxisAlignedBB(field_72340_a - x, field_72338_b - y, field_72339_c - z, field_72336_d + x, field_72337_e + y, field_72334_f + z);
    }
    /** expand toward the sign of each component (1.12 AxisAlignedBB.expand). */
    public AxisAlignedBB func_72321_a(double x, double y, double z) {
        double a = field_72340_a, b = field_72338_b, c = field_72339_c, d = field_72336_d, e = field_72337_e, f = field_72334_f;
        if (x < 0.0D) a += x; else if (x > 0.0D) d += x;
        if (y < 0.0D) b += y; else if (y > 0.0D) e += y;
        if (z < 0.0D) c += z; else if (z > 0.0D) f += z;
        return new AxisAlignedBB(a, b, c, d, e, f);
    }
    public boolean func_72326_a(AxisAlignedBB o) {
        return o.field_72336_d > field_72340_a && o.field_72340_a < field_72336_d && o.field_72337_e > field_72338_b && o.field_72338_b < field_72337_e && o.field_72334_f > field_72339_c && o.field_72339_c < field_72334_f;
    }
    public AxisAlignedBB func_72317_d(double x, double y, double z) {
        return new AxisAlignedBB(field_72340_a + x, field_72338_b + y, field_72339_c + z, field_72336_d + x, field_72337_e + y, field_72334_f + z);
    }
}
