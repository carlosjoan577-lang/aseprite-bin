package net.minecraftforge.registries;
public interface IForgeRegistry<V extends IForgeRegistryEntry<V>> { void register(V v); default void registerAll(V... v) { for (V x : v) register(x); } }
