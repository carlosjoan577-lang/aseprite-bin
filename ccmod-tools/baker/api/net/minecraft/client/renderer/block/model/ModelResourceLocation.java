package net.minecraft.client.renderer.block.model;
import net.minecraft.util.ResourceLocation;
public class ModelResourceLocation extends ResourceLocation { final String v; public ModelResourceLocation(ResourceLocation r, String v) { super(r.toString()); this.v = v; } public ModelResourceLocation(String r, String v) { super(r); this.v = v; } @Override public String toString() { return super.toString() + "#" + v; } }
