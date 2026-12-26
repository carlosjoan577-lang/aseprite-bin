package baker;
import com.google.gson.*;
import java.io.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import net.minecraft.block.Block;
import net.minecraft.block.state.IBlockState;
import net.minecraft.client.model.ModelBase;
import net.minecraft.client.renderer.entity.*;
import net.minecraft.client.renderer.entity.layers.LayerRenderer;
import net.minecraft.client.renderer.tileentity.TileEntitySpecialRenderer;
import net.minecraft.entity.*;
import net.minecraft.entity.ai.EntityAIBase;
import net.minecraft.entity.ai.attributes.IAttributeInstance;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.*;
import net.minecraft.tileentity.TileEntity;
import net.minecraft.util.*;
import net.minecraft.util.math.*;
import net.minecraft.world.World;
import net.minecraftforge.event.RegistryEvent;
import net.minecraftforge.fml.client.registry.*;
import net.minecraftforge.fml.common.event.*;
import net.minecraftforge.fml.common.registry.*;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.*;

/** Executa o ciclo de carga do mod e grava o que ele registrou e desenhou. */
public final class Bake {
    public static String currentMod = "mod";
    public static final List<Object> subscribers = new ArrayList<>();
    static final List<Block> blocks = new ArrayList<>(); static final List<Item> items = new ArrayList<>(); static final List<SoundEvent> sounds = new ArrayList<>(); static final List<String> other = new ArrayList<>();
    static final List<String> problems = new ArrayList<>();
    static Map<String, ClassNode> nodes; static ClassLoader cl;
    static DataOutputStream bin; static long binPos; static final Map<String, Integer> meshIds = new HashMap<>(); static final JsonArray meshes = new JsonArray();

    static void problem(String w, Throwable t) {
        while (t instanceof InvocationTargetException && t.getCause() != null) t = t.getCause();
        StackTraceElement[] s = t.getStackTrace(); String at = "";
        for (int i = 0; i < Math.min(6, s.length); i++) at += "\n      " + s[i];
        problems.add(w + ": " + t + at);
    }
    interface Job { void run() throws Throwable; }
    static boolean attempt(String w, Job j) { try { j.run(); return true; } catch (Throwable t) { if (t instanceof OutOfMemoryError) throw (Error) t; problem(w, t); return false; } }
    static <T> T val(String w, java.util.concurrent.Callable<T> c, T d) { try { return c.call(); } catch (Throwable t) { problem(w, t); return d; } }

    static AnnotationNode ann(List<AnnotationNode> l, String end) { if (l != null) for (AnnotationNode a : l) if (a.desc.endsWith(end + ";")) return a; return null; }
    static Object av(AnnotationNode a, String k) { if (a != null && a.values != null) for (int i = 0; i < a.values.size(); i += 2) if (a.values.get(i).equals(k)) return a.values.get(i + 1); return null; }
    static AnnotationNode any(ClassNode c, String end) { AnnotationNode a = ann(c.visibleAnnotations, end); return a != null ? a : ann(c.invisibleAnnotations, end); }

    @SuppressWarnings({"unchecked", "rawtypes"})
    static void fire(Object ev) {
        for (Object o : subscribers) {
            Class<?> c = o instanceof Class<?> k ? k : o.getClass(); boolean st = o instanceof Class;
            ClassNode n = nodes.get(c.getName().replace('.', '/')); if (n == null) continue;
            for (MethodNode m : n.methods) {
                if (ann(m.visibleAnnotations, "/SubscribeEvent") == null || Type.getArgumentTypes(m.desc).length != 1) continue;
                if (!Type.getArgumentTypes(m.desc)[0].getClassName().equals(ev.getClass().getName())) continue;
                if (ev instanceof RegistryEvent.Register r && (m.signature == null || !m.signature.contains("<L" + r.type.getName().replace('.', '/') + ";>"))) continue;
                attempt("evento " + n.name + "." + m.name, () -> { Method q = c.getDeclaredMethod(m.name, ev.getClass()); q.setAccessible(true); if (Modifier.isStatic(q.getModifiers()) || !st) q.invoke(st ? null : o, ev); });
            }
        }
    }

    public static Integer run(Map<String, byte[]> res, Object nodeMap, Path out) throws Exception {
        nodes = (Map<String, ClassNode>) nodeMap; cl = Bake.class.getClassLoader();
        bin = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(out.resolve("bake.bin"))));
        JsonObject root = new JsonObject(); JsonArray mods = new JsonArray();
        List<ClassNode> modClasses = new ArrayList<>(); for (ClassNode n : nodes.values()) if (any(n, "fml/common/Mod") != null) modClasses.add(n);
        modClasses.sort(Comparator.comparingInt(n -> String.valueOf(av(any(n, "fml/common/Mod"), "dependencies")).contains("required") ? 1 : 0));
        if (modClasses.isEmpty()) throw new IllegalArgumentException("nenhuma classe @Mod 1.12 nos jars");
        Map<String, Object> inst = new LinkedHashMap<>();
        for (ClassNode n : modClasses) {
            AnnotationNode a = any(n, "fml/common/Mod"); String id = (String) av(a, "modid"); currentMod = id;
            JsonObject m = new JsonObject(); m.addProperty("id", id); m.addProperty("name", String.valueOf(av(a, "name") == null ? id : av(a, "name"))); m.addProperty("version", String.valueOf(av(a, "version"))); mods.add(m);
            attempt("construir " + n.name, () -> {
                Class<?> c = cl.loadClass(n.name.replace('/', '.')); Constructor<?> k = c.getDeclaredConstructor(); k.setAccessible(true); Object o = k.newInstance(); inst.put(id, o);
                for (FieldNode f : n.fields) {
                    AnnotationNode p = ann(f.visibleAnnotations, "/SidedProxy"); Field q = null;
                    if (p != null) { q = c.getDeclaredField(f.name); q.setAccessible(true); q.set(null, cl.loadClass((String) av(p, "clientSide")).getDeclaredConstructor().newInstance()); }
                    if (ann(f.visibleAnnotations, "Mod$Instance") != null) { q = c.getDeclaredField(f.name); q.setAccessible(true); q.set(null, o); }
                }
            });
        }
        for (ClassNode n : nodes.values()) if (any(n, "$EventBusSubscriber") != null) attempt("assinante " + n.name, () -> subscribers.add(cl.loadClass(n.name.replace('/', '.'))));
        phase(modClasses, inst, new FMLPreInitializationEvent());
        fire(new RegistryEvent.Register<>(Block.class, (Block b) -> { if (b != null) blocks.add(b); }));
        fire(new RegistryEvent.Register<>(Item.class, (Item b) -> { if (b != null) items.add(b); }));
        fire(new RegistryEvent.Register<>(SoundEvent.class, (SoundEvent b) -> { if (b != null) sounds.add(b); }));
        attempt("ModelRegistryEvent", () -> fire(cl.loadClass("net.minecraftforge.client.event.ModelRegistryEvent").getDeclaredConstructor().newInstance()));
        phase(modClasses, inst, new FMLInitializationEvent()); phase(modClasses, inst, new FMLPostInitializationEvent());
        root.add("mods", mods);
        JsonArray b = new JsonArray(), i = new JsonArray(), e = new JsonArray(), s = new JsonArray();
        for (Block x : blocks) attempt("bloco " + x.getRegistryName(), () -> b.add(block(x)));
        for (Item x : items) if (!(x instanceof ItemBlock)) attempt("item " + x.getRegistryName(), () -> i.add(item(x)));
        for (SoundEvent x : sounds) s.add(String.valueOf(x.func_187503_a()));
        for (Map.Entry<Class<?>, Object[]> x : EntityRegistry.ALL.entrySet()) attempt("entidade " + x.getValue()[0], () -> e.add(entity(x.getKey(), x.getValue())));
        root.add("blocks", b); root.add("items", i); root.add("entities", e); root.add("sounds", s); root.add("meshes", meshes);
        JsonArray sm = new JsonArray(); for (Object[] o : GameRegistry.SMELT) { JsonArray r = new JsonArray(); r.add(stack((ItemStack) o[0])); r.add(stack((ItemStack) o[1])); r.add((Float) o[2]); sm.add(r); } root.add("smelting", sm);
        JsonArray pr = new JsonArray(); for (String p : problems) pr.add(p); root.add("problems", pr);
        bin.close(); Files.writeString(out.resolve("bake.json"), new GsonBuilder().serializeSpecialFloatingPointValues().create().toJson(root));
        System.out.printf("blocos=%d itens=%d entidades=%d sons=%d malhas=%d problemas=%d%n", b.size(), i.size(), e.size(), s.size(), meshes.size(), problems.size());
        for (String p : problems) System.err.println("  ! " + p);
        return problems.isEmpty() ? 0 : 3;
    }
    static void phase(List<ClassNode> mods, Map<String, Object> inst, Object ev) {
        for (ClassNode n : mods) for (MethodNode m : n.methods) {
            Type[] a = Type.getArgumentTypes(m.desc); if (a.length != 1 || !a[0].getClassName().equals(ev.getClass().getName()) || ann(m.visibleAnnotations, "Mod$EventHandler") == null) continue;
            String id = (String) av(any(n, "fml/common/Mod"), "modid"); currentMod = id;
            attempt(id + "." + m.name, () -> { Object o = inst.get(id); if (o == null) return; Method q = o.getClass().getDeclaredMethod(m.name, ev.getClass()); q.setAccessible(true); q.invoke(o, ev); });
        }
    }
    static String stack(ItemStack s) { return s == null || s.func_77973_b() == null ? "" : s.func_77973_b().getRegistryName() + "|" + s.func_190916_E() + "|" + s.func_77952_i(); }

    static JsonArray floats(double... d) { JsonArray a = new JsonArray(); for (double x : d) a.add((float) x); return a; }
    static JsonArray box(AxisAlignedBB a) { return a == null ? null : floats(a.field_72340_a, a.field_72338_b, a.field_72339_c, a.field_72336_d, a.field_72337_e, a.field_72334_f); }
    static int mesh(List<GL.Quad> q) throws IOException {
        StringBuilder h = new StringBuilder(); for (GL.Quad x : q) h.append(Arrays.hashCode(x.v)).append(',');
        Integer id = meshIds.get(h.toString()); if (id != null) return id;
        JsonArray r = new JsonArray(); r.add(binPos); r.add(q.size()); for (GL.Quad x : q) for (float f : x.v) bin.writeFloat(f);
        binPos += q.size() * 80L; id = meshes.size(); meshes.add(r); meshIds.put(h.toString(), id); return id;
    }
    static JsonObject drawJson(GL.Draw d) throws IOException {
        JsonObject o = new JsonObject(); o.addProperty("mesh", mesh(d.quads)); o.addProperty("parent", d.parent); o.addProperty("tex", d.tex); o.add("color", floats(d.color[0], d.color[1], d.color[2], d.color[3]));
        o.addProperty("blend", d.blend); o.addProperty("additive", d.additive); o.addProperty("bright", d.fullbright); o.addProperty("cull", d.cull); return o;
    }

    @SuppressWarnings({"unchecked", "rawtypes"})
    static JsonObject block(Block b) throws Exception {
        JsonObject o = new JsonObject(); String key = String.valueOf(b.getRegistryName()), w = "bloco " + key; IBlockState def = b.func_176223_P(); World sw = World.SERVER, cw = World.CLIENT; BlockPos p = BlockPos.field_177992_a;
        o.addProperty("key", key); o.addProperty("lang", b.func_149739_a()); o.addProperty("class", b.getClass().getName()); o.addProperty("material", b.func_149688_o(def).name); o.addProperty("sound", val(w, () -> b.sound().name, "stone"));
        o.addProperty("hardness", b.field('h')); o.addProperty("resistance", b.field('r')); o.addProperty("light", val(w, () -> b.getLightValue(def, cw, p), 0)); o.addProperty("opaque", val(w, () -> b.func_149662_c(def), true)); o.addProperty("full", val(w, () -> b.func_149686_d(def), true));
        o.addProperty("render", val(w, () -> b.func_149645_b(def).name(), "MODEL")); o.addProperty("layer", val(w, () -> b.func_180664_k().name(), "SOLID")); o.addProperty("tab", b.func_149708_J() == null ? null : b.func_149708_J().label); o.addProperty("ticks", b.ticks());
        int lo = 99, hi = 0; for (int i = 0; i < 64; i++) { int n = val(w, () -> b.func_149745_a(new Random()), 1); lo = Math.min(lo, n); hi = Math.max(hi, n); }
        Item it = val(w, () -> b.func_180660_a(def, new Random(0), 0), null); o.addProperty("drop", it == null || hi == 0 ? "" : it == Item.func_150898_a(b) ? key : String.valueOf(it.getRegistryName())); o.addProperty("dropMin", lo); o.addProperty("dropMax", hi);
        JsonArray st = new JsonArray();
        for (int m = 0; m < 16; m++) {
            final int meta = m; IBlockState s = val(w, () -> b.func_176203_a(meta), def); if (s == null || val(w, () -> b.func_176201_c(s), 0) != m) continue;
            JsonObject j = new JsonObject(); j.addProperty("meta", m); j.addProperty("state", String.valueOf(s)); cw.clear(); cw.blocks.put(p, s);
            j.add("shape", box(val(w + " forma", () -> b.func_185496_a(s, cw, p), Block.field_185505_j)));
            List<AxisAlignedBB> l = new ArrayList<>(); attempt(w + " colisao", () -> b.func_185477_a(s, cw, p, new AxisAlignedBB(-9, -9, -9, 9, 9, 9), l, null, false)); JsonArray c = new JsonArray(); for (AxisAlignedBB a : l) c.add(box(a)); j.add("collision", c);
            TileEntity te = val(w + " tile", () -> b.createTileEntity(cw, s), null);
            if (te != null) {
                te.func_145834_a(cw); te.func_174878_a(p); cw.tiles.put(p, te); TileEntitySpecialRenderer r = null; for (Class<?> k = te.getClass(); k != null && r == null; k = k.getSuperclass()) r = ClientRegistry.ALL.get(k);
                if (r != null) { TileEntitySpecialRenderer q = r; GL.reset(); attempt(w + " render meta " + m, () -> q.func_192841_a(te, 0, 0, 0, 0, -1, 1)); JsonArray d = new JsonArray(); for (GL.Draw x : GL.draws) { JsonObject y = drawJson(x); y.add("m", floats(Arrays.copyOf(x.m, 12))); d.add(y); } j.add("draws", d); }
            }
            st.add(j);
        }
        o.add("states", st);
        JsonArray pl = new JsonArray(), us = new JsonArray(), snd = new JsonArray(); EntityPlayer pp = new EntityPlayer(sw);                     // estado final por face clicada x direcao do jogador
        for (EnumFacing f : EnumFacing.values()) for (int y = 0; y < 4; y++) { pp.field_70177_z = y * 90; sw.clear(); EnumFacing g = f; IBlockState s = val(w + " colocar", () -> b.getStateForPlacement(sw, p, g, .5f, .5f, .5f, 0, pp, EnumHand.MAIN_HAND), def); IBlockState s0 = s == null ? def : s; sw.blocks.put(p, s0); attempt(w + " colocado", () -> b.func_180633_a(sw, p, s0, pp, new ItemStack(b))); IBlockState e = sw.blocks.getOrDefault(p, s0); pl.add(e.func_177230_c() == b ? b.func_176201_c(e) : b.func_176201_c(s0)); }
        o.add("place", pl);
        List<Object> pr = new ArrayList<>(problems);
        for (int m = 0; m < 16; m++) { final int meta = m; sw.clear(); pp.played.clear(); IBlockState s = val(w, () -> b.func_176203_a(meta), def); sw.blocks.put(p, s); boolean r = false; try { r = b.func_180639_a(sw, p, s, pp, EnumHand.MAIN_HAND, EnumFacing.UP, .5f, .5f, .5f); } catch (Throwable t) { if (m == 0) o.addProperty("useError", String.valueOf(t)); } IBlockState e = sw.blocks.get(p); us.add(!r && e == s ? -1 : e != null && e.func_177230_c() == b ? b.func_176201_c(e) : -1); if (m == 0) for (String x : sw.sounds) snd.add(x); }
        o.add("use", us); o.add("useSounds", snd); o.addProperty("seat", pp.riding != null); return o;
    }

    static JsonObject item(Item i) {
        JsonObject o = new JsonObject(); o.addProperty("key", String.valueOf(i.getRegistryName())); o.addProperty("lang", i.func_77658_a()); o.addProperty("class", i.getClass().getName()); o.addProperty("stack", i.func_77639_j()); o.addProperty("damage", i.func_77612_l()); o.addProperty("handheld", i.func_77662_d());
        o.addProperty("tab", i.func_77640_w() == null ? null : i.func_77640_w().label); if (i instanceof ItemFood f) { o.addProperty("heal", f.heal); o.addProperty("sat", f.sat); } return o;
    }

    // ---- entidades ----
    static final class Pose { float limb, amount, age, yaw, pitch; int clip = -1, frame; Pose(double l, double m, double a, double y, double p) { limb = (float) l; amount = (float) m; age = (float) a; yaw = (float) y; pitch = (float) p; } }
    static Object handler(Object e) { for (Class<?> c = e.getClass(); c != null; c = c.getSuperclass()) for (Field f : c.getDeclaredFields()) if (f.getType().getSimpleName().equals("AnimationHandler")) try { f.setAccessible(true); Object h = f.get(e); if (h != null && !((List<?>) h.getClass().getMethod("getAnimations").invoke(h)).isEmpty()) return h; } catch (ReflectiveOperationException x) { return null; } return null; }
    static void set(Object o, String f, Object v) throws ReflectiveOperationException { Field q = o.getClass().getDeclaredField(f); q.setAccessible(true); q.set(o, v); }

    /** Reduz os passos entre o pai e o filho a t/rz/ry/rx/s; null se a ordem for outra. */
    static double[] canon(List<double[]> ops) {
        double[] c = {0, 0, 0, 0, 0, 0, 1, 1, 1}; int stage = 0;
        for (double[] o : ops) {
            if (o[0] == GL.T) { if (stage > 0) { if (o[1] == 0 && o[2] == 0 && o[3] == 0) continue; return null; } c[0] += o[1]; c[1] += o[2]; c[2] += o[3]; }
            else if (o[0] == GL.R) { int ax = o[2] != 0 ? 0 : o[3] != 0 ? 1 : 2; if (Math.abs(o[2 + ax]) != 1) return null; int st = 3 - ax; if (st < stage || stage == 4) return null; stage = st; c[3 + (2 - ax)] += o[1] * o[2 + ax]; }
            else if (o[0] == GL.S) { stage = 4; c[6] *= o[1]; c[7] *= o[2]; c[8] *= o[3]; }
            else return null;
        }
        return c;
    }
    static double[] inv(double[] m) { // afim
        double a = m[0], b = m[1], c = m[2], d = m[4], e = m[5], f = m[6], g = m[8], h = m[9], i = m[10], D = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
        double[] r = {(e*i-f*h)/D, (c*h-b*i)/D, (b*f-c*e)/D, 0, (f*g-d*i)/D, (a*i-c*g)/D, (c*d-a*f)/D, 0, (d*h-e*g)/D, (b*g-a*h)/D, (a*e-b*d)/D, 0, 0, 0, 0, 1};
        for (int k = 0; k < 3; k++) r[k * 4 + 3] = -(r[k * 4] * m[3] + r[k * 4 + 1] * m[7] + r[k * 4 + 2] * m[11]); return r;
    }

    @SuppressWarnings({"unchecked", "rawtypes"})
    static JsonObject entity(Class<?> c, Object[] info) throws Exception {
        JsonObject o = new JsonObject(); String key = String.valueOf(info[0]), w = "entidade " + key; o.addProperty("key", key); o.addProperty("name", (String) info[1]); o.addProperty("class", c.getName()); o.addProperty("egg1", (Integer) info[2]); o.addProperty("egg2", (Integer) info[3]);
        World cw = World.CLIENT; cw.clear(); cw.day = false; Entity e = (Entity) c.getConstructor(World.class).newInstance(cw);
        o.addProperty("width", e.field_70130_N); o.addProperty("height", e.field_70131_O); o.addProperty("eye", val(w + " olhos", e::eye, 1.6f)); o.addProperty("fireImmune", e.fireImmune()); o.addProperty("living", e instanceof EntityLivingBase); o.addProperty("monster", e instanceof net.minecraft.entity.monster.IMob);
        if (e instanceof EntityLiving l) {
            JsonObject at = new JsonObject(); for (Map.Entry<String, IAttributeInstance> x : l.func_110140_aT().all.entrySet()) at.addProperty(x.getKey(), x.getValue().func_111125_b()); o.add("attributes", at); o.addProperty("xp", l.field_70728_aV);
            JsonArray sn = new JsonArray(); String[] ss = val(w + " sons", l::sounds, new String[4]); for (String x : ss) sn.add(x); o.add("sounds", sn);
            JsonObject amb = new JsonObject(); Map<String, Integer> hits = new TreeMap<>(); attempt(w + " ambiente", () -> { for (int i = 0; i < 3000; i++) { String x = l.sounds()[0]; if (x != null) hits.merge(x, 1, Integer::sum); } }); for (Map.Entry<String, Integer> x : hits.entrySet()) amb.addProperty(x.getKey(), x.getValue() / 3000.0); o.add("ambient", amb);
            attempt(w + " dano", () -> { EntityPlayer v = new EntityPlayer(cw); l.func_70652_k(v); o.addProperty("damage", v.hurtTimes > 0 ? v.hurtAmount : 0); });
            JsonObject ai = new JsonObject(); for (boolean day : new boolean[]{true, false}) { Entity q = val(w, () -> (Entity) c.getConstructor(World.class).newInstance(World.SERVER), null); World.SERVER.day = day; if (q instanceof EntityLiving z) { attempt(w + " IA", () -> { z.tickAI(); z.tickAI(); }); JsonArray a = new JsonArray(); for (EntityAIBase x : z.field_70714_bg.all.keySet()) a.add(x.getClass().getName()); for (EntityAIBase x : z.field_70715_bh.all.keySet()) a.add("alvo:" + x.getClass().getName()); ai.add(day ? "day" : "night", a); } } World.SERVER.day = false; o.add("ai", ai); cw.day = true; o.addProperty("immobileDay", val(w + " imovel", l::immobile, false)); cw.day = false;
        }
        Object rf = RenderingRegistry.ALL.get(c); if (rf == null) return o;
        Render r = rf instanceof IRenderFactory f ? f.createRenderFor(net.minecraft.client.Minecraft.func_71410_x().func_175598_ae()) : (Render) rf;
        o.addProperty("shadow", r.shadow()); o.addProperty("texture", String.valueOf(val(w + " textura", () -> r.texture(e), null)));
        if (!(r instanceof RenderLivingBase) || !(e instanceof EntityLiving)) return o;
        RenderLivingBase rl = (RenderLivingBase) r; EntityLiving el = (EntityLiving) e; ModelBase model = rl.func_177087_b(); o.addProperty("model", model.getClass().getName());
        GL.reset(); attempt(w + " pre", () -> rl.pre(el)); o.add("pre", floats(GL.matrix()));
        List<Pose> ps = new ArrayList<>(); ps.add(new Pose(0, 0, 0, 0, 0)); int nw = 512, na = 512;
        for (int i = 0; i < nw; i++) ps.add(new Pose(i * .25, 1, 0, 0, 0)); for (int i = 0; i < na; i++) ps.add(new Pose(0, 0, i * .5, 0, 0));
        for (int i = 0; i < 8; i++) ps.add(new Pose(i * 1.7, .5, 0, 0, 0)); for (double y : new double[]{-60, -30, -10, 10, 30, 60}) ps.add(new Pose(0, 0, 0, y, 0)); for (double y : new double[]{-60, -30, -10, 10, 30, 60}) ps.add(new Pose(0, 0, 0, 0, y));
        Object h = handler(e); JsonArray clips = new JsonArray();
        if (h != null) {
            List<?> an = (List<?>) h.getClass().getMethod("getAnimations").invoke(h);
            for (int i = 0; i < an.size(); i++) { Object a = an.get(i); Class<?> ac = a.getClass(); while (!ac.getSimpleName().equals("Animation")) ac = ac.getSuperclass(); JsonObject j = new JsonObject(); int n = (Integer) ac.getMethod("getFrames").invoke(a); j.addProperty("first", ps.size()); j.addProperty("frames", n); j.addProperty("loop", ac.getField("hasLoop").getBoolean(a)); JsonArray sp = new JsonArray(); for (int k = 0; k < n; k++) { Method gm = ac.getMethod("getSpeedForFrame", int.class); gm.setAccessible(true); sp.add((Float) gm.invoke(a, k)); Pose q = new Pose(0, 0, 0, 0, 0); q.clip = i; q.frame = k; ps.add(q); } j.add("speed", sp); clips.add(j); }
            o.addProperty("clipWalk", role(el, h, an, 0)); o.addProperty("clipIdle", role(el, h, an, 1)); o.addProperty("clipAttack", role(el, h, an, 2));
        }
        o.add("clips", clips); o.addProperty("samplesWalk", nw); o.addProperty("samplesAge", na); o.addProperty("samples", ps.size());
        List<GL.Draw> base = null; List<double[]>[] can = null; List<double[]>[] loc = null; String bad = null;
        for (int si = 0; si < ps.size() && bad == null; si++) {
            Pose p = ps.get(si); GL.reset();
            if (h != null) { List<?> an = (List<?>) h.getClass().getMethod("getAnimations").invoke(h); Object a = p.clip < 0 ? null : an.get(p.clip); set(h, "playing", a); set(h, "timer", 0f); set(h, "frame", 0); if (a != null) { int n = (Integer) a.getClass().getMethod("getFrames").invoke(a); if (p.frame + 1 < n) set(h, "frame", p.frame); else { set(h, "frame", Math.max(0, n - 2)); set(h, "timer", 1f); } } }
            try {
                e.field_70173_aa = (int) p.age; el.field_70721_aZ = el.field_184618_aE = p.amount; el.field_184619_aG = p.limb; r.func_110776_a(r.texture(e)); model.func_78086_a(el, p.limb, p.amount, 0); model.func_78087_a(p.limb, p.amount, p.age, p.yaw, p.pitch, .0625f, e); model.func_78088_a(e, p.limb, p.amount, p.age, p.yaw, p.pitch, .0625f);
                for (Object l : rl.layers()) ((LayerRenderer) l).func_177141_a(el, p.limb, p.amount, 0, p.age, p.yaw, p.pitch, .0625f);
            } catch (Throwable t) { problem(w + " pose " + si, t); bad = String.valueOf(t); break; }
            List<GL.Draw> d = GL.draws;
            if (base == null) { base = d; can = new List[d.size()]; loc = new List[d.size()]; for (int i = 0; i < d.size(); i++) { can[i] = new ArrayList<>(); loc[i] = new ArrayList<>(); } }
            if (d.size() != base.size()) { bad = "numero de pecas varia: " + base.size() + " x " + d.size() + " na amostra " + si; break; }
            for (int i = 0; i < d.size(); i++) { GL.Draw x = d.get(i); if (x.mesh != base.get(i).mesh && x.mesh < (1 << 20) || x.parent != base.get(i).parent) { bad = "ordem das pecas varia na amostra " + si + ": peca " + i + " malha " + base.get(i).mesh + "->" + x.mesh + " pai " + base.get(i).parent + "->" + x.parent; break; } can[i].add(canon(x.ops)); loc[i].add(x.parent < 0 ? x.m : GL.mul(inv(d.get(x.parent).m), x.m)); }
        }
        if (bad != null) o.addProperty("animError", bad);
        JsonArray ds = new JsonArray(); if (base == null) return o;
        for (int i = 0; i < base.size(); i++) {
            GL.Draw x = base.get(i); JsonObject j = drawJson(x); double[] l0 = loc[i].get(0); j.add("local", floats(Arrays.copyOf(l0, 12))); boolean moves = false; for (double[] l : loc[i]) for (int k = 0; k < 12; k++) if (Math.abs(l[k] - l0[k]) > 1e-5) { moves = true; break; }
            if (moves && bad == null) { boolean cn = !can[i].contains(null); j.addProperty("canon", cn); j.addProperty("track", binPos); for (int s = 0; s < ps.size(); s++) { double[] v = cn ? can[i].get(s) : loc[i].get(s); int n = cn ? 9 : 12; for (int k = 0; k < n; k++) bin.writeFloat((float) v[k]); binPos += n * 4L; } }
            else if (can[i].get(0) != null) j.add("c0", floats(can[i].get(0)));
            ds.add(j);
        }
        o.add("draws", ds); return o;
    }
    /** Descobre qual clipe a propria entidade escolhe andando (0), parada (1) e atacando (2). */
    static int role(EntityLiving e, Object h, List<?> an, int mode) {
        try {
            set(h, "playing", null); set(h, "stopping", false);
            for (int t = 0; t < 4; t++) {
                e.field_70169_q = e.field_70165_t; e.field_70166_s = e.field_70161_v; if (mode == 0) { e.field_70165_t += .2; e.field_70161_v += .2; e.field_70159_w = .2; } else e.field_70159_w = 0; e.field_70721_aZ = mode == 0 ? 1 : 0; e.field_82175_bq = mode == 2; e.field_70733_aJ = mode == 2 ? .5f : 0; e.field_110158_av = mode == 2 ? 2 : 0;
                try { e.func_70071_h_(); } catch (Throwable x) { if (t == 0) problem("tick " + e.getClass().getSimpleName(), x); } try { e.func_70636_d(); } catch (Throwable x) { }
                Object p = h.getClass().getMethod("getPlayingAnimation").invoke(h); if (p != null) return an.indexOf(p);
            }
        } catch (ReflectiveOperationException x) { problem("clipe", x); }
        return -1;
    }
}
