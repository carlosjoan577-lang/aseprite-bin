package net.minecraft.block.state;
import com.google.common.collect.ImmutableMap;
import java.util.*;
import net.minecraft.block.Block;
import net.minecraft.block.properties.IProperty;
public class BlockStateContainer {
    private final Block b; private final IProperty<?>[] p; private final List<S> all = new ArrayList<>();
    public BlockStateContainer(Block b, IProperty<?>... p) {
        this.b = b; this.p = p; List<LinkedHashMap<IProperty<?>, Comparable<?>>> l = new ArrayList<>(); l.add(new LinkedHashMap<>());
        for (IProperty<?> q : p) { List<LinkedHashMap<IProperty<?>, Comparable<?>>> n = new ArrayList<>(); for (LinkedHashMap<IProperty<?>, Comparable<?>> m : l) for (Object v : q.func_177700_c()) { LinkedHashMap<IProperty<?>, Comparable<?>> k = new LinkedHashMap<>(m); k.put(q, (Comparable<?>) v); n.add(k); } l = n; }
        for (LinkedHashMap<IProperty<?>, Comparable<?>> m : l) all.add(new S(m));
    }
    public IBlockState func_177621_b() { return all.get(0); } public List<IBlockState> func_177619_a() { return new ArrayList<>(all); } public Block func_177622_c() { return b; }
    class S implements IBlockState {
        final Map<IProperty<?>, Comparable<?>> m; S(Map<IProperty<?>, Comparable<?>> m) { this.m = m; }
        public Collection<IProperty<?>> func_177227_a() { return m.keySet(); }
        public <T extends Comparable<T>> T func_177229_b(IProperty<T> q) { if (!m.containsKey(q)) throw new IllegalArgumentException("propriedade " + q.func_177701_a()); return (T) m.get(q); }
        public <T extends Comparable<T>, V extends T> IBlockState func_177226_a(IProperty<T> q, V v) { Map<IProperty<?>, Comparable<?>> n = new LinkedHashMap<>(m); if (!m.containsKey(q)) throw new IllegalArgumentException("propriedade " + q.func_177701_a()); n.put(q, v); for (S s : all) if (s.m.equals(n)) return s; throw new IllegalArgumentException("valor " + v); }
        public <T extends Comparable<T>> IBlockState func_177231_a(IProperty<T> q) { List<T> l = new ArrayList<>(q.func_177700_c()); return func_177226_a(q, l.get((l.indexOf(m.get(q)) + 1) % l.size())); }
        public ImmutableMap<IProperty<?>, Comparable<?>> func_177228_b() { return ImmutableMap.copyOf(m); } public Block func_177230_c() { return b; }
        @Override public String toString() { StringBuilder s = new StringBuilder(); for (IProperty q : m.keySet()) s.append(s.length() > 0 ? "," : "").append(q.func_177701_a()).append('=').append(q.func_177702_a(m.get(q))); return s.length() == 0 ? "normal" : s.toString(); }
    }
}
