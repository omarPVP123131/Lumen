// Benchmark de concatenacion de acumulador en JavaScript — s = s + "X" x N
const n = parseInt(process.argv[2] || "100000", 10);
let s = "";
let i = 0;
while (i < n) {
    s = s + "X";
    i = i + 1;
}
console.log("concat:" + s.length);
