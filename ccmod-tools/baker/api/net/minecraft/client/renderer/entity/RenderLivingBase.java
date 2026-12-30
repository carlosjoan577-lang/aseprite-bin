package net.minecraft.client.renderer.entity;
import java.util.*;
import net.minecraft.client.model.ModelBase;
import net.minecraft.client.renderer.entity.layers.LayerRenderer;
import net.minecraft.entity.EntityLivingBase;
public abstract class RenderLivingBase<T extends EntityLivingBase> extends Render<T> {
    protected ModelBase field_77045_g; protected List<LayerRenderer<T>> field_177097_h = new ArrayList<>();
    public RenderLivingBase(RenderManager m, ModelBase b, float s) { super(m); field_77045_g = b; field_76989_e = s; }
    public <V extends EntityLivingBase, U extends LayerRenderer<V>> boolean func_177094_a(U l) { return ((List) field_177097_h).add(l); }
    public ModelBase func_177087_b() { return field_77045_g; }
    protected void func_77041_b(T e, float p) { }
    public void pre(T e) { func_77041_b(e, 1); }
    public List<LayerRenderer<T>> layers() { return field_177097_h; }
}
