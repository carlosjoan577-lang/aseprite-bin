package net.minecraft.block.properties;
import java.util.*;
import java.util.stream.*;
public class PropertyInteger extends PropertyHelper<Integer> { PropertyInteger(String n, int a, int b) { super(n, IntStream.rangeClosed(a, b).boxed().collect(Collectors.toList())); } public static PropertyInteger func_177719_a(String n, int a, int b) { return new PropertyInteger(n, a, b); } }
