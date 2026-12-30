package net.minecraft.entity.player;
import net.minecraft.entity.*;
import net.minecraft.world.World;
public class EntityPlayer extends EntityLivingBase { public PlayerCapabilities field_71075_bZ = new PlayerCapabilities(); public EntityPlayer() { this(World.SERVER); } public EntityPlayer(World w) { super(w); } }
