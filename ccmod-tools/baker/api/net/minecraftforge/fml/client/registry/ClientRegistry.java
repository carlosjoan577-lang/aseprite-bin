package net.minecraftforge.fml.client.registry;
import java.util.*;
public class ClientRegistry { public static final Map<Class<?>, net.minecraft.client.renderer.tileentity.TileEntitySpecialRenderer> ALL = new LinkedHashMap<>(); public static void bindTileEntitySpecialRenderer(Class<?> c, net.minecraft.client.renderer.tileentity.TileEntitySpecialRenderer r) { ALL.put(c, r); } }
