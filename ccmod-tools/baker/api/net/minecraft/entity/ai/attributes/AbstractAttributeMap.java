package net.minecraft.entity.ai.attributes;
import java.util.*;
public class AbstractAttributeMap { public final Map<String, IAttributeInstance> all = new LinkedHashMap<>();
    public IAttributeInstance func_111151_a(IAttribute a) { return all.get(a.func_111108_a()); }
    public IAttributeInstance func_111150_b(IAttribute a) { return all.computeIfAbsent(a.func_111108_a(), k -> new IAttributeInstance() { double v = a.func_111110_b(); public double func_111125_b() { return v; } public void func_111128_a(double x) { v = x; } public double func_111126_e() { return v; } public IAttribute func_111123_a() { return a; } }); } }
