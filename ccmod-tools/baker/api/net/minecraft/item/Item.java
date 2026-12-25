package net.minecraft.item;
import java.util.*;
import net.minecraft.block.Block;
import net.minecraft.creativetab.CreativeTabs;
public class Item extends net.minecraftforge.registries.IForgeRegistryEntry.Impl<Item> {
    static final Map<Block, Item> OF = new HashMap<>(); protected int field_77777_bU = 64; private int field_77699_b; protected boolean field_77789_bW; private String field_77774_bZ; private CreativeTabs field_77701_a; public Item field_77700_c;
    public Item func_77625_d(int n) { field_77777_bU = n; return this; } public int func_77639_j() { return field_77777_bU; } public Item func_77656_e(int n) { field_77699_b = n; return this; } public int func_77612_l() { return field_77699_b; } public Item func_77627_a(boolean b) { return this; } public Item func_77664_n() { field_77789_bW = true; return this; } public boolean func_77662_d() { return field_77789_bW; }
    public Item func_77655_b(String s) { field_77774_bZ = s; return this; } public String func_77658_a() { return "item." + field_77774_bZ; } public Item func_77637_a(CreativeTabs t) { field_77701_a = t; return this; } public CreativeTabs func_77640_w() { return field_77701_a; }
    public static Item func_150898_a(Block b) { return OF.computeIfAbsent(b, k -> { Item i = new ItemBlock(k); if (k.getRegistryName() != null) i.setRegistryName(k.getRegistryName()); return i; }); }
}
