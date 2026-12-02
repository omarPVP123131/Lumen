// Benchmark de concatenacion de acumulador en Go — s = s + "X" x N
package main

import (
	"fmt"
	"os"
	"strconv"
)

func main() {
	n := 100000
	if len(os.Args) > 1 {
		n, _ = strconv.Atoi(os.Args[1])
	}
	s := ""
	i := 0
	for i < n {
		s = s + "X"
		i = i + 1
	}
	fmt.Printf("concat:%d\n", len(s))
}
