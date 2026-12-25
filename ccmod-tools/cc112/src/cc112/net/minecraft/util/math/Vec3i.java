package cc112.net.minecraft.util.math;

public class Vec3i implements Comparable<Vec3i> {
    private final int x, y, z;
    public Vec3i(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public int func_177958_n() { return x; }
    public int func_177956_o() { return y; }
    public int func_177952_p() { return z; }
    public boolean equals(Object o) {
        if (this == o) return true;
        if (!(o instanceof Vec3i)) return false;
        Vec3i v = (Vec3i) o; return x == v.x && y == v.y && z == v.z;
    }
    public int hashCode() { return (y + z * 31) * 31 + x; }
    public int compareTo(Vec3i v) { return y == v.y ? (z == v.z ? x - v.x : z - v.z) : y - v.y; }
    public String toString() { return "(" + x + ", " + y + ", " + z + ")"; }
}
