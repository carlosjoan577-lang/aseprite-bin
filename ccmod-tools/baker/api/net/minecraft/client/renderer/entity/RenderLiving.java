package net.minecraft.client.renderer.entity;
import net.minecraft.client.model.ModelBase;
import net.minecraft.entity.EntityLiving;
public abstract class RenderLiving<T extends EntityLiving> extends RenderLivingBase<T> { public RenderLiving(RenderManager m, ModelBase b, float s) { super(m, b, s); } }
