package net.minecraft.client.renderer.entity;
import net.minecraft.entity.Entity;
import net.minecraft.util.ResourceLocation;
public abstract class Render<T extends Entity> {
    protected final RenderManager field_76990_c; protected float field_76989_e, field_76987_f = 1;
    protected Render(RenderManager m) { field_76990_c = m; }
    public void func_76986_a(T e, double x, double y, double z, float yaw, float p) { }
    protected abstract ResourceLocation func_110775_a(T e);
    protected boolean func_180548_c(T e) { ResourceLocation r = func_110775_a(e); if (r == null) return false; func_110776_a(r); return true; }
    public void func_110776_a(ResourceLocation r) { baker.GL.tex = String.valueOf(r); }
    public RenderManager func_177068_d() { return field_76990_c; }
    public float shadow() { return field_76989_e; }
    public ResourceLocation texture(T e) { return func_110775_a(e); }
}
