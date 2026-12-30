package net.minecraft.client.renderer.tileentity;
import net.minecraft.tileentity.TileEntity;
import net.minecraft.util.ResourceLocation;
public abstract class TileEntitySpecialRenderer<T extends TileEntity> {
    public void func_192841_a(T te, double x, double y, double z, float p, int d, float a) { }
    protected void func_147499_a(ResourceLocation r) { baker.GL.tex = String.valueOf(r); }
    protected net.minecraft.world.World func_178459_a() { return net.minecraft.world.World.CLIENT; }
}
