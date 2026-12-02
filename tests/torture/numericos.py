"""Bloque numérico: oráculos Python de precisión arbitraria, no voto entre motores.

Las etiquetas i64/f64 describen la representación de entero/integer y
 decimal/float; no añaden keywords i64/f64 ni tipos de ancho arbitrario.
"""
import json

MIN = -(1 << 63)
MAX = (1 << 63) - 1


def wrap(n):
    return (n + (1 << 63)) % (1 << 64) - (1 << 63)


def literal(n):
    # El lexer positivo no puede representar +2^63.
    return '(-9223372036854775807-1)' if n == MIN else str(n)


def lines(values):
    return ''.join(str(v).lower() + '\n' for v in values)


def numeric_cases():
    values = [0, 1, -1, MIN, MAX, 170, -86]
    numbers = ','.join(literal(v) for v in values)
    # Operandos en funciones y bucles evitan limitar la prueba a constant folding.
    arith = '''funcion entero sumar(entero a, entero b) {retornar a+b;}
funcion entero restar(entero a, entero b) {retornar a-b;}
funcion entero multiplicar(entero a, entero b) {retornar a*b;}
'''
    expected = []
    for a in values:
        for b in values:
            for name, result in [('sumar', a+b), ('restar', a-b), ('multiplicar', a*b)]:
                arith += f'imprimir({name}({literal(a)},{literal(b)}));\n'
                expected.append(wrap(result))
    cases = [dict(name='numeros_wrap', code=arith, expected=lines(expected), coverage=[
        (1, label) for label in ['i64', '0', '1', '-1', 'MIN', 'MAX', 'MIN - 1', 'MAX + 1',
                                'Overflow', 'Underflow', 'Wraparound']]+[(27,'Integer overflow'),(27,'Integer underflow')])]
    code = '''funcion entero dividir(entero a, entero b) {retornar a/b;}
funcion entero resto(entero a, entero b) {retornar a%b;}
'''
    expected = []
    for a in values + [-17, 17]:
        for b in [1, -1, 3, -3, MIN, MAX]:
            # División truncante; resto euclidiano no negativo. No usar float.
            quotient = abs(a)//abs(b) * (-1 if (a < 0) != (b < 0) else 1)
            code += f'imprimir(dividir({literal(a)},{literal(b)})); imprimir(resto({literal(a)},{literal(b)}));\n'
            expected.extend([wrap(quotient), a % abs(b)])
    code += '''entero errores=0;
intentar {imprimir(dividir(7,0));} atrapar(e) {errores=errores+1;}
intentar {imprimir(resto(7,0));} atrapar(e) {errores=errores+1;}
intentar {imprimir(1.5/0.0);} atrapar(e) {errores=errores+1;}
imprimir(errores);
'''
    code += 'imprimir(-17%5); imprimir(-17%-5);\n'
    expected += [3,3,3]
    cases.append(dict(name='numeros_division',code=code,expected=lines(expected),coverage=[
        (1,'División por cero'),(1,'Error de compilación/runtime correcto')]))
    code = f'''funcion entero izquierda(entero valor, entero bits) {{retornar valor << bits;}}
funcion entero derecha(entero valor, entero bits) {{retornar valor >> bits;}}
para valor en [{numbers}] {{ entero bits=0; mientras bits<64 {{
    imprimir(izquierda(valor,bits)); imprimir(derecha(valor,bits)); bits=bits+1;
}} }}
'''
    expected = [result for v in values for b in range(64) for result in [wrap(v << b), v >> b]]
    cases.append(dict(name='numeros_shifts_validos',code=code,expected=lines(expected),coverage=[
        (2,label) for label in ['Shift left','Shift right','0','1','Todos los bits en 1',
                               'Alternancia 10101010','Shift por 0','Shift por 1','Sign extension']]))
    code = '''funcion entero izquierda(entero valor, entero bits) {retornar valor << bits;}
funcion entero derecha(entero valor, entero bits) {retornar valor >> bits;}
entero errores=0;
para bits en [-9223372036854775807,-1,64,65,9223372036854775807] {
    intentar {imprimir(izquierda(1,bits));} atrapar(e) {errores=errores+1;}
    intentar {imprimir(derecha(-8,bits));} atrapar(e) {errores=errores+1;}
}
// Ruta local promovida/asignación (antes se fusionaba sin validar).
entero valor=-8; entero bits=64;
intentar {valor=valor>>bits; imprimir("fallo");} atrapar(e) {errores=errores+1;}
intentar {valor=valor<<bits; imprimir("fallo");} atrapar(e) {errores=errores+1;}
imprimir(valor); imprimir(errores);
// Camino constante y anidamiento con restauración de handler.
intentar {imprimir(1<<64);} atrapar(e) {imprimir("constante");}
intentar {intentar {imprimir(1>>-1);} atrapar(e) {imprimir("interno");}
          imprimir(izquierda(1,63));} atrapar(e) {imprimir("fallo");}
'''
    cases.append(dict(name='numeros_shifts_invalidos',code=code,expected='-8\n12\nconstante\ninterno\n-9223372036854775808\n',coverage=[
        (2,'Shift por tamaño del tipo'),(2,'Shift mayor al tamaño del tipo')]))
    code = f'''para valor en [{numbers}] {{
    imprimir(valor & 255); imprimir(valor | 255); imprimir(valor ^ 255); imprimir(~valor);
    imprimir((valor >> 3) & 31); imprimir((valor & ~248) | (17 << 3));
}}
'''
    expected = [wrap(result) for v in values for result in [v & 255, v | 255, v ^ 255, ~v, (v >> 3) & 31, (v & ~248) | (17 << 3)]]
    cases.append(dict(name='numeros_mascaras',code=code,expected=lines(expected),coverage=[
        (2,label) for label in ['AND','OR','XOR','NOT','Máscaras','Extracción de bits','Inserción de bits']]))
    code = '''imprimir(a_entero(3.9)); imprimir(to_integer(-3.9));
imprimir(a_entero("9223372036854775807")); imprimir(a_entero("-9223372036854775808"));
imprimir(a_entero(" +42 ")); imprimir(a_entero("-0"));
imprimir(a_entero(1.0e100)); imprimir(a_entero(-1.0e100));
imprimir(a_entero(verdadero)); imprimir(a_entero(falso));
'''
    cases.append(dict(name='numeros_conversiones',code=code,expected=lines([3,-3,MAX,MIN,42,0,MAX,MIN,1,0]),coverage=[
        (1,'Truncamiento'),(1,'Saturación')]))
    invalid_int = ['', '+', '-', '2.5', '1e3', '0x10', '1 2', 'NaN', 'inf', str(MAX+1), str(MIN-1), '１２', '42\u00a0']
    invalid_float = ['', '+', '.', '1e', '1e+', '--1', '0x1p2', 'NaN', 'inf', '1e309', '1 2', '１２', '4\u00a0']
    code = 'entero errores=0;\n'
    for fn, strings in [('a_entero',invalid_int),('a_decimal',invalid_float)]:
        for text in strings:
            code += 'intentar {imprimir('+fn+'('+json.dumps(text,ensure_ascii=False)+'));} atrapar(e) {errores=errores+1;}\n'
    code += 'imprimir(errores);\n'
    cases.append(dict(name='numeros_conversiones_invalidas',code=code,expected=lines([len(invalid_int)+len(invalid_float)]),coverage=[(1,'Conversión inválida')]))
    code = '''decimal mitad=0.5; float cuarto=0.25;
imprimir(mitad+cuarto==0.75); imprimir(mitad-cuarto==0.25);
imprimir(mitad*cuarto==0.125); imprimir(mitad/cuarto==2.0);
imprimir(a_decimal("1.25e2")==125.0); imprimir(to_decimal("-.5")==-0.5);
imprimir(a_decimal("+1.")==1.0); imprimir(a_decimal(" 2.5 ")==2.5);
imprimir(a_decimal(9007199254740991)==9007199254740991.0);
imprimir(a_decimal(9007199254740993)==9007199254740992.0);
imprimir(a_entero(-0.0));
'''
    cases.append(dict(name='numeros_decimal',code=code,expected='true\n'*10+'0\n',coverage=[(1,'f64')]))
    return cases


CASOS_NUMERICOS = numeric_cases()
