// Benchmark de concatenacion de acumulador en C — s = s + "X" x N
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char** argv) {
    long n = (argc > 1) ? atol(argv[1]) : 100000;
    char *s = (char*)malloc(1);
    s[0] = '\0';
    for (long i = 0; i < n; i++) {
        size_t len = strlen(s);
        char *ns = (char*)malloc(len + 2);
        memcpy(ns, s, len);
        ns[len] = 'X';
        ns[len + 1] = '\0';
        free(s);
        s = ns;
    }
    printf("concat:%zu\n", strlen(s));
    free(s);
    return 0;
}
