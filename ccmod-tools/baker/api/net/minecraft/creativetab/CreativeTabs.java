package net.minecraft.creativetab;
public class CreativeTabs {
    public static CreativeTabs[] field_78032_a = new CreativeTabs[12]; private static int n = 12; public final String label; public final int index;
    public static final CreativeTabs field_78030_b = new CreativeTabs(0, "buildingBlocks"), field_78031_c = new CreativeTabs(1, "decorations"), field_78028_d = new CreativeTabs(2, "redstone"), field_78029_e = new CreativeTabs(3, "transportation"), field_78026_f = new CreativeTabs(6, "misc"), field_78039_h = new CreativeTabs(7, "food"), field_78040_i = new CreativeTabs(8, "tools"), field_78037_j = new CreativeTabs(9, "combat"), field_78038_k = new CreativeTabs(10, "brewing"), field_78035_l = field_78026_f;
    public CreativeTabs(String l) { this(getNextID(), l); } public CreativeTabs(int i, String l) { index = i; label = l; } public static int getNextID() { return n++; } public String func_78013_b() { return label; }
    public CreativeTabs func_78025_a(String s) { return this; }
}
