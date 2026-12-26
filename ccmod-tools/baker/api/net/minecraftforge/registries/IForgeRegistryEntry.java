package net.minecraftforge.registries;
import net.minecraft.util.ResourceLocation;
public interface IForgeRegistryEntry<V> { V setRegistryName(ResourceLocation n); ResourceLocation getRegistryName();
    class Impl<T extends IForgeRegistryEntry<T>> implements IForgeRegistryEntry<T> { private ResourceLocation name; public final T setRegistryName(String n) { return setRegistryName(new ResourceLocation(n.indexOf(':') < 0 ? baker.Bake.currentMod + ":" + n : n)); } public final T setRegistryName(String m, String n) { return setRegistryName(new ResourceLocation(m, n)); } public final T setRegistryName(ResourceLocation n) { name = n; return (T) this; } public final ResourceLocation getRegistryName() { return name; } } }
