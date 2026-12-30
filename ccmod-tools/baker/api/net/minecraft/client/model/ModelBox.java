package net.minecraft.client.model;
import net.minecraft.client.renderer.BufferBuilder;
public class ModelBox {
    private final TexturedQuad[] field_78254_i;
    public final float field_78252_a, field_78250_b, field_78251_c, field_78248_d, field_78249_e, field_78246_f; public String field_78247_g;
    public ModelBox(ModelRenderer r, int u, int v, float x, float y, float z, int dx, int dy, int dz, float d) { this(r, u, v, x, y, z, dx, dy, dz, d, r.field_78809_i); }
    public ModelBox(ModelRenderer r, int u, int v, float x, float y, float z, int dx, int dy, int dz, float d, boolean mirror) {
        field_78252_a = x; field_78250_b = y; field_78251_c = z; field_78248_d = x + dx; field_78249_e = y + dy; field_78246_f = z + dz;
        float f = x + dx, f1 = y + dy, f2 = z + dz; x -= d; y -= d; z -= d; f += d; f1 += d; f2 += d;
        if (mirror) { float t = f; f = x; x = t; }
        PositionTextureVertex a = p(x, y, z), b = p(f, y, z), c = p(f, f1, z), e = p(x, f1, z), g = p(x, y, f2), h = p(f, y, f2), i = p(f, f1, f2), j = p(x, f1, f2);
        float w = r.field_78801_a, t = r.field_78799_b;
        field_78254_i = new TexturedQuad[]{
            q(u + dz + dx, v + dz, u + dz + dx + dz, v + dz + dy, w, t, h, b, c, i), q(u, v + dz, u + dz, v + dz + dy, w, t, a, g, j, e),
            q(u + dz, v, u + dz + dx, v + dz, w, t, h, g, a, b), q(u + dz + dx, v + dz, u + dz + dx + dx, v, w, t, c, e, j, i),
            q(u + dz, v + dz, u + dz + dx, v + dz + dy, w, t, b, a, e, c), q(u + dz + dx + dz, v + dz, u + dz + dx + dz + dx, v + dz + dy, w, t, g, h, i, j)};
        if (mirror) for (TexturedQuad k : field_78254_i) k.func_78235_a();
    }
    private static PositionTextureVertex p(float x, float y, float z) { return new PositionTextureVertex(x, y, z, 0, 0); }
    private static TexturedQuad q(int u1, int v1, int u2, int v2, float w, float h, PositionTextureVertex... p) { return new TexturedQuad(p, u1, v1, u2, v2, w, h); }
    public void func_178780_a(BufferBuilder b, float s) { for (TexturedQuad q : field_78254_i) q.func_178765_a(b, s); }
    public ModelBox func_78244_a(String n) { field_78247_g = n; return this; }
}
