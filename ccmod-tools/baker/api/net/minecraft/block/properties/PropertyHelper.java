package net.minecraft.block.properties;
import java.util.*;
public class PropertyHelper<T extends Comparable<T>> implements IProperty<T> {
    final String n; final List<T> v; protected PropertyHelper(String n, Collection<T> v) { this.n = n; this.v = new ArrayList<>(v); }
    public String func_177701_a() { return n; } public Collection<T> func_177700_c() { return v; } public String func_177702_a(T x) { return x instanceof net.minecraft.util.IStringSerializable s ? s.func_176610_l() : String.valueOf(x).toLowerCase(); }
    @Override public boolean equals(Object o) { return o instanceof PropertyHelper<?> p && p.n.equals(n) && p.v.equals(v); } @Override public int hashCode() { return n.hashCode() * 31 + v.hashCode(); }
}
