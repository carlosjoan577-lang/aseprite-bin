package net.minecraft.entity.monster;
import net.minecraft.entity.*;
import net.minecraft.util.DamageSource;
import net.minecraft.world.World;
public abstract class EntityMob extends EntityCreature implements IMob { public EntityMob(World w) { super(w); field_70728_aV = 5; } @Override protected void func_110147_ax() { super.func_110147_ax(); func_110140_aT().func_111150_b(SharedMonsterAttributes.field_111264_e); } @Override public boolean func_70652_k(Entity e) { return e.func_70097_a(DamageSource.func_76358_a(this), (float) func_110148_a(SharedMonsterAttributes.field_111264_e).func_111126_e()); } }
