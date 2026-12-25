import org.objectweb.asm.Type;
import java.io.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;

/**
 * Carrega mods Forge 1.12 (nomes SRG) fora do jogo.
 * Ordem: API escrita a mao (api/) -> jars dos mods -> classe sintetizada a partir das referencias.
 * Membro referenciado que a API nao tem e acrescentado na carga com retorno padrao, e fica no relatorio.
 */
public final class Boot extends ClassLoader implements Opcodes {
    static final class Ref { String name, desc; boolean field, isStatic; }
    final Path api;
    final Map<String, byte[]> mod = new HashMap<>();
    final Map<String, ClassNode> modNodes = new LinkedHashMap<>();
    final Map<String, ClassNode> apiNodes = new HashMap<>();
    final Map<String, LinkedHashMap<String, Ref>> refs = new HashMap<>();
    final Set<String> ifaces = new HashSet<>();
    final Map<String, String> supers = new HashMap<>();
    public final Map<String, byte[]> res = new HashMap<>();
    public final TreeSet<String> synthesized = new TreeSet<>();

    static { registerAsParallelCapable(); }

    Boot(Path api, List<Path> jars) throws IOException {
        super(Boot.class.getClassLoader());
        this.api = api;
        for (Path j : jars) try (JarInputStream in = new JarInputStream(Files.newInputStream(j))) {
            for (JarEntry e; (e = in.getNextJarEntry()) != null; ) {
                if (e.isDirectory()) continue;
                byte[] b = in.readAllBytes();
                if (e.getName().endsWith(".class")) mod.put(e.getName().substring(0, e.getName().length() - 6), b);
                else res.put(e.getName(), b);
            }
        }
        for (String l : Files.readAllLines(api.resolveSibling("hierarchy.txt"))) {
            String[] p = l.trim().split("\\s+");
            if (p.length == 2 && !l.startsWith("#")) supers.put(p[0], p[1]);
        }
        scan();
    }

    boolean external(String n) {
        if (n.startsWith("[") || mod.containsKey(n)) return false;
        if (n.startsWith("java/") || n.startsWith("javax/") || n.startsWith("sun/")) return false;
        return Boot.class.getClassLoader().getResource(n + ".class") == null;
    }

    ClassNode apiNode(String n) {
        return apiNodes.computeIfAbsent(n, k -> {
            Path p = api.resolve(k + ".class");
            if (!Files.exists(p)) return null;
            try { ClassNode c = new ClassNode(); new ClassReader(Files.readAllBytes(p)).accept(c, 0); return c; }
            catch (IOException e) { throw new UncheckedIOException(e); }
        });
    }

    private void scan() {
        for (Map.Entry<String, byte[]> e : mod.entrySet()) {
            ClassNode c = new ClassNode();
            new ClassReader(e.getValue()).accept(c, ClassReader.SKIP_FRAMES | ClassReader.SKIP_DEBUG);
            modNodes.put(c.name, c);
        }
        for (ClassNode c : modNodes.values()) {
            ifaces.addAll(c.interfaces);
            touch(c.superName);
            for (MethodNode m : c.methods) for (AbstractInsnNode i : m.instructions) {
                if (i instanceof FieldInsnNode f)
                    ref(f.owner, f.name, f.desc, true, f.getOpcode() == GETSTATIC || f.getOpcode() == PUTSTATIC, false);
                else if (i instanceof MethodInsnNode f)
                    ref(f.owner, f.name, f.desc, false, f.getOpcode() == INVOKESTATIC, f.itf);
                else if (i instanceof InvokeDynamicInsnNode d) for (Object a : d.bsmArgs)
                    if (a instanceof Handle h) ref(h.getOwner(), h.getName(), h.getDesc(), h.getTag() <= H_PUTSTATIC, h.getTag() == H_INVOKESTATIC || h.getTag() == H_GETSTATIC, h.isInterface());
            }
        }
    }

    private void touch(String n) { if (n != null && external(n)) refs.computeIfAbsent(n, k -> new LinkedHashMap<>()); }

    private void ref(String owner, String name, String desc, boolean field, boolean st, boolean itf) {
        String o = owner;
        while (modNodes.containsKey(o)) {           // membro herdado: sobe ate a primeira classe de fora
            ClassNode c = modNodes.get(o);
            if (field ? c.fields.stream().anyMatch(f -> f.name.equals(name)) : c.methods.stream().anyMatch(m -> m.name.equals(name) && m.desc.equals(desc))) return;
            o = c.superName;
            if (o == null) return;
        }
        if (!external(o)) return;
        if (itf) ifaces.add(o);
        Ref r = new Ref(); r.name = name; r.desc = desc; r.field = field; r.isStatic = st;
        refs.computeIfAbsent(o, k -> new LinkedHashMap<>()).putIfAbsent(name + desc, r);
    }

    private boolean declared(String cls, Ref r) {
        for (String o = cls; o != null; ) {
            ClassNode c = apiNode(o);
            if (c == null) return false;
            if (r.field) { for (FieldNode f : c.fields) if (f.name.equals(r.name)) return true; }
            else for (MethodNode m : c.methods) if (m.name.equals(r.name) && m.desc.equals(r.desc)) return true;
            if (r.name.equals("<init>")) return false;
            for (String i : c.interfaces) if (declared(i, r)) return true;
            if (c.superName != null && c.superName.startsWith("java/")) return objectHas(r);
            o = c.superName;
        }
        return false;
    }
    private static boolean objectHas(Ref r) {
        if (r.field) return false;
        for (Method m : Object.class.getDeclaredMethods()) if (m.getName().equals(r.name) && Type.getMethodDescriptor(m).equals(r.desc)) return true;
        for (Method m : Enum.class.getDeclaredMethods()) if (m.getName().equals(r.name) && Type.getMethodDescriptor(m).equals(r.desc)) return true;
        return false;
    }

    private void addMember(ClassNode c, Ref r, String superName, boolean itf) {
        if (r.field) { c.fields.add(new FieldNode(ACC_PUBLIC | (r.isStatic ? ACC_STATIC : 0), r.name, r.desc, null, null)); return; }
        MethodNode m = new MethodNode(ACC_PUBLIC | (r.isStatic ? ACC_STATIC : 0), r.name, r.desc, null, null);
        Type ret = Type.getReturnType(r.desc);
        if (r.name.equals("<init>")) {
            m.visitVarInsn(ALOAD, 0);
            String sd = "()V"; ClassNode s = apiNode(superName);
            if (s != null && s.methods.stream().noneMatch(x -> x.name.equals("<init>") && x.desc.equals("()V"))) {
                MethodNode best = s.methods.stream().filter(x -> x.name.equals("<init>")).findFirst().orElse(null);
                sd = best == null ? "()V" : best.desc;
                for (Type t : Type.getArgumentTypes(sd)) zero(m, t);
            }
            m.visitMethodInsn(INVOKESPECIAL, superName, "<init>", sd, false);
            m.visitInsn(RETURN);
        } else if (ret.getSort() == Type.VOID) m.visitInsn(RETURN);
        else if (ret.getSort() < Type.ARRAY) { zero(m, ret); m.visitInsn(ret.getOpcode(IRETURN)); }
        else if (!r.isStatic && isSuper(ret.getInternalName(), c.name)) { m.visitVarInsn(ALOAD, 0); m.visitInsn(ARETURN); }
        else {
            m.visitLdcInsn(ret);
            m.visitMethodInsn(INVOKESTATIC, "baker/Auto", "make", "(Ljava/lang/Class;)Ljava/lang/Object;", false);
            m.visitTypeInsn(CHECKCAST, ret.getInternalName()); m.visitInsn(ARETURN);
        }
        c.methods.add(m);
    }
    private boolean isSuper(String a, String b) {
        for (int i = 0; b != null && i < 32; i++) { if (a.equals(b)) return true; ClassNode c = apiNode(b); b = c != null ? c.superName : supers.get(b); }
        return false;
    }
    private static void zero(MethodNode m, Type t) {
        switch (t.getSort()) {
            case Type.LONG -> m.visitInsn(LCONST_0); case Type.FLOAT -> m.visitInsn(FCONST_0); case Type.DOUBLE -> m.visitInsn(DCONST_0);
            case Type.ARRAY, Type.OBJECT -> m.visitInsn(ACONST_NULL); default -> m.visitInsn(ICONST_0);
        }
    }

    private byte[] build(String n) {
        ClassNode c = apiNode(n);
        Collection<Ref> want = refs.getOrDefault(n, new LinkedHashMap<>()).values();
        boolean itf;
        if (c == null) {
            c = new ClassNode();
            itf = ifaces.contains(n) || n.matches(".*/I[A-Z][a-z]\\w*");
            List<String> consts = new ArrayList<>();
            for (Ref r : want) if (r.field && r.isStatic && r.desc.equals("L" + n + ";") && r.name.matches("[A-Z][A-Z0-9_]*")) consts.add(r.name);
            boolean en = !itf && !consts.isEmpty() && !supers.containsKey(n);
            String sup = itf ? "java/lang/Object" : en ? "java/lang/Enum" : supers.getOrDefault(n, "java/lang/Object");
            c.visit(V1_8, ACC_PUBLIC | (itf ? ACC_INTERFACE | ACC_ABSTRACT : ACC_SUPER | (en ? ACC_ENUM : 0)), n, null, sup, null);
            if (en) makeEnum(c, n, consts);
            synthesized.add((itf ? "interface " : en ? "enum " : "class ") + n);
        } else { itf = (c.access & ACC_INTERFACE) != 0; c.access = c.access & ~(ACC_PRIVATE | ACC_PROTECTED | ACC_FINAL) | ACC_PUBLIC; }
        boolean statics = false;
        for (Ref r : new ArrayList<>(want)) {
            if (declared(n, r) || hasOwn(c, r)) continue;
            if (itf && !r.isStatic && r.field) continue;
            addMember(c, r, c.superName, itf);
            synthesized.add("  " + n + " " + r.name + " " + r.desc);
            statics |= r.field && r.isStatic;
        }
        if (!itf && (c.access & ACC_ENUM) == 0 && c.methods.stream().noneMatch(m -> m.name.equals("<init>") && (m.desc.equals("()V") || apiNode(n) != null))) { Ref r = new Ref(); r.name = "<init>"; r.desc = "()V"; addMember(c, r, c.superName, false); }
        if (statics && !itf) {
            MethodNode cl = c.methods.stream().filter(m -> m.name.equals("<clinit>")).findFirst().orElse(null);
            if (cl == null) { cl = new MethodNode(ACC_STATIC, "<clinit>", "()V", null, null); cl.visitInsn(RETURN); c.methods.add(cl); }
            InsnList il = new InsnList();
            il.add(new LdcInsnNode(Type.getObjectType(n)));
            il.add(new MethodInsnNode(INVOKESTATIC, "baker/Auto", "statics", "(Ljava/lang/Class;)V", false));
            for (AbstractInsnNode i : cl.instructions.toArray()) if (i.getOpcode() == RETURN) cl.instructions.insertBefore(i, clone(il));
        }
        ClassWriter w = new ClassWriter(ClassWriter.COMPUTE_MAXS);
        if (c.version > V1_6) c.version = V1_8 > c.version ? c.version : c.version;
        c.accept(w);
        return w.toByteArray();
    }
    private static InsnList clone(InsnList l) { InsnList r = new InsnList(); Map<LabelNode, LabelNode> m = new HashMap<>(); for (AbstractInsnNode i : l) r.add(i.clone(m)); return r; }
    private static boolean hasOwn(ClassNode c, Ref r) {
        return r.field ? c.fields.stream().anyMatch(f -> f.name.equals(r.name)) : c.methods.stream().anyMatch(m -> m.name.equals(r.name) && m.desc.equals(r.desc));
    }
    private void makeEnum(ClassNode c, String n, List<String> names) {
        String d = "L" + n + ";", ad = "[" + d;
        MethodNode k = new MethodNode(ACC_PRIVATE, "<init>", "(Ljava/lang/String;I)V", null, null);
        k.visitVarInsn(ALOAD, 0); k.visitVarInsn(ALOAD, 1); k.visitVarInsn(ILOAD, 2);
        k.visitMethodInsn(INVOKESPECIAL, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", false); k.visitInsn(RETURN); c.methods.add(k);
        c.fields.add(new FieldNode(ACC_PRIVATE | ACC_STATIC, "$VALUES", ad, null, null));
        MethodNode s = new MethodNode(ACC_STATIC, "<clinit>", "()V", null, null);
        s.visitIntInsn(SIPUSH, names.size()); s.visitTypeInsn(ANEWARRAY, n); s.visitFieldInsn(PUTSTATIC, n, "$VALUES", ad);
        for (int i = 0; i < names.size(); i++) {
            c.fields.add(new FieldNode(ACC_PUBLIC | ACC_STATIC | ACC_ENUM, names.get(i), d, null, null));
            s.visitTypeInsn(NEW, n); s.visitInsn(DUP); s.visitLdcInsn(names.get(i)); s.visitIntInsn(SIPUSH, i);
            s.visitMethodInsn(INVOKESPECIAL, n, "<init>", "(Ljava/lang/String;I)V", false); s.visitFieldInsn(PUTSTATIC, n, names.get(i), d);
            s.visitFieldInsn(GETSTATIC, n, "$VALUES", ad); s.visitIntInsn(SIPUSH, i); s.visitFieldInsn(GETSTATIC, n, names.get(i), d); s.visitInsn(AASTORE);
        }
        s.visitInsn(RETURN); c.methods.add(s);
        MethodNode v = new MethodNode(ACC_PUBLIC | ACC_STATIC, "values", "()" + ad, null, null);
        v.visitFieldInsn(GETSTATIC, n, "$VALUES", ad); v.visitInsn(ARETURN); c.methods.add(v);
    }

    /** Peca que sobrescreve ModelRenderer.render: abre escopo sempre (o vanilla e o Bookworm pulam o push com rotacao zero e a hierarquia gravada mudaria). */
    private byte[] scoped(String n, byte[] b) {
        String s = n; while (modNodes.containsKey(s)) s = modNodes.get(s).superName;
        if (!"net/minecraft/client/model/ModelRenderer".equals(s) || modNodes.get(n).methods.stream().noneMatch(m -> m.name.equals("func_78785_a") && m.desc.equals("(F)V"))) return b;
        ClassNode c = new ClassNode(); new ClassReader(b).accept(c, 0);
        for (MethodNode m : c.methods) if (m.name.equals("func_78785_a") && m.desc.equals("(F)V")) {
            for (AbstractInsnNode i : m.instructions.toArray()) if (i.getOpcode() == RETURN) m.instructions.insertBefore(i, new MethodInsnNode(INVOKESTATIC, "baker/GL", "pop", "()V", false));
            m.instructions.insert(new MethodInsnNode(INVOKESTATIC, "baker/GL", "push", "()V", false));
        }
        ClassWriter w = new ClassWriter(ClassWriter.COMPUTE_MAXS); c.accept(w); return w.toByteArray();
    }

    @Override protected Class<?> findClass(String name) throws ClassNotFoundException {
        String n = name.replace('.', '/');
        byte[] b = mod.get(n);
        if (b == null) {
            if (apiNode(n) == null && !refs.containsKey(n) && !ifaces.contains(n) && !supers.containsKey(n) && !n.startsWith("net/minecraft")) throw new ClassNotFoundException(name);
            b = build(n);
        } else b = scoped(n, b);
        return defineClass(name, b, 0, b.length);
    }
    @Override public InputStream getResourceAsStream(String n) { byte[] b = res.get(n.startsWith("/") ? n.substring(1) : n); return b != null ? new ByteArrayInputStream(b) : super.getResourceAsStream(n); }

    public static void main(String[] a) throws Exception {
        if (a.length < 3) { System.err.println("uso: Boot <api-classes> <saida> <mod.jar> [dependencia.jar...]"); System.exit(2); }
        List<Path> jars = new ArrayList<>(); for (int i = 2; i < a.length; i++) jars.add(Paths.get(a[i]));
        Boot b = new Boot(Paths.get(a[0]), jars);
        Files.createDirectories(Paths.get(a[1]));
        Thread.currentThread().setContextClassLoader(b);
        int rc = 0;
        try { rc = (Integer) b.loadClass("baker.Bake").getMethod("run", Map.class, Object.class, Path.class).invoke(null, b.res, b.modNodes, Paths.get(a[1])); }
        catch (InvocationTargetException e) { e.getCause().printStackTrace(); rc = 1; }
        Files.write(Paths.get(a[1], "synthesized.txt"), b.synthesized);
        System.exit(rc);
    }
}
