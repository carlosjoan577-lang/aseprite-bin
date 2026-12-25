package net.minecraftforge.fml.client.registry;
import java.util.*;
public class RenderingRegistry { public static final Map<Class<?>, Object> ALL = new LinkedHashMap<>(); public static void registerEntityRenderingHandler(Class<? extends net.minecraft.entity.Entity> c, IRenderFactory<?> f) { ALL.put(c, f); } public static void registerEntityRenderingHandler(Class<? extends net.minecraft.entity.Entity> c, net.minecraft.client.renderer.entity.Render<?> r) { ALL.put(c, r); } }
