package cc112.net.minecraft.creativetab;

import cc112.net.minecraft.item.ItemStack;

/** 1.12.2 CreativeTabs. Subclasses override func_78016_d (the icon stack). */
public abstract class CreativeTabs {
    public static final CreativeTabs[] field_78032_a = new CreativeTabs[16];
    public static final CreativeTabs field_78030_b = new CreativeTabs(0, "buildingBlocks") { public ItemStack func_78016_d() { return ItemStack.field_190927_a; } };
    private static int nextId = 12;
    private final int index;
    private final String label;
    public CreativeTabs(int index, String label) { this.index = index; this.label = label; }
    public CreativeTabs(String label) { this(nextId++, label); }
    public static int getNextID() { return nextId++; }
    public int func_78021_a() { return index; }
    public String func_78013_b() { return label; }
    public abstract ItemStack func_78016_d();
}
