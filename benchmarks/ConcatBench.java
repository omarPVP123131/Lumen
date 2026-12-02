// Benchmark de concatenacion de acumulador en Java - s = s + "X" x N
public class ConcatBench {
    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 100000;
        String s = "";
        int i = 0;
        while (i < n) {
            s = s + "X";
            i = i + 1;
        }
        System.out.println("concat:" + s.length());
    }
}
