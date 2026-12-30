package net.minecraft.util;
import net.minecraft.entity.*;
public class DamageSource {
    public String field_76373_n; public Entity src; public DamageSource(String t) { field_76373_n = t; }
    public DamageSource func_76348_h() { return this; } public DamageSource func_76361_j() { return this; } public DamageSource func_76359_i() { return this; } public DamageSource func_151518_m() { return this; }
    public static DamageSource func_76358_a(EntityLivingBase e) { DamageSource d = new DamageSource("mob"); d.src = e; return d; } public Entity func_76346_g() { return src; }
}
