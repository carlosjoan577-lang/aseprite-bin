package net.minecraftforge.fml.common.registry;
import net.minecraft.entity.Entity;
import net.minecraft.util.ResourceLocation;
import java.util.*;
public class EntityRegistry { public static final Map<Class<?>, Object[]> ALL = new LinkedHashMap<>(); public static void registerModEntity(ResourceLocation r, Class<? extends Entity> c, String n, int id, Object m, int t, int f, boolean v) { ALL.put(c, new Object[]{r, n, null, null}); } public static void registerModEntity(ResourceLocation r, Class<? extends Entity> c, String n, int id, Object m, int t, int f, boolean v, int a, int b) { ALL.put(c, new Object[]{r, n, a, b}); } public static void registerEgg(ResourceLocation r, int a, int b) { for (Object[] o : ALL.values()) if (o[0].equals(r)) { o[2] = a; o[3] = b; } } }
