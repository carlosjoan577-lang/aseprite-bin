package cc112.net.minecraft.util;

/** 1.12.2 ResourceLocation (domain:path). */
public class ResourceLocation implements Comparable<ResourceLocation> {
    protected final String resourceDomain;
    protected final String resourcePath;

    public ResourceLocation(String full) {
        int i = full.indexOf(':');
        if (i < 0) { resourceDomain = "minecraft"; resourcePath = full.toLowerCase(); }
        else { resourceDomain = (i == 0 ? "minecraft" : full.substring(0, i)).toLowerCase(); resourcePath = full.substring(i + 1).toLowerCase(); }
    }
    public ResourceLocation(String domain, String path) {
        resourceDomain = (domain == null || domain.isEmpty() ? "minecraft" : domain).toLowerCase();
        resourcePath = path.toLowerCase();
    }
    public String func_110623_a() { return resourcePath; }
    public String func_110624_b() { return resourceDomain; }
    public String toString() { return resourceDomain + ':' + resourcePath; }
    public boolean equals(Object o) {
        if (this == o) return true;
        if (!(o instanceof ResourceLocation)) return false;
        ResourceLocation r = (ResourceLocation) o;
        return resourceDomain.equals(r.resourceDomain) && resourcePath.equals(r.resourcePath);
    }
    public int hashCode() { return 31 * resourceDomain.hashCode() + resourcePath.hashCode(); }
    public int compareTo(ResourceLocation o) {
        int c = resourcePath.compareTo(o.resourcePath);
        return c != 0 ? c : resourceDomain.compareTo(o.resourceDomain);
    }
    /** Bridge to the console 1.16 layer. */
    public net.minecraft.util.ResourceLocation to116() { return new net.minecraft.util.ResourceLocation(resourceDomain + ":" + resourcePath); }
    public static ResourceLocation from116(net.minecraft.util.ResourceLocation r) { return r == null ? null : new ResourceLocation(r.toString()); }
}
