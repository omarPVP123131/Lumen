"""0014: oráculos fijados antes de ejecutar; no consenso de motores."""
CASOS = [
 dict(name='alias_escalar',code='''funcion vacio editar(prestado mut entero a, prestado mut entero b) {
 a=10; imprimir(b); b=b+7; imprimir(a);
}
entero x=1; editar(x,x); imprimir(x);
''',expected='10\n17\n17\n'),
 dict(name='alias_compuesto_delegado',code='''estructura Caja { datos:lista<entero>, marca:entero }
funcion vacio editar(prestado mut Caja a, prestado mut Caja b) {
 a.datos[0]=10; imprimir(b.datos[0]); b.marca=b.datos[0]+7; imprimir(a.marca);
}
funcion vacio delegar(prestado mut Caja p) {editar(p,p);}
sea x=Caja{datos:[1,2],marca:0}; sea copia=x; delegar(x);
imprimir(x.datos[0]); imprimir(x.marca); imprimir(copia.datos[0]); imprimir(copia.marca);
''',expected='10\n17\n10\n17\n1\n0\n'),
 dict(name='alias_global_observable',code='''entero global=1;
funcion entero leer_global() {retornar global;}
funcion vacio editar(prestado mut entero p) {p=11; imprimir(leer_global()); global=20; imprimir(p);}
editar(global); imprimir(global);
''',expected='11\n20\n20\n'),
 dict(name='copia_desde_prestamo',code='''estructura Caja { datos:lista<entero> }
funcion Caja editar(prestado mut Caja p) {sea copia=p; copia.datos[0]=80; imprimir(p.datos[0]); p.datos[0]=20; retornar copia;}
sea x=Caja{datos:[1,2]}; sea y=editar(x); imprimir(x.datos[0]); imprimir(y.datos[0]);
y.datos[1]=90; imprimir(x.datos[1]);
''',expected='1\n20\n80\n2\n'),
 dict(name='copias_hojas_repetidas',code='''estructura Par { a:lista<entero>, b:lista<entero> }
sea base=[1,2]; sea p=Par{a:base,b:base}; sea q=p;
p.a[0]=10; q.b[1]=20;
imprimir(base); imprimir(p.a); imprimir(p.b); imprimir(q.a); imprimir(q.b);
funcion Par local(Par v) {v.a[1]=99; retornar v;}
sea r=local(p); imprimir(p.a); imprimir(r.a);
''',expected='[1, 2]\n[10, 2]\n[1, 2]\n[1, 2]\n[1, 20]\n[10, 2]\n[10, 99]\n'),
 dict(name='alias_error_confirmado',code='''funcion vacio editar(prestado mut lista<entero> a, prestado mut lista<entero> b) {
 a[0]=30; b[1]=a[0]+1; a[9]=100;
}
sea x=[1,2]; intentar {editar(x,x);} atrapar(e) {imprimir("atrapado");} imprimir(x);
''',expected='atrapado\n[30, 31]\n'),
 dict(name='alias_resultado_confirmado',code='''funcion resultado<entero,texto> editar(prestado mut entero a, prestado mut entero b) {
 a=30; b=a+1; sea imposible=intentar error("salida"); retornar exito(0);
}
entero x=1; imprimir(editar(x,x)); imprimir(x);
''',expected='error(salida)\n31\n'),
 dict(name='cierres_instancia_copia',code='''funcion funcion(entero)->entero fabricar(entero inicio) {
 entero estado=inicio; retornar funcion(entero delta) {estado=estado+delta; retornar estado;};
}
sea a=fabricar(1); sea b=a; sea c=fabricar(1);
imprimir(a(2)); imprimir(b(3)); imprimir(a(4)); imprimir(c(1));
''',expected='3\n6\n10\n2\n'),
 dict(name='captura_desde_prestamo',code='''funcion funcion(entero)->entero fabricar(prestado mut entero p) {
 sea f=funcion(entero n) {p=p+n; retornar p;}; p=50; retornar f;
}
entero x=1; sea f=fabricar(x); imprimir(x); imprimir(f(2)); imprimir(f(3)); imprimir(x);
''',expected='50\n3\n6\n50\n'),
 dict(name='anotaciones_compatibles',code='''estructura Caja { datos:lista<entero> }
funcion Caja local(prestado Caja p) {p.datos[0]=20; retornar p;}
funcion Caja anterior(dueno Caja p) {retornar p;}
funcion Caja ingles(owner Caja p) {retornar p;}
sea x=Caja{datos:[1,2]}; sea a=local(x); sea b=anterior(x); sea c=ingles(x);
b.datos[0]=30; c.datos[1]=40; imprimir(x.datos); imprimir(a.datos); imprimir(b.datos); imprimir(c.datos);
''',expected='[1, 2]\n[20, 2]\n[30, 2]\n[1, 40]\n'),
 dict(name='scopes_repetidos',code='''funcion vacio editar(prestado mut entero a, prestado mut entero b) {a=a+1; b=b+2;}
entero x=0; para i en 0..64 {entero x=i; editar(x,x); si x!=i+3 {imprimir("fallo");}}
para i en 0..64 {editar(x,x);} imprimir(x);
''',expected='192\n'),
 dict(name='hilos_y_canales',code='''estructura Caja { datos:lista<entero>, nombre:texto }
funcion Caja trabajo(Caja c) {c.datos[0]=c.datos[0]+10; c.nombre=c.nombre+"!"; retornar c;}
sea origen=Caja{datos:[1,2],nombre:"base"}; sea handles=[];
para i en 0..8 {handles.agregar(__hilo_lanzar("trabajo",origen));}
sea canal=__canal_nuevo(); __canal_enviar(canal,origen); origen.datos[1]=30;
entero suma=0; para h en handles {Caja c=__hilo_esperar(h); suma=suma+c.datos[0]+c.datos[1];}
Caja recibido=__canal_recibir(canal); recibido.datos[0]=50;
imprimir(suma); imprimir(origen.datos); imprimir(recibido.datos);
''',expected='104\n[1, 30]\n[50, 2]\n'),
 dict(name='presion_raices_vivas',gc=True,code='''estructura Caja { datos:lista<entero>, texto:texto }
funcion funcion(entero)->entero fabricar(entero base) {entero estado=base; retornar funcion(entero n) {estado=estado+n; retornar estado;};}
funcion entero mantener(entero base) {
 sea vivo=Caja{datos:[base,base+1],texto:"é🚀"}; sea copia=vivo; sea f=fabricar(base); sea alias=f;
 para i en 0..4096 {sea temporal=Caja{datos:[i,i+1],texto:"temporal_"+a_texto(i)}; si temporal.datos[0]!=i {imprimir("fallo");}}
 copia.datos[0]=999; imprimir(vivo.datos); imprimir(vivo.texto); imprimir(copia.datos[0]); imprimir(f(1)); imprimir(alias(2));
 retornar vivo.datos[1];
}
imprimir(mantener(10)); imprimir(mantener(20));
''',expected='[10, 11]\né🚀\n999\n11\n13\n11\n[20, 21]\né🚀\n999\n21\n23\n21\n'),
]

CASOS += [
 dict(name='mapas_aislamiento',code='''sea base=[1,2]; sea m=__map_poner(__map_nuevo(),"k",base); sea n=m;
lista<entero> a=__map_obtener(m,"k"); a[0]=10; n=__map_poner(n,"k",a);
lista<entero> b=__map_obtener(n,"k"); b[1]=20;
imprimir(base); imprimir(__map_obtener(m,"k")); imprimir(__map_obtener(n,"k")); imprimir(b);
''',expected='[1, 2]\n[1, 2]\n[10, 2]\n[10, 20]\n'),
 dict(name='wrappers_patrones_valor',code='''enum Sobre { Datos(lista<entero>), Vacio }
sea base=[1,2]; sea e=Sobre::Datos(base); sea r=exito(base); sea o=algun(base); sea t=(base,base);
si sea Sobre::Datos(a)=e {a[0]=10; imprimir(a);}
si sea exito(a)=r {a[0]=20; imprimir(a);}
si sea algun(a)=o {a[0]=30; imprimir(a);}
sea a=t.0; a[0]=40; imprimir(a); imprimir(base);
si sea Sobre::Datos(a)=e {imprimir(a);} si sea exito(a)=r {imprimir(a);} si sea algun(a)=o {imprimir(a);} imprimir(t.0); imprimir(t.1);
''',expected='[10, 2]\n[20, 2]\n[30, 2]\n[40, 2]\n[1, 2]\n[1, 2]\n[1, 2]\n[1, 2]\n[1, 2]\n[1, 2]\n'),
 dict(name='alias_delegacion_global',code='''entero global=1;
funcion vacio interno(prestado mut entero p) {p=p+1;}
funcion vacio externo(prestado mut entero p, prestado mut entero q) {interno(p); imprimir(global); q=q+10; imprimir(p); imprimir(global);}
externo(global,global); imprimir(global);
''',expected='2\n12\n12\n12\n'),
 dict(name='borrowed_alias_caliente',code='''function void edit(borrowed mut entero a, borrowed mut entero b) {a=a+1; b=b+2;}
entero x=0; para i en 0..128 {edit(x,x);} imprimir(x);
''',expected='384\n'),
]

CASOS += [dict(name='anotacion_owner_mutacion_local',code='''estructura Caja { datos:lista<entero>, marca:entero }
funcion Caja local(dueno Caja p) {p.datos[0]=20; p.marca=30; retornar p;}
funcion lista<entero> ingles(owner lista<entero> p) {p[0]=40; retornar p;}
sea x=Caja{datos:[1,2],marca:3}; sea y=local(x); sea z=ingles(x.datos);
imprimir(x.datos); imprimir(x.marca); imprimir(y.datos); imprimir(y.marca); imprimir(z);
''',expected='[1, 2]\n3\n[20, 2]\n30\n[40, 2]\n')]

CASOS += [dict(name='prestamo_global_desde_funcion',code='''entero compartido=1;
funcion vacio sumar(prestado mut entero p) {p=p+5;}
funcion vacio ejecutar() {sumar(compartido);}
ejecutar(); imprimir(compartido);
''',expected='6\n')]

CASOS += [dict(name='prestamo_global_con_sombra',code='''entero compartido=1;
funcion vacio sumar(prestado mut entero p) {p=p+5;}
funcion vacio ejecutar() {entero compartido=40; sumar(compartido); imprimir(compartido); {entero compartido=60; sumar(compartido); imprimir(compartido);} imprimir(compartido);}
ejecutar(); imprimir(compartido);
''',expected='45\n65\n45\n1\n')]

CASOS += [dict(name='recursos_identidad_compuesta_transferida',code='''estructura Caja { recursos:lista<cualquiera> }
funcion Caja eco(Caja c) {retornar c;}
sea l=(intentar __tcp_listener_open("127.0.0.1",0,8));
sea puerto=(intentar __tcp_listener_port(l));
sea cliente=(intentar __tcp_open("127.0.0.1",puerto,1000));
sea servidor=(intentar __tcp_listener_accept(l,1000));
sea caja=Caja{recursos:[l,cliente,servidor]}; sea copia=caja;
sea hilo=__hilo_lanzar("eco",copia); Caja devuelta=__hilo_esperar(hilo);
sea canal=__canal_nuevo(); __canal_enviar(canal,devuelta); Caja recibida=__canal_recibir(canal);
imprimir(recibida.recursos[0]==l); imprimir(recibida.recursos[1]==cliente); imprimir(recibida.recursos[2]==servidor);
imprimir(__tcp_listener_close(recibida.recursos[0])); imprimir(__tcp_listener_port(l));
imprimir(__tcp_send_bytes(cliente,[0,128,255],1000));
para i en 0..3 {imprimir(__tcp_receive_bytes(recibida.recursos[2],1,1000));}
imprimir(__tcp_close(recibida.recursos[1])); imprimir(__tcp_send_bytes(copia.recursos[1],[65],1000));
imprimir(__tcp_close(servidor));
''',expected='true\ntrue\ntrue\nexito(true)\nerror(TCP_CERRADA)\nexito(3)\nexito([0])\nexito([128])\nexito([255])\nexito(true)\nerror(TCP_CERRADA)\nexito(true)\n')]
