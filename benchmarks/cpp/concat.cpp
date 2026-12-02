// Benchmark de concatenacion de acumulador en C++ — s = s + "X" x N
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>

int main(int argc, char** argv) {
    long n = (argc > 1) ? atol(argv[1]) : 100000;
    std::string s;
    for (long i = 0; i < n; i++) {
        s = s + "X";
    }
    printf("concat:%zu\n", s.size());
    return 0;
}
