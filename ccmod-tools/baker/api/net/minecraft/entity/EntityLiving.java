package net.minecraft.entity;
import net.minecraft.entity.ai.*;
import net.minecraft.util.*;
import net.minecraft.world.World;
public abstract class EntityLiving extends EntityLivingBase {
    public int field_70728_aV = 0; public final EntityAITasks field_70714_bg = new EntityAITasks(), field_70715_bh = new EntityAITasks(); protected EntityMoveHelper field_70765_h; protected net.minecraft.pathfinding.PathNavigate field_70699_by; private EntityLivingBase target;
    public EntityLiving(World w) { super(w); func_184651_r(); } protected void func_184651_r() { } protected SoundEvent func_184639_G() { return null; } public int func_70627_aG() { return 80; } @Override protected void func_110147_ax() { super.func_110147_ax(); func_110148_a(SharedMonsterAttributes.field_111265_b).func_111128_a(16); } public EntityLivingBase func_70638_az() { return target; } public void func_70624_b(EntityLivingBase e) { target = e; } protected ResourceLocation func_184647_J() { return null; } public ResourceLocation loot() { return func_184647_J(); }
}
