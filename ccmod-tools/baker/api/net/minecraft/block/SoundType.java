package net.minecraft.block;
public class SoundType {
    public final String name; SoundType(String n) { name = n; } private static SoundType s(String n) { return new SoundType(n); }
    public static final SoundType field_185848_a = s("wood"), field_185849_b = s("gravel"), field_185850_c = s("grass"), field_185851_d = s("stone"), field_185852_e = s("metal"), field_185853_f = s("glass"), field_185854_g = s("cloth"), field_185855_h = s("sand"), field_185856_i = s("snow"), field_185857_j = s("ladder"), field_185858_k = s("anvil"), field_185859_l = s("slime");
}
