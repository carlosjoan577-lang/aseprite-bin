package net.minecraft.entity;
import net.minecraft.entity.ai.attributes.*;
import net.minecraft.util.*;
import net.minecraft.world.World;
public abstract class EntityLivingBase extends Entity {
    private final AbstractAttributeMap attrs = new AbstractAttributeMap(); public float field_70760_ar, field_70761_aq, field_70759_as, field_70758_at, field_70721_aZ, field_184618_aE, field_184619_aG, field_70733_aJ, field_70732_aI; public int field_70737_aN, field_70738_aO, field_70725_aQ, field_110158_av; public boolean field_82175_bq; protected float health = 20;
    public EntityLivingBase(World w) { super(w); func_70088_a(); func_110147_ax(); health = func_110138_aP(); }
    protected void func_110147_ax() { for (IAttribute a : new IAttribute[]{SharedMonsterAttributes.field_111267_a, SharedMonsterAttributes.field_111266_c, SharedMonsterAttributes.field_111263_d, SharedMonsterAttributes.field_188791_g, SharedMonsterAttributes.field_189429_h}) attrs.func_111150_b(a); }
    public AbstractAttributeMap func_110140_aT() { return attrs; } public IAttributeInstance func_110148_a(IAttribute a) { return attrs.func_111150_b(a); } public float func_110143_aJ() { return health; } public void func_70606_j(float h) { health = h; } public float func_110138_aP() { return (float) func_110148_a(SharedMonsterAttributes.field_111267_a).func_111126_e(); }
    protected SoundEvent func_184601_bQ(DamageSource s) { return null; } protected SoundEvent func_184615_bR() { return null; } protected float func_70599_aP() { return 1; } protected float func_70647_i() { return 1; } public EnumCreatureAttribute func_70668_bt() { return EnumCreatureAttribute.UNDEFINED; } public boolean func_70652_k(Entity e) { return false; } public void func_70636_d() { } protected boolean func_70610_aX() { return health <= 0; } public boolean immobile() { return func_70610_aX(); } protected void func_70619_bc() { } public boolean func_70631_g_() { return false; }
    public String[] sounds() { SoundEvent[] s = {this instanceof EntityLiving l ? l.func_184639_G() : null, func_184601_bQ(new DamageSource("generic")), func_184615_bR()}; String[] r = new String[4]; for (int i = 0; i < 3; i++) if (s[i] != null) r[i] = s[i].func_187503_a() + "|" + func_70599_aP() + "|" + func_70647_i(); played.clear(); step(); r[3] = played.isEmpty() ? null : played.get(0); return r; } public void tickAI() { func_70619_bc(); }
}
