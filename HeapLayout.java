import java.lang.instrument.Instrumentation;
public class HeapLayout {
    private static Instrumentation agent;
    public static void premain(String args, Instrumentation inst) { agent = inst; }
    record Pair(int id, int count) {}
    record Triple(int id, int count, int warehouse) {}
    record Columns(int[] ids, int[] counts) {}
    public static void main(String[] args) {
        int n = 1_000_000;
        Pair[] pairs = new Pair[n];
        Triple[] triples = new Triple[n];
        Columns columns = new Columns(new int[n], new int[n]);
        long a = agent.getObjectSize(pairs), b = agent.getObjectSize(triples);
        for(int i = 0; i < n; i++) {
            pairs[i] = new Pair(i, 1);
            triples[i] = new Triple(i, 1, 2);
            columns.ids[i] = i;
            columns.counts[i] = 1;
            a += agent.getObjectSize(pairs[i]);
            b += agent.getObjectSize(triples[i]);
        }
        long c = agent.getObjectSize(columns) + agent.getObjectSize(columns.ids) + agent.getObjectSize(columns.counts);
        System.out.println(Runtime.version()+" pair="+a+" triple="+b+" columns="+c);
    }
}
