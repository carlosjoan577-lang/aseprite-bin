package net.minecraftforge.fml.common.event;
import java.io.File;
public class FMLPreInitializationEvent extends FMLStateEvent { public File getSuggestedConfigurationFile() { return new File(System.getProperty("java.io.tmpdir"), "bake.cfg"); } public File getModConfigurationDirectory() { return new File(System.getProperty("java.io.tmpdir")); } public org.apache.logging.log4j.Logger getModLog() { return org.apache.logging.log4j.LogManager.getLogger("mod"); } }
