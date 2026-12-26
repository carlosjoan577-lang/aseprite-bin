package net.minecraftforge.client.model;
import java.util.*;
import net.minecraft.client.renderer.block.model.ModelResourceLocation;
import net.minecraft.item.Item;
public class ModelLoader { public static final Map<Item, String> ALL = new LinkedHashMap<>(); public static void setCustomModelResourceLocation(Item i, int m, ModelResourceLocation r) { if (m == 0) ALL.put(i, r.toString()); } }
