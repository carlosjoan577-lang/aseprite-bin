package net.minecraft.block.properties;
import java.util.*;
public class PropertyBool extends PropertyHelper<Boolean> { PropertyBool(String n) { super(n, Arrays.asList(true, false)); } public static PropertyBool func_177716_a(String n) { return new PropertyBool(n); } }
