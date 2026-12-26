package net.minecraft.client.model;
import baker.GL;
import java.util.*;
import net.minecraft.client.renderer.*;
public class ModelRenderer {
    public float field_78801_a = 64, field_78799_b = 32; private int field_78803_o, field_78813_p;
    public float field_78800_c, field_78797_d, field_78798_e, field_78795_f, field_78796_g, field_78808_h;
    private boolean compiled; private int list; public boolean field_78809_i, field_78806_j = true, field_78807_k;
    public List<ModelBox> field_78804_l = new ArrayList<>(); public List<ModelRenderer> field_78805_m; public final String field_78802_n; private final ModelBase base;
    public float field_82906_o, field_82908_p, field_82907_q;
    public ModelRenderer(ModelBase m, String n) { base = m; m.field_78092_r.add(this); field_78802_n = n; func_78787_b(m.field_78090_t, m.field_78089_u); }
    public ModelRenderer(ModelBase m) { this(m, null); }
    public ModelRenderer(ModelBase m, int u, int v) { this(m); func_78784_a(u, v); }
    public void func_78792_a(ModelRenderer c) { if (field_78805_m == null) field_78805_m = new ArrayList<>(); field_78805_m.add(c); }
    public ModelRenderer func_78784_a(int u, int v) { field_78803_o = u; field_78813_p = v; return this; }
    public ModelRenderer func_78786_a(String n, float x, float y, float z, int a, int b, int c) {
        n = field_78802_n + "." + n; TextureOffset t = base.func_78084_a(n); func_78784_a(t.field_78783_a, t.field_78782_b);
        field_78804_l.add(new ModelBox(this, field_78803_o, field_78813_p, x, y, z, a, b, c, 0).func_78244_a(n)); return this;
    }
    public ModelRenderer func_78789_a(float x, float y, float z, int a, int b, int c) { field_78804_l.add(new ModelBox(this, field_78803_o, field_78813_p, x, y, z, a, b, c, 0)); return this; }
    public ModelRenderer func_178769_a(float x, float y, float z, int a, int b, int c, boolean m) { field_78804_l.add(new ModelBox(this, field_78803_o, field_78813_p, x, y, z, a, b, c, 0, m)); return this; }
    public void func_78790_a(float x, float y, float z, int a, int b, int c, float d) { field_78804_l.add(new ModelBox(this, field_78803_o, field_78813_p, x, y, z, a, b, c, d)); }
    public void func_78793_a(float x, float y, float z) { field_78800_c = x; field_78797_d = y; field_78798_e = z; }
    public ModelRenderer func_78787_b(int w, int h) { field_78801_a = w; field_78799_b = h; return this; }
    public void func_78785_a(float s) { draw(s, true); }
    public void func_78791_b(float s) {
        if (field_78807_k || !field_78806_j) return;
        compile(s); GL.push(); GL.translate(field_78800_c * s, field_78797_d * s, field_78798_e * s); rot(true); GL.call(list); GL.pop();
    }
    private void draw(float s, boolean children) {
        if (field_78807_k || !field_78806_j) return;
        compile(s); GL.push(); GL.translate(field_82906_o, field_82908_p, field_82907_q); func_78794_c(s); GL.call(list);
        if (children && field_78805_m != null) for (ModelRenderer c : field_78805_m) c.func_78785_a(s);
        GL.pop();
    }
    public void func_78794_c(float s) { if (field_78807_k || !field_78806_j) return; GL.translate(field_78800_c * s, field_78797_d * s, field_78798_e * s); rot(false); }
    private void rot(boolean yxz) {
        double x = Math.toDegrees(field_78795_f), y = Math.toDegrees(field_78796_g), z = Math.toDegrees(field_78808_h);
        if (yxz) { if (y != 0) GL.rotate(y, 0, 1, 0); if (x != 0) GL.rotate(x, 1, 0, 0); if (z != 0) GL.rotate(z, 0, 0, 1); }
        else { if (z != 0) GL.rotate(z, 0, 0, 1); if (y != 0) GL.rotate(y, 0, 1, 0); if (x != 0) GL.rotate(x, 1, 0, 0); }
    }
    private void compile(float s) { if (compiled) return; list = GL.genList(); GL.newList(list); for (ModelBox b : field_78804_l) b.func_178780_a(Tessellator.func_178181_a().func_178180_c(), s); GL.endList(); compiled = true; }
    public static void copy(ModelRenderer a, ModelRenderer b) { b.field_78795_f = a.field_78795_f; b.field_78796_g = a.field_78796_g; b.field_78808_h = a.field_78808_h; b.func_78793_a(a.field_78800_c, a.field_78797_d, a.field_78798_e); }
}
