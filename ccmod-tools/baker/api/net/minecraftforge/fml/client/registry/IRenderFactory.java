package net.minecraftforge.fml.client.registry;
public interface IRenderFactory<T extends net.minecraft.entity.Entity> { net.minecraft.client.renderer.entity.Render<? super T> createRenderFor(net.minecraft.client.renderer.entity.RenderManager m); }
