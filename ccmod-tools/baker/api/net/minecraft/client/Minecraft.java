package net.minecraft.client;
import java.io.*;
import net.minecraft.client.renderer.entity.RenderManager;
import net.minecraft.client.renderer.texture.TextureManager;
import net.minecraft.client.resources.*;
public class Minecraft {
    private static final Minecraft I = new Minecraft(); private final TextureManager tm = new TextureManager(); private final RenderManager rm = new RenderManager();
    public net.minecraft.client.settings.GameSettings field_71474_y = new net.minecraft.client.settings.GameSettings(); public net.minecraft.client.entity.EntityPlayerSP field_71439_g; public File field_71412_D = new File(".");
    public net.minecraft.world.World field_71441_e = net.minecraft.world.World.CLIENT;
    public static Minecraft func_71410_x() { return I; }
    public TextureManager func_110434_K() { return tm; } public RenderManager func_175598_ae() { return rm; }
    public IResourceManager func_110442_L() { return r -> { InputStream in = Minecraft.class.getClassLoader().getResourceAsStream("assets/" + r.func_110624_b() + "/" + r.func_110623_a()); if (in == null) throw new FileNotFoundException(r.toString()); return () -> in; }; }
}
