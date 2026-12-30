package net.minecraft.network.datasync;
import java.util.*;
public class EntityDataManager { private final Map<DataParameter<?>, Object> m = new IdentityHashMap<>(); public EntityDataManager(net.minecraft.entity.Entity e) { } public static <T> DataParameter<T> func_187226_a(Class<?> c, Object s) { return new DataParameter<>(); } public <T> void func_187214_a(DataParameter<T> k, T v) { m.put(k, v); } public <T> T func_187225_a(DataParameter<T> k) { return (T) m.get(k); } public <T> void func_187227_b(DataParameter<T> k, T v) { m.put(k, v); } }
