package cc112.net.minecraft.util;

import cc112.net.minecraft.entity.EntityLivingBase;

public class DamageSource {
    public final String field_76373_n;
    private boolean bypassesArmor;
    private EntityLivingBase attacker;
    public DamageSource(String type) { this.field_76373_n = type; }
    public DamageSource func_76348_h() { bypassesArmor = true; return this; }             // setDamageBypassesArmor
    public DamageSource func_76358_a(EntityLivingBase e) { attacker = e; return this; }  // (bridge for mob attacks)
    public boolean func_76363_c() { return bypassesArmor; }
    public EntityLivingBase func_76346_g_() { return attacker; }
}
