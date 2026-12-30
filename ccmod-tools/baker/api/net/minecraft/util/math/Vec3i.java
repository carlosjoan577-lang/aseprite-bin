package net.minecraft.util.math;
public class Vec3i {
    protected int x, y, z; public Vec3i(int x, int y, int z) { this.x = x; this.y = y; this.z = z; } public int func_177958_n() { return x; } public int func_177956_o() { return y; } public int func_177952_p() { return z; }
    @Override public boolean equals(Object o) { return o instanceof Vec3i v && v.x == x && v.y == y && v.z == z; } @Override public int hashCode() { return (y + z * 31) * 31 + x; }
}
