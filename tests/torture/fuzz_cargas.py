"""0010: generador determinista con oráculo Python independiente, no consenso VM."""
import random

MASK = (1 << 64) - 1


def i64(value):
    return ((value + (1 << 63)) & MASK) - (1 << 63)


def evaluate(op, a, b):
    if op == '+': return i64(a+b)
    if op == '-': return i64(a-b)
    if op == '*': return i64(a*b)
    if op == '&': return i64(a & b)
    if op == '|': return i64(a | b)
    if op == '^': return i64(a ^ b)
    if op == '<<': return i64(a << b)
    if op == '>>': return a >> b
    if op == '/':
        q = abs(a)//abs(b)
        return i64(-q if (a < 0) != (b < 0) else q)
    if op == '%': return a % abs(b)
    raise ValueError(op)


def expression(rng, depth):
    if depth == 0 or rng.randrange(4) == 0:
        v = rng.choice([-9223372036854775807, 9223372036854775807, -1, 0, 1,
                        rng.randint(-100000, 100000)])
        return str(v), v
    op = rng.choice(['+', '-', '*', '&', '|', '^', '/', '%', '<<', '>>'])
    a, av = expression(rng, depth-1)
    if op in ['/', '%']:
        bv = rng.choice([-97, -3, -1, 1, 2, 31]); b = str(bv)
    elif op in ['<<', '>>']:
        bv = rng.randrange(64); b = str(bv)
    else:
        b, bv = expression(rng, depth-1)
    return f'({a} {op} {b})', evaluate(op, av, bv)


def generated(seed):
    r = random.Random(seed)
    code, output = [], []
    for _ in range(12):
        source, value = expression(r, 4)
        code.append(f'imprimir({source});'); output.append(str(value))
    values = [r.randint(-99, 99) for _ in range(12)]
    delta, factor = r.randint(1, 17), r.randint(2, 9)
    code += [f'lista<entero> original={values};', 'sea copia=original;',
             f'copia[0]=copia[0]+{delta};', f'copia.agregar({factor});',
             'entero suma=0; para v en original {suma=suma+v;}',
             'imprimir(suma); imprimir(original[0]); imprimir(copia[0]); imprimir(copia.largo());',
             f'entero factor={factor}; sea cierre=funcion(entero x) {{retornar x*factor;}};',
             f'factor=999; imprimir(cierre({delta}));',
             'funcion vacio cambiar(prestado mut entero x, entero d) {x=x+d; imprimir(a_entero("invalido"));}',
             f'entero estado={values[0]}; entero errores=0;',
             f'intentar {{cambiar(estado,{delta});}} atrapar(e) {{errores=errores+1;}}',
             'imprimir(estado); imprimir(errores);',
             'entero total=0; para i en 0..80 {si i%7==0 {continuar;} si i>60 {romper;} total=total+i;}',
             'imprimir(total);']
    output += list(map(str, [sum(values), values[0], values[0]+delta, 13,
                             factor*delta, values[0]+delta, 1,
                             sum(i for i in range(61) if i%7)]))
    return dict(name=f'semilla_{seed}', seed=seed, code='\n'.join(code)+'\n',
                expected='\n'.join(output)+'\n', coverage=[])


def loads():
    result = []
    def add(name, code, expected, coverage):
        result.append(dict(name=name, code=code, expected=expected, coverage=coverage))
    add('loop_millon', 'entero i=0; entero suma=0; mientras i<1000000 {suma=suma+i; i=i+1;} imprimir(i); imprimir(suma);\n',
        '1000000\n499999500000\n', [(3, 'Loop de 1000000')])
    add('llamadas_millon', 'funcion entero paso(entero x) {retornar (x%97)+1;} entero suma=0; para i en 0..1000000 {suma=suma+paso(i);} imprimir(suma);\n',
        str(sum(i%97+1 for i in range(1000000)))+'\n', [(4, 'Millones de llamadas')])
    add('recursion_100', 'funcion entero bajar(entero n) {si n==0 {retornar 0;} retornar n+bajar(n-1);} imprimir(bajar(100));\n',
        '5050\n', [(3, 'Recursión 100 niveles')])
    code = '''lista<booleano> p=[]; para i en 0..2001 {p.agregar(verdadero);} p[0]=falso; p[1]=falso;
para i en 2..45 {si p[i] {entero j=i*i; mientras j<=2000 {p[j]=falso; j=j+i;}}}
entero cantidad=0; entero suma=0; para i en 2..2001 {si p[i] {cantidad=cantidad+1; suma=suma+i;}}
imprimir(cantidad); imprimir(suma);
'''
    primes = [n for n in range(2,2001) if all(n%d for d in range(2, int(n**0.5)+1))]
    add('criba_2000', code, f'{len(primes)}\n{sum(primes)}\n', [(9, 'Sieve of Eratosthenes'), (9, 'Primalidad')])
    code = '''lista<entero> datos=[]; para i en 0..128 {datos.agregar((i*73)%131-65);}
sea burbuja=datos; para i en 0..128 {entero j=0; mientras j<127-i {si burbuja[j]>burbuja[j+1] {entero t=burbuja[j]; burbuja[j]=burbuja[j+1]; burbuja[j+1]=t;} j=j+1;}}
sea insercion=datos; para i en 1..128 {entero v=insercion[i]; entero j=i; mientras j>0 {si insercion[j-1]<=v {romper;} insercion[j]=insercion[j-1]; j=j-1;} insercion[j]=v;}
sea seleccion=datos; para i en 0..128 {entero m=i; entero j=i+1; mientras j<128 {si seleccion[j]<seleccion[m] {m=j;} j=j+1;} entero t=seleccion[i]; seleccion[i]=seleccion[m]; seleccion[m]=t;}
para i en 0..128 {imprimir(burbuja[i]); imprimir(insercion[i]); imprimir(seleccion[i]);}
imprimir(datos[0]);
'''
    expected=''.join(f'{v}\n'*3 for v in sorted((i*73)%131-65 for i in range(128)))+'-65\n'
    add('ordenaciones_128', code, expected, [(9,n) for n in ['Bubble sort','Insertion sort','Selection sort']]+[(24,'Sorting')])
    code='''lista<entero> datos=[]; para i en 0..1024 {datos.agregar(i*3);}
funcion entero lineal(lista<entero> xs, entero v) {para i en 0..xs.largo() {si xs[i]==v {retornar i;}} retornar -1;}
funcion entero binaria(lista<entero> xs, entero v) {entero a=0; entero b=xs.largo(); mientras a<b {entero m=(a+b)/2; si xs[m]==v {retornar m;} si xs[m]<v {a=m+1;} sino {b=m;}} retornar -1;}
para v en [-1,0,3,1536,3069,3070,3072] {imprimir(lineal(datos,v)); imprimir(binaria(datos,v));}
'''
    add('busquedas_1024', code, ''.join(f'{v//3 if 0<=v<=3069 and v%3==0 else -1}\n'*2 for v in [-1,0,3,1536,3069,3070,3072]), [(9,'Binary search'),(9,'Linear search')])
    code='''lista<lista<entero>> a=[]; lista<lista<entero>> b=[];
para i en 0..16 {lista<entero> fila=[]; lista<entero> otra=[]; para j en 0..16 {fila.agregar(i*2-j); otra.agregar(i+j*3);} a.agregar(fila); b.agregar(otra);}
para i en 0..16 {para j en 0..16 {entero v=0; para k en 0..16 {v=v+a[i][k]*b[k][j];} imprimir(v);}}
'''
    expected=''.join(f'{sum((2*i-k)*(k+3*j) for k in range(16))}\n' for i in range(16) for j in range(16))
    add('matriz_16',code,expected,[(9,'Matrix multiplication'),(24,'Matrix multiplication')])
    # Exactly 1000 nonempty source lines; no implicit claim of an enormous program.
    code='entero total=0;\n'+''.join(f'total=total+{i%101};\n' for i in range(998))+'imprimir(total);\n'
    add('fuente_1000_lineas',code,str(sum(i%101 for i in range(998)))+'\n',[(28,'1000 líneas')])
    add('rangos_valores_copias', '''funcion lista<entero> formar(entero n) {
    sea xs=0..n;
    si n>0 {sea menor=formar(n-1); xs.agregar(menor.largo());}
    retornar xs;
}
sea a=-3..2; sea b=a; b[0]=99; a.agregar(7);
imprimir(a[0]); imprimir(b[0]); imprimir(a.largo()); imprimir(b.largo());
sea inclusivo=2..=5; imprimir(inclusivo.largo()); imprimir(inclusivo[3]);
sea vacio=5..2; imprimir(vacio.largo());
sea xs=formar(3); para x en xs {imprimir(x);}
lista<lista<entero>> filas=[]; para n en 0..4 {filas.agregar(0..n);}
para fila en filas {imprimir(fila.largo());}
intentar {sea malo=0..a_entero("invalido"); imprimir(malo.largo());} atrapar(e) {imprimir("rango fallido");}
imprimir(42);
''', '-3\n99\n6\n5\n4\n5\n0\n0\n1\n2\n3\n0\n1\n2\n3\nrango fallido\n42\n', [])
    return result


CASOS_CARGAS = loads()
