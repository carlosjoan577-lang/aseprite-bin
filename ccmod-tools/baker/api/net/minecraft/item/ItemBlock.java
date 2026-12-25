package net.minecraft.item;
import net.minecraft.block.Block;
public class ItemBlock extends Item { public final Block field_150939_a; public ItemBlock(Block b) { field_150939_a = b; OF.put(b, this); } public Block func_179223_d() { return field_150939_a; } @Override public String func_77658_a() { return field_150939_a.func_149739_a(); } }
