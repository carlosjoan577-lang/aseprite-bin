package net.minecraft.block.properties;
import java.util.*;
import java.util.stream.*;
import com.google.common.base.Predicate;
public class PropertyEnum<T extends Enum<T>> extends PropertyHelper<T> {
    protected PropertyEnum(String n, Class<T> c, Collection<T> v) { super(n, v); }
    public static <T extends Enum<T>> PropertyEnum<T> func_177709_a(String n, Class<T> c) { return new PropertyEnum<>(n, c, Arrays.asList(c.getEnumConstants())); }
    public static <T extends Enum<T>> PropertyEnum<T> func_177708_a(String n, Class<T> c, Predicate<T> p) { return new PropertyEnum<>(n, c, Arrays.stream(c.getEnumConstants()).filter(p::apply).collect(Collectors.toList())); }
}
