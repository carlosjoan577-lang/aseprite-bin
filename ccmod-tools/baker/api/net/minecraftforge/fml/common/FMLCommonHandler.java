package net.minecraftforge.fml.common;
import net.minecraftforge.fml.relauncher.Side;
public class FMLCommonHandler { private static final FMLCommonHandler I = new FMLCommonHandler(); public static FMLCommonHandler instance() { return I; } public Side getSide() { return Side.CLIENT; } public Side getEffectiveSide() { return Side.CLIENT; } public net.minecraftforge.fml.common.eventhandler.EventBus bus() { return net.minecraftforge.common.MinecraftForge.EVENT_BUS; } }
