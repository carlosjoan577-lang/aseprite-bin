package net.minecraft.util;
public class ResourceLocation implements Comparable<ResourceLocation> {
    protected final String field_110626_a, field_110625_b;
    public ResourceLocation(String s) { int i = s.indexOf(':'); field_110626_a = (i > 0 ? s.substring(0, i) : "minecraft").toLowerCase(); field_110625_b = s.substring(i + 1).toLowerCase(); }
    public ResourceLocation(String d, String p) { field_110626_a = d == null || d.isEmpty() ? "minecraft" : d.toLowerCase(); field_110625_b = p.toLowerCase(); }
    public String func_110623_a() { return field_110625_b; } public String func_110624_b() { return field_110626_a; }
    @Override public String toString() { return field_110626_a + ":" + field_110625_b; }
    @Override public boolean equals(Object o) { return o instanceof ResourceLocation r && r.toString().equals(toString()); }
    @Override public int hashCode() { return toString().hashCode(); } @Override public int compareTo(ResourceLocation o) { return toString().compareTo(o.toString()); }
}
