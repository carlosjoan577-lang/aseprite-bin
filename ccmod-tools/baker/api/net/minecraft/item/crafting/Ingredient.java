package net.minecraft.item.crafting;
import net.minecraft.item.*;
public class Ingredient { public ItemStack[] of; public static Ingredient func_193367_a(Item i) { return func_193369_a(new ItemStack(i)); } public static Ingredient func_193369_a(ItemStack... s) { Ingredient g = new Ingredient(); g.of = s; return g; } }
