package baker;
import java.lang.reflect.*;
import java.util.*;
/** Valores padrao para o que a API falsa nao modela. */
public final class Auto {
    private static final sun.misc.Unsafe U;
    static { try { Field f = sun.misc.Unsafe.class.getDeclaredField("theUnsafe"); f.setAccessible(true); U = (sun.misc.Unsafe) f.get(null); } catch (Exception e) { throw new Error(e); } }
    private static final Map<Class<?>, Object> CACHE = new HashMap<>();
    public static Object make(Class<?> c) {
        if (c == String.class) return "";
        if (c.isArray()) return Array.newInstance(c.getComponentType(), 0);
        if (c == List.class || c == Collection.class || c == Iterable.class || c == ArrayList.class) return new ArrayList<>();
        if (c == Set.class) return new HashSet<>();
        if (c == Map.class) return new HashMap<>();
        if (c == Random.class) return new Random(0);
        if (c == Object.class) return new Object();
        if (c.isPrimitive() || c.getName().startsWith("java.")) return null;
        Object o = CACHE.get(c);
        if (o == null) { o = fresh(c); CACHE.put(c, o); }
        return o;
    }
    public static Object fresh(Class<?> c) {
        try {
            if (c.isEnum()) { Object[] k = c.getEnumConstants(); return k.length > 0 ? k[0] : null; }
            if (c.isInterface()) return Proxy.newProxyInstance(c.getClassLoader(), new Class<?>[]{c}, (p, m, a) -> {
                switch (m.getName()) { case "hashCode": return System.identityHashCode(p); case "equals": return p == a[0]; case "toString": return "Auto:" + c.getName(); default: }
                if (m.isDefault()) return InvocationHandler.invokeDefault(p, m, a);
                return zero(m.getReturnType());
            });
            if (Modifier.isAbstract(c.getModifiers())) return null;
            try { Constructor<?> k = c.getDeclaredConstructor(); k.setAccessible(true); return k.newInstance(); } catch (ReflectiveOperationException e) { return U.allocateInstance(c); }
        } catch (InstantiationException e) { return null; }
    }
    static Object zero(Class<?> r) {
        if (r == void.class) return null; if (r == boolean.class) return false; if (r == int.class) return 0; if (r == float.class) return 0f; if (r == double.class) return 0d;
        if (r == long.class) return 0L; if (r == byte.class) return (byte) 0; if (r == short.class) return (short) 0; if (r == char.class) return (char) 0;
        return make(r);
    }
    public static void statics(Class<?> c) {
        for (Field f : c.getDeclaredFields()) if (Modifier.isStatic(f.getModifiers()) && !f.getType().isPrimitive()) try {
            f.setAccessible(true);
            if (f.get(null) != null) continue;
            Object v = fresh(f.getType());
            if (v instanceof net.minecraftforge.registries.IForgeRegistryEntry e) e.setRegistryName(new net.minecraft.util.ResourceLocation("srg", f.getName()));
            f.set(null, v);
        } catch (ReflectiveOperationException e) { throw new Error(e); }
    }
    @SuppressWarnings("unchecked") public static <T> T alloc(Class<T> c) { try { return (T) U.allocateInstance(c); } catch (InstantiationException e) { return null; } }
}
