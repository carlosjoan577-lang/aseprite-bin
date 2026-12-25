package net.minecraft.item;
import net.minecraft.block.Block;
public class ItemStack {
    public static final ItemStack field_190927_a = new ItemStack((Item) null); private final Item i; private int n, d; public ItemStack(Item i) { this(i, 1, 0); } public ItemStack(Item i, int n) { this(i, n, 0); } public ItemStack(Item i, int n, int d) { this.i = i; this.n = n; this.d = d; } public ItemStack(Block b) { this(Item.func_150898_a(b)); } public ItemStack(Block b, int n) { this(Item.func_150898_a(b), n); } public ItemStack(Block b, int n, int d) { this(Item.func_150898_a(b), n, d); }
    public Item func_77973_b() { return i; } public int func_190916_E() { return n; } public int func_77952_i() { return d; } public boolean func_190926_b() { return i == null || n <= 0; }
}
