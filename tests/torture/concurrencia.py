"""0009: concurrencia acotada; oráculos por valor, sin orden del scheduler."""
CASOS_CONCURRENCIA = [
 dict(name='hilos_grupos',code='''
funcion entero calcular(entero n) {entero suma=0; para i en 0..100 {suma=suma+n+i;} retornar suma;}
para cantidad en [2,4,8,16] {
    sea handles=[];
    para i en 0..cantidad {handles.agregar(__hilo_lanzar("calcular",i));}
    entero suma=0; para h en handles {suma=suma+a_entero(__hilo_esperar(h));}
    imprimir(suma);
}
''',expected='10000\n20400\n42400\n91200\n',coverage=[(17,x) for x in ['2 threads','4 threads','8 threads','16 threads']]+[(22,'Threads')]),
 dict(name='hilos_ids_vivos',code='''
funcion entero identidad(entero n) {retornar n;}
sea a=__hilo_lanzar("identidad",10); sea b=__hilo_lanzar("identidad",20); sea c=__hilo_lanzar("identidad",30);
imprimir(__hilo_esperar(a));
sea d=__hilo_lanzar("identidad",40);
imprimir(__hilo_esperar(b)); imprimir(__hilo_esperar(c)); imprimir(__hilo_esperar(d));
si sea error(mensaje)=__hilo_esperar(a) {imprimir("consumido");}
imprimir(42);
''',expected='10\n20\n30\n40\nconsumido\n42\n',coverage=[]),
 dict(name='canal_fifo_copia',code='''
estructura Caja { nombre:texto, datos:lista<entero> }
sea canal=__canal_nuevo(); sea caja=Caja{nombre:"é🚀",datos:[1,2]};
__canal_enviar(canal,caja); caja.datos[0]=99; caja.nombre="otro";
__canal_enviar(canal,Caja{nombre:"segundo",datos:[3]});
Caja recibido=__canal_recibir(canal); recibido.datos[1]=77;
imprimir(recibido.nombre); imprimir(recibido.datos[0]); imprimir(caja.datos[1]);
Caja siguiente=__canal_recibir(canal); imprimir(siguiente.nombre); imprimir(siguiente.datos[0]);
''',expected='é🚀\n1\n2\nsegundo\n3\n',coverage=[(17,'Channel')]),
 dict(name='canal_productores',code='''
funcion entero producir(cualquiera canal, entero base, entero n, entero cero1, entero cero2) {
    para i en 0..n {__canal_enviar(canal,base+i);} retornar n;
}
sea canal=__canal_nuevo(); sea handles=[];
para i en 0..4 {handles.agregar(__hilo_lanzar("producir",canal,i*1000,32,0,0));}
entero suma=0; para i en 0..128 {suma=suma+a_entero(__canal_recibir(canal));}
entero cantidad=0; para h en handles {cantidad=cantidad+a_entero(__hilo_esperar(h));}
imprimir(cantidad); imprimir(suma);
''',expected='128\n193984\n',coverage=[(17,'Producer/consumer'),(17,'Multiple producers'),(30,'Multithread application')]),
 dict(name='canal_consumidores',code='''
funcion cualquiera consumir(cualquiera datos, cualquiera listos, entero a, entero b, entero c) {
    __canal_enviar(listos,1); retornar __canal_recibir(datos);
}
sea datos=__canal_nuevo(); sea listos=__canal_nuevo();
sea a=__hilo_lanzar("consumir",datos,listos,0,0,0); sea b=__hilo_lanzar("consumir",datos,listos,0,0,0);
__canal_recibir(listos); __canal_recibir(listos);
__canal_enviar(datos,10); __canal_enviar(datos,20);
sea x=__hilo_esperar(a); sea y=__hilo_esperar(b);
si sea error(mensaje)=x {imprimir("fallo consumidor");} sino {imprimir(x+y);}
imprimir(42);
''',expected='30\n42\n',coverage=[(17,'Multiple consumers')]),
 dict(name='hilo_valores_aislados',code='''
estructura Caja { nombre:texto, datos:lista<entero> }
funcion Caja editar(Caja caja) {caja.datos[0]=77; caja.nombre=caja.nombre+"_hilo"; retornar caja;}
sea original=Caja{nombre:"raiz",datos:[1,2]};
sea h=__thread_spawn("editar",original); original.datos[1]=88;
Caja nuevo=__thread_join(h); nuevo.datos.agregar(3);
imprimir(original.nombre); imprimir(original.datos[0]); imprimir(original.datos[1]);
imprimir(nuevo.nombre); imprimir(nuevo.datos[0]); imprimir(nuevo.datos[1]); imprimir(nuevo.datos.largo());
''',expected='raiz\n1\n88\nraiz_hilo\n77\n2\n3\n',coverage=[]),
 dict(name='tareas_comparten_canal',code='''
funcion cualquiera consumir(cualquiera canal) {retornar __canal_recibir(canal);}
sea canal=__channel_new(); __channel_send(canal,21); __channel_send(canal,22);
sea a=__task_spawn("consumir",canal); sea b=__tarea_lanzar("consumir",canal);
sea x=__task_await(a); sea y=__tarea_esperar(b);
si sea error(mensaje)=x {imprimir("fallo tarea");} sino {imprimir(x+y);}
imprimir(42);
''',expected='43\n42\n',coverage=[]),
 dict(name='errores_worker_resultado',code='''
funcion entero fallar(entero n) {retornar a_entero("invalido");}
funcion entero identidad(entero n) {retornar n;}
sea h=__hilo_lanzar("fallar",0); sea t=__tarea_lanzar("fallar",0);
si sea error(mensaje)=__hilo_esperar(h) {imprimir("error hilo");}
si sea error(mensaje)=__tarea_esperar(t) {imprimir("error tarea");}
sea bueno=__hilo_lanzar("identidad",42); imprimir(__hilo_esperar(bueno));
''',expected='error hilo\nerror tarea\n42\n',coverage=[]),
 dict(name='mutex_callback_errores',code='''
funcion entero sumar(entero n) {retornar n+1;}
funcion entero fallar(entero n) {retornar a_entero("invalido");}
sea m=__mutex_nuevo(); imprimir(__mutex_bloquear(m,"sumar",4));
si sea error(mensaje)=__mutex_bloquear(m,"fallar",0) {imprimir("error callback");}
imprimir(__mutex_lock(m,"sumar",41));
''',expected='5\nerror callback\n42\n',coverage=[(17,'Mutex')]),
]

CASOS_CONCURRENCIA += [
 dict(name='hilos_modulo_publico',code='''importar hilos;
funcion entero doble(entero n) {retornar n*2;}
sea h=hilos_thread_spawn1("doble",21); imprimir(hilos_hilo_esperar(h));
sea t=hilos_tarea_lanzar1("doble",22); imprimir(hilos_task_await(t));
sea c=hilos_channel_new(); hilos_canal_enviar(c,"é🚀"); imprimir(hilos_channel_recv(c));
sea m=hilos_mutex_new(); imprimir(hilos_mutex_bloquear(m,"doble",23));
''',expected='42\n44\né🚀\n46\n',coverage=[]),
 dict(name='mutex_callbacks_anidados',code='''funcion entero interno(entero n) {retornar n+1;}
funcion entero fallar(entero n) {retornar a_entero("invalido");}
funcion entero externo(lista<texto> ids) {
    sea antes=__mutex_bloquear(ids[1],"interno",10);
    si sea error(mensaje)=__mutex_bloquear(ids[1],"fallar",0) {imprimir("interno fallido");}
    retornar a_entero(antes)+a_entero(__mutex_bloquear(ids[1],"interno",30));
}
sea a=__mutex_nuevo(); sea b=__mutex_nuevo();
intentar {imprimir(__mutex_bloquear(a,"externo",[a,b])); imprimir(a_entero("invalido"));}
atrapar(e) {imprimir("exterior");}
imprimir(__mutex_bloquear(a,"interno",41));
''',expected='interno fallido\n42\nexterior\n42\n',coverage=[]),
 dict(name='canales_creados_en_workers',code='''funcion texto crear(entero n) {
    sea c=__canal_nuevo(); __canal_enviar(c,n); retornar c;
}
sea handles=[]; para i en 0..16 {handles.agregar(__hilo_lanzar("crear",i));}
entero suma=0; para h en handles {sea c=__hilo_esperar(h); suma=suma+a_entero(__canal_recibir(c));}
imprimir(suma);
''',expected='120\n',coverage=[]),
]
