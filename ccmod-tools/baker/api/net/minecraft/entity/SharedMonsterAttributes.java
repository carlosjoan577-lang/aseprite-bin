package net.minecraft.entity;
import net.minecraft.entity.ai.attributes.*;
public class SharedMonsterAttributes { private static IAttribute a(String n, double d) { return new RangedAttribute(null, n, d, 0, 2048); }
    public static final IAttribute field_111267_a = a("maxHealth", 20), field_111265_b = a("followRange", 32), field_111266_c = a("knockbackResistance", 0), field_111263_d = a("movementSpeed", .7), field_193334_e = a("flyingSpeed", .4), field_111264_e = a("attackDamage", 2), field_188790_f = a("attackSpeed", 4), field_188791_g = a("armor", 0), field_189429_h = a("armorToughness", 0), field_188792_h = a("luck", 0); }
