package net.minecraft.item;
public class ItemFood extends Item { public final int heal; public final float sat; public ItemFood(int h, float s, boolean w) { heal = h; sat = s; } public ItemFood(int h, boolean w) { this(h, .6f, w); } }
