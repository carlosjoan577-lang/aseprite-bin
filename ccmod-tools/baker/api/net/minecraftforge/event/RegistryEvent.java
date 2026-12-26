package net.minecraftforge.event;
import net.minecraftforge.registries.*;
public class RegistryEvent<T> extends net.minecraftforge.fml.common.eventhandler.Event { public static class Register<T extends IForgeRegistryEntry<T>> extends RegistryEvent<T> { private final IForgeRegistry<T> r; public final Class<?> type; public Register(Class<?> t, IForgeRegistry<T> r) { type = t; this.r = r; } public IForgeRegistry<T> getRegistry() { return r; } } }
