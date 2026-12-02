"""0008: arrays/textos/scopes/préstamos/errores, sin ampliar ownership por accidente.
Oráculos escritos antes de ejecutar; no se toma el consenso VM/AOT como verdad.
"""
CASOS_COMPUESTOS = [
    dict(name='arrays_1000', code='''lista<entero> datos=[];
para i en 0..1000 {datos.agregar(i*i-3*i);}
lista<entero> copia=datos; copia[0]=77; copia[999]=-1; copia.agregar(1000);
entero suma=0; para v en datos {suma=suma+v;}
imprimir(datos.largo()); imprimir(copia.largo()); imprimir(datos[0]);
imprimir(datos[999]); imprimir(copia[0]); imprimir(copia[999]); imprimir(suma);
''',expected='1000\n1001\n0\n995004\n77\n-1\n331335000\n',coverage=[(5,x) for x in ['Array de 1000 elementos','Resize','Copy','Iteración','Escritura','Lectura']]),
    dict(name='arrays_objetos_anidados', code='''estructura Caja { etiqueta:texto, valores:lista<entero> }
estructura Estante { cajas:lista<Caja>, nombre:texto }
sea original=Estante{cajas:[Caja{etiqueta:"a",valores:[1,2]},Caja{etiqueta:"b",valores:[3]}],nombre:"base"};
sea copia=original;
copia.cajas[0].valores[1]=99;
copia.cajas[1].etiqueta="otra";
copia.nombre="copia";
imprimir(original.cajas[0].valores[1]); imprimir(copia.cajas[0].valores[1]);
imprimir(original.cajas[1].etiqueta); imprimir(copia.cajas[1].etiqueta);
imprimir(original.nombre); imprimir(copia.nombre);
lista<texto> textos=["uno","é🚀",""]; sea textos2=textos; textos2[1]="dos";
imprimir(textos[1]); imprimir(textos2[1]);
''',expected='2\n99\nb\notra\nbase\ncopia\né🚀\ndos\n',coverage=[(5,'Array de structs'),(5,'Array de strings')]+[(8,x) for x in ['Struct anidado','Array de structs','Struct con arrays','Nested objects','Copy']]),
    dict(name='arrays_indices_errores', code='''funcion entero obtener(lista<entero> datos, entero indice) {retornar datos[indice];}
entero errores=0; lista<entero> datos=[4,5,6];
para indice en [-9223372036854775807,-1,3,9223372036854775807] {
    intentar {imprimir(obtener(datos,indice));} atrapar(e) {errores=errores+1;}
    intentar {datos[indice]=99; imprimir("fallo");} atrapar(e) {errores=errores+1;}
}
lista<entero> vacia=[];
intentar {imprimir(vacia[0]);} atrapar(e) {errores=errores+1;}
intentar {vacia[0]=1;} atrapar(e) {errores=errores+1;}
imprimir(errores); imprimir(datos[0]); imprimir(datos[1]); imprimir(datos[2]);
imprimir(vacia.largo()); imprimir(obtener(datos,2));
''',expected='10\n4\n5\n6\n0\n6\n',coverage=[(5,'Out-of-bounds'),(27,'Out-of-bounds')]),
    dict(name='prestamos_y_copias', code='''estructura Caja { valores:lista<entero>, total:entero }
funcion vacio sumar(prestado mut entero valor, entero cantidad) {valor=valor+cantidad;}
funcion vacio editar(prestado mut Caja caja) {caja.valores[0]=caja.valores[0]+10; caja.valores.agregar(7); caja.total=caja.total+3;}
funcion vacio delegar(prestado mut Caja caja) {editar(caja);}
funcion vacio por_valor(Caja caja) {caja.valores[0]=999; caja.total=999;}
sea origen=Caja{valores:[1,2],total:4}; sea copia=origen;
delegar(copia); por_valor(origen);
imprimir(origen.valores[0]); imprimir(origen.valores.largo()); imprimir(origen.total);
imprimir(copia.valores[0]); imprimir(copia.valores.largo()); imprimir(copia.total);
''',expected='1\n2\n4\n11\n3\n7\n',coverage=[(8,'Referencias'),(8,'Copy')]),
    dict(name='texto_unicode_operaciones', code='''importar texto;
texto s="aé🚀a";
imprimir(texto_longitud(s)); imprimir(texto_hasta(s,3)); imprimir(texto_buscar(s,"🚀"));
imprimir(texto_find(s,"ausente")); imprimir(texto_contiene(s,"é🚀"));
imprimir(texto_replace(s,"a","ñ")); imprimir(texto_invertir(s));
sea trozos=texto_split("é::🚀::::fin::","::");
imprimir(trozos.largo()); para t en trozos {imprimir("["+t+"]");}
imprimir(texto_hasta("é",0)); imprimir(texto_hasta("é",1));
''',expected='4\naé🚀\n2\n-1\ntrue\nñé🚀ñ\na🚀éa\n5\n[é]\n[🚀]\n[]\n[fin]\n[]\n\né\n',coverage=[(6,x) for x in ['Substring','Búsqueda','Reemplazo','Split','String de 1 carácter','UTF-8','Unicode']]),
    dict(name='texto_tamanos', code='''texto s="x"; entero pasos=0;
mientras pasos<10 {s=s+s; pasos=pasos+1;}
imprimir(s.largo()); imprimir(s==s);
texto kb=s; pasos=0; mientras pasos<10 {s=s+s; pasos=pasos+1;}
imprimir(s.largo()); imprimir(kb.largo());
texto copia=s; copia=copia+"fin";
imprimir(copia.largo()); imprimir(s.largo());
''',expected='1024\ntrue\n1048576\n1024\n1048579\n1048576\n',coverage=[(6,'String de 1 KB'),(6,'String de 1 MB')]),
    dict(name='texto_concat_1000', code='''funcion texto unir(lista<texto> piezas, texto separador) {
    texto salida=""; entero i=0;
    para pieza en piezas {si i>0 {salida=salida+separador;} salida=salida+pieza; i=i+1;}
    retornar salida;
}
texto s=""; para i en 0..1000 {s=s+"é";}
imprimir(s.largo()); imprimir(unir(["a","🚀",""],"|")); imprimir(unir([],","));
entero total=0; para i en 0..1000 {texto temporal="x"+a_texto(i); total=total+temporal.largo();}
imprimir(total);
''',expected='1000\na|🚀|\n\n3890\n',coverage=[(6,'1000 concatenaciones'),(6,'Strings creados/destruidos rápidamente'),(6,'Join')]),
    dict(name='scopes_closures', code='''funcion funcion(entero)->entero fabricar(entero base) {
    entero estado=base;
    sea cierre=funcion(entero paso) {estado=estado+paso; retornar estado;};
    estado=999; retornar cierre;
}
entero valor=7;
{entero valor=13; {entero valor=21; imprimir(valor);} imprimir(valor);}
imprimir(valor);
sea primero=fabricar(10); sea segundo=fabricar(100);
imprimir(primero(1)); imprimir(primero(2)); imprimir(segundo(3)); imprimir(primero(4));
sea funciones=[];
para i en 0..4 {entero factor=i*10; funciones.agregar(funcion(entero n) {retornar n+factor;});}
imprimir(funciones[0](5)); imprimir(funciones[3](5));
''',expected='21\n13\n7\n11\n13\n103\n17\n5\n35\n',coverage=[(0,'Scope'),(0,'Shadowing'),(4,'Funciones anidadas'),(4,'Retorno compuesto')]),
    dict(name='errores_resultado', code='''funcion resultado<entero,texto> positivo(entero n) {si n<0 {retornar error("negativo");} retornar exito(n*2);}
funcion resultado<entero,texto> combinar(entero a, entero b) {
    sea primero=intentar positivo(a); sea segundo=intentar positivo(b); retornar exito(primero+segundo);
}
para i en [-1,0,3] {
    si sea exito(valor)=combinar(i,2) {imprimir(valor);}
    si sea error(mensaje)=combinar(i,2) {imprimir(mensaje);}
}
entero errores=0;
para i en 0..100 {
    intentar {intentar {imprimir(a_entero("no"));} atrapar(e) {errores=errores+1;}
              imprimir(1<<64);} atrapar(e) {errores=errores+1;}
}
imprimir(errores); imprimir(42);
''',expected='negativo\n4\n10\n200\n42\n',coverage=[(4,'Retorno compuesto')]),
    dict(name='scopes_salida_temprana', code='''funcion entero probar(entero limite) {
    entero total=0;
    para i en 0..10 {
        entero valor=i;
        si i==2 {continuar;}
        {entero valor=i*2; total=total+valor;}
        si i==limite {retornar total;}
    }
    retornar total;
}
imprimir(probar(4)); imprimir(probar(9));
''',expected='16\n86\n',coverage=[(3,'Early return')]),
]

CASOS_COMPUESTOS += [
    dict(name='errores_retorno_en_try',code='''funcion entero salir(entero n) {
    intentar {si n>0 {retornar n;}} atrapar(e) {retornar -1;}
    retornar 0;
}
entero total=0;
para i en 0..100 {total=total+salir(i);}
imprimir(total);
intentar {imprimir(a_entero("invalido"));} atrapar(e) {imprimir("capturado");}
imprimir(42);
''',expected='4950\ncapturado\n42\n',coverage=[(3,'Early return')]),
    dict(name='errores_break_continue',code='''entero pasos=0; entero errores=0;
intentar {
    para i en 0..8 {
        intentar {
            pasos=pasos+1;
            si i<3 {continuar;}
            si i==3 {romper;}
        } atrapar(e) {imprimir("fallo");}
    }
    imprimir(pasos);
    imprimir(a_entero("invalido"));
} atrapar(e) {errores=errores+1;}
imprimir(errores); imprimir(pasos);
''',expected='4\n1\n4\n',coverage=[(3,'break'),(3,'continue')]),
    dict(name='prestamo_escalar_error',code='''funcion vacio aumentar(prestado mut entero n) {n=n+1;}
funcion vacio delegar(prestado mut entero n) {aumentar(n);}
funcion vacio editar_y_fallar(prestado mut lista<entero> datos) {
    datos[0]=11; imprimir(datos[3]); datos[0]=99;
}
entero valor=4; delegar(valor); imprimir(valor);
lista<entero> datos=[1,2]; sea copia=datos;
intentar {editar_y_fallar(copia);} atrapar(e) {imprimir("capturado");}
imprimir(datos[0]); imprimir(copia[0]); imprimir(copia[1]);
''',expected='5\ncapturado\n1\n11\n2\n',coverage=[(8,'Referencias'),(5,'Copy')]),
]

CASOS_COMPUESTOS += [
    dict(name='errores_expresion_retorno',code='''funcion entero convertir() {
    intentar {retornar a_entero("invalido");} atrapar(e) {retornar -1;}
}
funcion entero envolver() {retornar convertir()+1;}
para i en 0..100 {si envolver()!=0 {imprimir("fallo");}}
imprimir(convertir()); imprimir(42);
''',expected='-1\n42\n',coverage=[(3,'Early return')]),
    dict(name='errores_unwrap_prestamo',code='''funcion resultado<entero,texto> fallar() {retornar error("esperado");}
funcion resultado<entero,texto> envolver(prestado mut entero valor) {
    intentar {
        {entero local=1; valor=valor+local; sea n=intentar fallar(); retornar exito(n);}
    } atrapar(e) {retornar error("fallo");}
}
entero valor=0;
para i en 0..100 {
    si sea error(mensaje)=envolver(valor) {si mensaje!="esperado" {imprimir("fallo");}}
}
imprimir(valor);
intentar {imprimir(a_entero("invalido"));} atrapar(e) {imprimir("capturado");}
imprimir(42);
''',expected='100\ncapturado\n42\n',coverage=[(4,'Retorno compuesto'),(8,'Referencias')]),
]

CASOS_COMPUESTOS += [dict(name='errores_limite_manejadores', code='''funcion entero anidar(entero n) {
    intentar {si n==0 {retornar 0;} retornar 1+anidar(n-1);}
    atrapar(e) {imprimir(e); retornar -1000;}
}
imprimir(anidar(70));
intentar {imprimir(a_entero("invalido"));} atrapar(e) {imprimir("capturado");}
imprimir(42);
''',expected='Demasiados manejadores intentar anidados\n-937\ncapturado\n42\n',coverage=[])]

CASOS_COMPUESTOS += [dict(name='errores_fallo_en_catch',code='''funcion entero convertir() {
    intentar {retornar a_entero("invalido");}
    atrapar(e) {retornar 1<<64;}
}
intentar {imprimir(convertir());} atrapar(e) {imprimir("exterior");}
imprimir(42);
''',expected='exterior\n42\n',coverage=[])]

CASOS_COMPUESTOS += [dict(name='gc_raices_vivas',code='''estructura Caja { texto_guardado:texto, datos:lista<entero> }
funcion texto conservar(entero n) {
    texto guardado="raiz_"+a_texto(n);
    sea caja=Caja{texto_guardado:guardado+"_caja",datos:[n,n+1,n+2]};
    sea cierre=funcion() {retornar guardado+"_cierre";};
    entero suma=0;
    para i en 0..2000 {
        sea temporal=[i,i+1,i+2,i+3,i+4,i+5,i+6,i+7];
        temporal.agregar(i*2);
        texto texto_temporal="temporal_"+a_texto(i);
        suma=suma+temporal[0]+texto_temporal.largo()-texto_temporal.largo();
    }
    retornar caja.texto_guardado+":"+a_texto(caja.datos[2])+":"+cierre()+":"+a_texto(suma);
}
imprimir(conservar(7)); imprimir(conservar(19));
''',expected='raiz_7_caja:9:raiz_7_cierre:1999000\nraiz_19_caja:21:raiz_19_cierre:1999000\n',coverage=[],sanitizer_gc=True)]
