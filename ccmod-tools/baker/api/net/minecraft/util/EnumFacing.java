package net.minecraft.util;
import java.util.*;
import net.minecraft.util.math.MathHelper;
public enum EnumFacing implements IStringSerializable {
    DOWN(1, -1, 0, -1, 0), UP(0, -1, 0, 1, 0), NORTH(3, 2, 0, 0, -1), SOUTH(2, 0, 0, 0, 1), WEST(5, 1, -1, 0, 0), EAST(4, 3, 1, 0, 0);
    public static final EnumFacing[] field_82609_l = values(), field_176754_o = {SOUTH, WEST, NORTH, EAST};
    private final int op, h, x, y, z;
    EnumFacing(int op, int h, int x, int y, int z) { this.op = op; this.h = h; this.x = x; this.y = y; this.z = z; }
    public int func_176745_a() { return ordinal(); } public int func_176736_b() { return h; } public EnumFacing func_176734_d() { return values()[op]; }
    public int func_82601_c() { return x; } public int func_96559_d() { return y; } public int func_82599_e() { return z; }
    public EnumFacing func_176746_e() { return h < 0 ? this : field_176754_o[(h + 1) & 3]; } public EnumFacing func_176735_f() { return h < 0 ? this : field_176754_o[(h + 3) & 3]; }
    public Axis func_176740_k() { return x != 0 ? Axis.X : y != 0 ? Axis.Y : Axis.Z; }
    public float func_185119_l() { return (h & 3) * 90; }
    public static EnumFacing func_176731_b(int i) { return field_176754_o[Math.abs(i % 4)]; } public static EnumFacing func_82600_a(int i) { return field_82609_l[Math.abs(i % 6)]; }
    public static EnumFacing func_176733_a(double a) { return func_176731_b(MathHelper.func_76128_c(a / 90 + .5) & 3); }
    public String func_176610_l() { return name().toLowerCase(); } public String func_176742_j() { return func_176610_l(); } @Override public String toString() { return func_176610_l(); }
    public enum Axis implements IStringSerializable { X, Y, Z; public String func_176610_l() { return name().toLowerCase(); } @Override public String toString() { return func_176610_l(); } }
    public enum Plane implements com.google.common.base.Predicate<EnumFacing>, Iterable<EnumFacing> {
        HORIZONTAL, VERTICAL;
        public EnumFacing[] func_179516_a() { return this == HORIZONTAL ? new EnumFacing[]{NORTH, EAST, SOUTH, WEST} : new EnumFacing[]{UP, DOWN}; }
        public boolean apply(EnumFacing f) { return f != null && (f.h >= 0) == (this == HORIZONTAL); } public Iterator<EnumFacing> iterator() { return Arrays.asList(func_179516_a()).iterator(); }
    }
}
