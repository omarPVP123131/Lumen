#!/bin/bash
# v3.96.1/v3.97.0: paridad diferencial ESTRICTA VM vs AOT (C, Cranelift, LLVM).
# Desde la 3.96.1 las salidas deben ser byte-idénticas (mensaje, traza con
# frames y líneas, código de salida): nada se normaliza salvo el nombre del
# directorio temporal en las rutas de la traza.
set -u
L=${LUMEN:-/home/user/Lumen/target/release/lumen}
D=$(mktemp -d /tmp/lumen_paridad.XXXXXX)
trap 'rm -rf "$D"' EXIT
fail=0

cat > "$D/floats.nv" <<'EOF'
imprimir(3.5 * 4);
imprimir(7.5 / 2.5 + 4);
imprimir(10.0 - 2.5 * 2.0);
imprimir(2.0 * 3 + 2);
imprimir(9.0 / 3);
imprimir(2.5 + 2.5);
imprimir(1.5 * 2);
imprimir(-7.5);
EOF

cat > "$D/fdiv0.nv" <<'EOF'
funcion decimal div(decimal a, decimal b) {
    retornar a / b;
}
imprimir(div(1.0, 0.0));
EOF

cat > "$D/negidx.nv" <<'EOF'
sea xs = [10, 20, 30];
imprimir(xs[-1]);
EOF

cat > "$D/chain.nv" <<'EOF'
funcion vacio nivel3() {
    sea xs = [1, 2];
    imprimir(xs[9]);
}
funcion vacio nivel2() {
    nivel3();
}
nivel2();
EOF

cat > "$D/arrmix.nv" <<'EOF'
funcion entero suma(lista<entero> a) {
    entero s = 0;
    entero i = 0;
    mientras i < largo(a) {
        s = s + a[i];
        i = i + 1;
    }
    retornar s;
}
lista<entero> ys = [5, 6, 7, 8];
imprimir(suma(ys));
imprimir(largo(ys));
ys[1] = 60;
imprimir(ys[1]);
EOF

cat > "$D/floop.nv" <<'EOF'
funcion decimal area(decimal r) {
    retornar 3.5 * r * r;
}
decimal acc = 0.0;
decimal x = 1.5;
entero i = 0;
mientras i < 5 {
    acc = acc + area(x);
    x = x + 0.5;
    i = i + 1;
}
imprimir(acc);
imprimir(piso(acc) + techo(acc) + redondear(acc));
imprimir(raiz(area(2.0)));
imprimir(potencia(1.5, 2.0) + abs(-2.5));
si acc > 100.0 { imprimir("grande"); } sino { imprimir("chico"); }
EOF

cat > "$D/fbench.nv" <<'EOF'
decimal acc = 0.0;
decimal x = 0.001;
entero i = 0;
mientras i < 2000000 {
    acc = acc + x * 1.0001;
    x = x + 0.000001;
    i = i + 1;
}
imprimir(acc);
EOF

cat > "$D/catchmsg.nv" <<'EOF'
lista<entero> xs = [1, 2];
intentar {
    imprimir(xs[-1]);
} atrapar (e) {
    imprimir("E:" + e);
}
intentar {
    imprimir(1 / 0);
} atrapar (e) {
    imprimir("D:" + e);
}
intentar {
    decimal z = 1.0 / 0.0;
    imprimir(z);
} atrapar (e) {
    imprimir("F:" + e);
}
EOF

check() {
  local f=$1; shift
  local exp eexp got eexp2
  exp=$("$L" run "$D/$f.nv" "$@" 2>&1); eexp=$?
  exp=$(printf '%s' "$exp" | sed "s|$D/||g")
  for be in c rust llvm; do
    if ! "$L" build --aot $be "$D/$f.nv" -o "$D/p_${f}_$be" >/dev/null 2>&1; then
      echo "FAIL $f/$be BUILD_FAIL"; fail=1; continue
    fi
    got=$("$D/p_${f}_$be" "$@" 2>&1); eexp2=$?
    got=$(printf '%s' "$got" | sed "s|$D/||g")
    if [ "$got" == "$exp" ] && [ "$eexp2" == "$eexp" ]; then
      echo "OK $f/$be"
    else
      echo "DIFF $f/$be (exit vm=$eexp aot=$eexp2)"
      echo "--- VM ---"; echo "$exp"
      echo "--- $be ---"; echo "$got"
      fail=1
    fi
  done
}

for f in floats fdiv0 negidx chain arrmix floop fbench catchmsg; do
  check $f
done
exit $fail
