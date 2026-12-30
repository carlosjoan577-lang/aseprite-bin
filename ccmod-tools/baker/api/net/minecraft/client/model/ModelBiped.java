package net.minecraft.client.model;
import net.minecraft.entity.Entity;
import net.minecraft.util.math.MathHelper;
public class ModelBiped extends ModelBase {
    public ModelRenderer field_78116_c, field_178720_f, field_78115_e, field_178723_h, field_178724_i, field_178721_j, field_178722_k; public boolean field_78117_n;
    public ModelBiped() { this(0); } public ModelBiped(float s) { this(s, 0, 64, 32); }
    public ModelBiped(float s, float y, int w, int h) {
        field_78090_t = w; field_78089_u = h;
        field_78116_c = p(0, 0, 0, y, 0); field_78116_c.func_78790_a(-4, -8, -4, 8, 8, 8, s); field_178720_f = p(32, 0, 0, y, 0); field_178720_f.func_78790_a(-4, -8, -4, 8, 8, 8, s + .5f);
        field_78115_e = p(16, 16, 0, y, 0); field_78115_e.func_78790_a(-4, 0, -2, 8, 12, 4, s); field_178723_h = p(40, 16, -5, 2 + y, 0); field_178723_h.func_78790_a(-3, -2, -2, 4, 12, 4, s);
        field_178724_i = new ModelRenderer(this, 40, 16); field_178724_i.field_78809_i = true; field_178724_i.func_78790_a(-1, -2, -2, 4, 12, 4, s); field_178724_i.func_78793_a(5, 2 + y, 0);
        field_178721_j = p(0, 16, -1.9f, 12 + y, 0); field_178721_j.func_78790_a(-2, 0, -2, 4, 12, 4, s);
        field_178722_k = new ModelRenderer(this, 0, 16); field_178722_k.field_78809_i = true; field_178722_k.func_78790_a(-2, 0, -2, 4, 12, 4, s); field_178722_k.func_78793_a(1.9f, 12 + y, 0);
    }
    private ModelRenderer p(int u, int v, float x, float y, float z) { ModelRenderer r = new ModelRenderer(this, u, v); r.func_78793_a(x, y, z); return r; }
    @Override public void func_78088_a(Entity e, float a, float b, float c, float d, float f, float s) {
        func_78087_a(a, b, c, d, f, s, e); for (ModelRenderer r : new ModelRenderer[]{field_78116_c, field_78115_e, field_178723_h, field_178724_i, field_178721_j, field_178722_k, field_178720_f}) r.func_78785_a(s);
    }
    @Override public void func_78087_a(float l, float m, float age, float yaw, float pitch, float s, Entity e) {
        field_78116_c.field_78796_g = yaw * 0.017453292f; field_78116_c.field_78795_f = pitch * 0.017453292f;
        field_178723_h.field_78795_f = MathHelper.func_76134_b(l * 0.6662f + 3.1415927f) * m; field_178724_i.field_78795_f = MathHelper.func_76134_b(l * 0.6662f) * m;
        field_178721_j.field_78795_f = MathHelper.func_76134_b(l * 0.6662f) * 1.4f * m; field_178722_k.field_78795_f = MathHelper.func_76134_b(l * 0.6662f + 3.1415927f) * 1.4f * m;
        field_178723_h.field_78808_h = MathHelper.func_76134_b(age * 0.09f) * 0.05f + 0.05f; field_178724_i.field_78808_h = -field_178723_h.field_78808_h;
        field_178723_h.field_78795_f += MathHelper.func_76126_a(age * 0.067f) * 0.05f; field_178724_i.field_78795_f -= MathHelper.func_76126_a(age * 0.067f) * 0.05f;
        ModelRenderer.copy(field_78116_c, field_178720_f);
    }
}
