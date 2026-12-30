package net.minecraft.block.properties;
import java.util.*;
import java.util.stream.*;
import com.google.common.base.Predicate;
import net.minecraft.util.EnumFacing;
public class PropertyDirection extends PropertyEnum<EnumFacing> {
    PropertyDirection(String n, Collection<EnumFacing> v) { super(n, EnumFacing.class, v); }
    public static PropertyDirection func_177714_a(String n) { return new PropertyDirection(n, Arrays.asList(EnumFacing.values())); }
    public static PropertyDirection func_177712_a(String n, Predicate<EnumFacing> p) { return new PropertyDirection(n, Arrays.stream(EnumFacing.values()).filter(p::apply).collect(Collectors.toList())); }
}
