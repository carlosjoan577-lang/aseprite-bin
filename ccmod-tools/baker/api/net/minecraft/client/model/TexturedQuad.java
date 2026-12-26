package net.minecraft.client.model;
import net.minecraft.client.renderer.BufferBuilder;
import net.minecraft.client.renderer.Tessellator;
public class TexturedQuad {
    public PositionTextureVertex[] field_78239_a; public int field_78237_b;
    public TexturedQuad(PositionTextureVertex[] v) { field_78239_a = v; field_78237_b = v.length; }
    public TexturedQuad(PositionTextureVertex[] v, int u1, int v1, int u2, int v2, float w, float h) {
        this(v);
        v[0] = v[0].func_78240_a(u2 / w, v1 / h); v[1] = v[1].func_78240_a(u1 / w, v1 / h); v[2] = v[2].func_78240_a(u1 / w, v2 / h); v[3] = v[3].func_78240_a(u2 / w, v2 / h);
    }
    public void func_78235_a() { PositionTextureVertex[] r = new PositionTextureVertex[field_78239_a.length]; for (int i = 0; i < r.length; i++) r[i] = field_78239_a[r.length - i - 1]; field_78239_a = r; }
    public void func_178765_a(BufferBuilder b, float s) {
        b.func_181668_a(7, null);
        for (PositionTextureVertex p : field_78239_a) { b.func_181662_b(p.field_78243_a.field_72450_a * s, p.field_78243_a.field_72448_b * s, p.field_78243_a.field_72449_c * s).func_187315_a(p.field_78241_b, p.field_78242_c); b.func_181675_d(); }
        Tessellator.func_178181_a().func_78381_a();
    }
}
