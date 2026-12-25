package net.minecraft.entity.ai;
import java.util.*;
public class EntityAITasks { public final LinkedHashMap<EntityAIBase, Integer> all = new LinkedHashMap<>(); public void func_75776_a(int p, EntityAIBase b) { all.put(b, p); } public void func_85156_a(EntityAIBase b) { all.remove(b); } }
