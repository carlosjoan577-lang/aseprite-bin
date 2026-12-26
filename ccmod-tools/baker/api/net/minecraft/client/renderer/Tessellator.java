package net.minecraft.client.renderer;
public class Tessellator {
    private static final Tessellator I = new Tessellator(); private final BufferBuilder b = new BufferBuilder();
    public static Tessellator func_178181_a() { return I; }
    public BufferBuilder func_178180_c() { return b; }
    public void func_78381_a() { b.flush(); }
}
