"""Casos pequeños, con oráculos; no simulan cargas extremas no ejecutadas."""
# coverage: (section, exact catalog label). The label only covers inputs in code.
CASOS = [
    dict(name='hello', code='imprimir("Hola, LÚMEN");\n', expected='Hola, LÚMEN\n', coverage=[(0,'Hello World'),(0,'VM'),(0,'JIT'),(0,'Native'),(0,'Sin std'),(6,'UTF-8'),(6,'Unicode'),(30,'Hello World')]),
    dict(name='variables', code='''// Comentario
entero x = 2; const entero limite = 3;
imprimir(x + limite * 4);
imprimir(x < limite); imprimir(verdadero && !falso);
{ entero x = 9; imprimir(x); }
imprimir(x);
''',expected='14\ntrue\ntrue\n9\n2\n',coverage=[(0,x) for x in ['Variables','Constantes','Comentarios','Scope','Shadowing','Operadores aritméticos','Comparaciones','Booleanos']]+[(30,'Calculadora')]),
    dict(name='control', code='''entero total = 0; entero i = 0;
mientras i < 1000 { i = i + 1; si i == 3 { continuar; } si i == 10 { romper; } total = total + i; }
imprimir(total);
si total == 42 { imprimir("si"); } sino { imprimir("no"); }
entero suma = 0; para n en [1,2,3] { suma = suma + n; }
imprimir(suma);
''',expected='42\nsi\n6\n',coverage=[(0,x) for x in ['if','else','while','for','break','continue']]+[(3,x) for x in ['if','else','while','for','break','continue']]),
    dict(name='loop1000',code='entero i=0; mientras i<1000 {i=i+1;} imprimir(i);\n',expected='1000\n',coverage=[(3,'Loop de 1000 iteraciones')]),
    dict(name='funciones',code='''funcion entero doble(entero n) { retornar n*2; }
funcion entero cero() { retornar 0; }
funcion entero fib(entero n) { si n<2 {retornar n;} retornar fib(n-1)+fib(n-2); }
imprimir(doble(21)); imprimir(cero()); imprimir(fib(10));
''',expected='42\n0\n55\n',coverage=[(0,x) for x in ['Funciones','Parámetros','Retornos','Recursión']]+[(4,x) for x in ['Función sin argumentos','Un argumento','Retorno simple','Recursión']]+[(9,'Fibonacci recursivo')]),
    dict(name='listas',code='''lista<entero> xs=[]; imprimir(xs.largo()); xs.agregar(3); imprimir(xs[0]); xs[0]=7; imprimir(xs[0]);
lista<entero> copia=xs; copia[0]=9; imprimir(xs[0]); imprimir(copia[0]);
para n en xs {imprimir(n);}
lista<lista<entero>> matriz=[[1,2],[3,4]]; imprimir(matriz[1][0]);
''',expected='0\n3\n7\n7\n9\n7\n3\n',coverage=[(0,'Arrays')]+[(5,x) for x in ['Array vacío','Array de 1 elemento','Array multidimensional','Indexación','Escritura','Lectura','Iteración','Resize','Copy']]),
    dict(name='strings',code='''texto vacio=""; imprimir(vacio); imprimir("ASCII"); imprimir("é🚀"); imprimir("a"+"b"); imprimir("a"=="a"); imprimir(a_texto(42)); imprimir(a_entero("42"));
''',expected='\nASCII\né🚀\nab\ntrue\n42\n42\n',coverage=[(0,'Strings')]+[(6,x) for x in ['String vacío','String ASCII','Concatenación','Comparación','Conversión número → string','Conversión string → número']]),
    dict(name='structs',code='''estructura Punto { x:entero, nombre:texto }
sea p=Punto{x:7,nombre:"uno"}; sea q=p; q.x=9; imprimir(p.x); imprimir(q.x); imprimir(p.nombre);
''',expected='7\n9\nuno\n',coverage=[(0,'Structs')]+[(8,x) for x in ['Struct pequeño','Struct con strings','Copy']]),
    dict(name='shadow_funcion',code='''funcion entero valores() { retornar 11; }
funcion entero local() { lista<entero> valores=[2,3]; valores.agregar(4); retornar valores[2]; }
imprimir(local()); imprimir(valores());
''',expected='4\n11\n',coverage=[(0,'Shadowing')]),
    dict(name='algoritmos',code='''funcion entero gcd(entero a, entero b) { mientras b!=0 {entero t=b;b=a%b;a=t;} retornar a; }
funcion entero fact(entero n) { si n<2 {retornar 1;} retornar n*fact(n-1); }
funcion entero fib(entero n) { entero a=0;entero b=1;entero i=0; mientras i<n {entero t=a+b;a=b;b=t;i=i+1;} retornar a; }
imprimir(gcd(48,18)); imprimir(fact(10)); imprimir(fib(20));
''',expected='6\n3628800\n6765\n',coverage=[(9,x) for x in ['GCD','Factorial','Fibonacci iterativo']]+[(30,'Fibonacci')]),
    dict(name='bitwise',code='imprimir(5 & 3); imprimir(5 | 3); imprimir(5 ^ 3); imprimir(~0); imprimir(1 << 3); imprimir(8 >> 2);\n',expected='1\n7\n6\n-1\n8\n2\n',coverage=[(2,x) for x in ['AND','OR','XOR','NOT','Shift left','Shift right']]),
    dict(name='bounds',code='''entero errores=0;
intentar { sea xs=[1]; imprimir(xs[2]); } atrapar(e) {errores=errores+1;}
intentar { imprimir(a_entero("no es un número")); } atrapar(e) {errores=errores+1;}
imprimir(errores);
''',expected='2\n',coverage=[(5,'Out-of-bounds'),(1,'Conversión inválida'),(27,'Out-of-bounds')]),
    dict(name='hot',code='''funcion entero siguiente(entero n) {retornar n+1;}
entero i=0; mientras i<10000 {i=siguiente(i);} imprimir(i);
''',expected='10000\n',coverage=[(4,'Hot function'),(4,'Hot loop')]),
]
