package net.minecraft.client.model;
import java.util.*;
import net.minecraft.entity.*;
public class ModelBase {
    public float field_78095_p; public boolean field_78093_q, field_78091_s = true; public List<ModelRenderer> field_78092_r = new ArrayList<>();
    private final Map<String, TextureOffset> field_78094_a = new HashMap<>(); public int field_78090_t = 64, field_78089_u = 32;
    public void func_78088_a(Entity e, float a, float b, float c, float d, float f, float s) { }
    public void func_78087_a(float a, float b, float c, float d, float f, float s, Entity e) { }
    public void func_78086_a(EntityLivingBase e, float a, float b, float p) { }
    protected void func_78085_a(String n, int x, int y) { field_78094_a.put(n, new TextureOffset(x, y)); }
    public TextureOffset func_78084_a(String n) { return field_78094_a.get(n); }
    public void func_178686_a(ModelBase m) { field_78095_p = m.field_78095_p; field_78093_q = m.field_78093_q; field_78091_s = m.field_78091_s; }
}
