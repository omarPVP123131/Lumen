/* Opaque TCP links: one GC link per heap, atomic shared core across threads.
   Never put the fd in Val.i. Detached transport links own an explicit ref. */
#if defined(__linux__)
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <fcntl.h>
#include <poll.h>

typedef struct { int fd; unsigned refs; pthread_mutex_t mu; unsigned char http_phase; } LwTcp;
static void _tcp_release(LwTcp* r) {
  if (__atomic_sub_fetch(&r->refs,1,__ATOMIC_ACQ_REL)==0) {
    if (r->fd>=0) close(r->fd);
    pthread_mutex_destroy(&r->mu); free(r);
  }
}
static void _tcp_drop_payload(void* p) { _tcp_release(*(LwTcp**)p); }
static Val _tcp_link(LwTcp* r, int detached) {
  Val v=_v_void();
  __atomic_add_fetch(&r->refs,1,__ATOMIC_RELAXED);
  LwTcp** p=detached ? (LwTcp**)malloc(sizeof(*p)) : (LwTcp**)_rt_alloc_kind(sizeof(*p),LW_GC_KIND_TCP_LINK,0);
  if (!p) { _tcp_release(r); return _res(_v_str("TCP_RECURSOS"),0); }
  *p=r;
  v.t=T_TCP; v.p=(Val*)p; return v;
}
static Val _tcp_detach(Val v) { Val copy=_tcp_link(*(LwTcp**)v.p,1); if(copy.t==T_TCP)copy.t=v.t; return copy; }
static Val _tcp_adopt(Val v) { Val copy=_tcp_link(*(LwTcp**)v.p,0); if(copy.t==T_TCP)copy.t=v.t; return copy; }
static void _tcp_free_detached(Val v) { _tcp_drop_payload(v.p); free(v.p); }
static int64_t _tcp_now(void) {
  struct timespec ts; clock_gettime(CLOCK_MONOTONIC,&ts);
  return (int64_t)ts.tv_sec*1000+ts.tv_nsec/1000000;
}
static int _tcp_integer(Val v,int64_t min,int64_t max,int64_t* n) {
  v=_deref(v); if(v.t!=T_INT || v.i<min || v.i>max)return 0; *n=v.i;return 1;
}
static int _tcp_ready(int fd,short events,int64_t end) {
  for (;;) {
    int64_t left=end-_tcp_now(); if(left<=0)return 0;
    struct pollfd p={fd,events,0}; int n=poll(&p,1,(int)left);
    if(n>0)return 1;
    if(n==0)return 0;
    if(errno!=EINTR)return -1;
  }
}
/* 1 acquired, 0 deadline, -1 resource failure; never block indefinitely. */
static int _tcp_lock(LwTcp* r,int64_t end) {
  for(;;) {
    if(_tcp_now()>=end)return 0;
    int e=pthread_mutex_trylock(&r->mu); if(!e)return 1;
    if(e!=EBUSY)return -1;
    struct timespec ts={0,1000000}; nanosleep(&ts,NULL);
  }
}
static Val _tcp_error(const char* s) { return _res(_v_str(s),0); }
static Val _tcp_open(Val* a,int n) {
  if(n!=3)return _tcp_error("TCP_ARGUMENTOS");
  Val ip=_deref(a[0]);int64_t port,ms;
  if(ip.t!=T_STR || !_tcp_integer(a[1],1,65535,&port) || !_tcp_integer(a[2],1,300000,&ms))return _tcp_error("TCP_ARGUMENTOS");
  struct sockaddr_storage addr;memset(&addr,0,sizeof(addr));socklen_t len;
  int family;
  struct sockaddr_in* v4=(struct sockaddr_in*)&addr;
  struct sockaddr_in6* v6=(struct sockaddr_in6*)&addr;
  if(inet_pton(AF_INET,ip.s,&v4->sin_addr)==1) {
    family=AF_INET;v4->sin_family=AF_INET;v4->sin_port=htons((uint16_t)port);len=sizeof(*v4);
  } else if(inet_pton(AF_INET6,ip.s,&v6->sin6_addr)==1) {
    family=AF_INET6;v6->sin6_family=AF_INET6;v6->sin6_port=htons((uint16_t)port);len=sizeof(*v6);
  } else return _tcp_error("TCP_DIRECCION");
  int64_t end=_tcp_now()+ms;
  int fd=socket(family,SOCK_STREAM|SOCK_NONBLOCK|SOCK_CLOEXEC,0);
  if(fd<0)return _tcp_error("TCP_RECURSOS");
  int status=connect(fd,(struct sockaddr*)&addr,len);
  if(status<0) {
    if(errno!=EINPROGRESS && errno!=EINTR) {close(fd);return _tcp_error("TCP_CONEXION");}
    status=_tcp_ready(fd,POLLOUT,end);
    if(status<=0){close(fd);return _tcp_error(status==0?"TCP_PLAZO":"TCP_CONEXION");}
    int e=0;socklen_t elen=sizeof(e);
    if(getsockopt(fd,SOL_SOCKET,SO_ERROR,&e,&elen)<0 || e) {close(fd);return _tcp_error("TCP_CONEXION");}
  }
  LwTcp* r=(LwTcp*)calloc(1,sizeof(*r));
  if(!r){close(fd);return _tcp_error("TCP_RECURSOS");}
  if(pthread_mutex_init(&r->mu,NULL)){free(r);close(fd);return _tcp_error("TCP_RECURSOS");}
  r->fd=fd;r->refs=1;
  Val v=_tcp_link(r,0);_tcp_release(r);
  return v.t==T_TCP ? _res(v,1) : v;
}
/* Listener and connection share only the private descriptor core, never tags. */
static Val _tcp_listener_open(Val* a,int n) {
  if(n!=3)return _tcp_error("TCP_ARGUMENTOS");
  Val ip=_deref(a[0]);int64_t port,backlog;
  if(ip.t!=T_STR || !_tcp_integer(a[1],0,65535,&port) || !_tcp_integer(a[2],1,128,&backlog))return _tcp_error("TCP_ARGUMENTOS");
  struct sockaddr_storage addr;memset(&addr,0,sizeof(addr));socklen_t len;int family;
  struct sockaddr_in* v4=(struct sockaddr_in*)&addr;
  struct sockaddr_in6* v6=(struct sockaddr_in6*)&addr;
  if(inet_pton(AF_INET,ip.s,&v4->sin_addr)==1) {
    family=AF_INET;v4->sin_family=AF_INET;v4->sin_port=htons((uint16_t)port);len=sizeof(*v4);
  } else if(inet_pton(AF_INET6,ip.s,&v6->sin6_addr)==1) {
    family=AF_INET6;v6->sin6_family=AF_INET6;v6->sin6_port=htons((uint16_t)port);len=sizeof(*v6);
  } else return _tcp_error("TCP_DIRECCION");
  int fd=socket(family,SOCK_STREAM|SOCK_NONBLOCK|SOCK_CLOEXEC,0);
  if(fd<0)return _tcp_error("TCP_RECURSOS");
  if(family==AF_INET6) { int yes=1;if(setsockopt(fd,IPPROTO_IPV6,IPV6_V6ONLY,&yes,sizeof(yes))<0){close(fd);return _tcp_error("TCP_RECURSOS");} }
  if(bind(fd,(struct sockaddr*)&addr,len)<0 || listen(fd,(int)backlog)<0){close(fd);return _tcp_error("TCP_ESCUCHA");}
  LwTcp* r=(LwTcp*)calloc(1,sizeof(*r));if(!r){close(fd);return _tcp_error("TCP_RECURSOS");}
  if(pthread_mutex_init(&r->mu,NULL)){free(r);close(fd);return _tcp_error("TCP_RECURSOS");}
  r->fd=fd;r->refs=1;Val v=_tcp_link(r,0);_tcp_release(r);
  if(v.t!=T_TCP)return v;v.t=T_TCP_LISTENER;return _res(v,1);
}
static Val _tcp_listener_port(Val* a,int n) {
  if(n!=1)return _tcp_error("TCP_ARGUMENTOS");Val v=_deref(a[0]);
  if(v.t!=T_TCP_LISTENER || !v.p)return _tcp_error("TCP_ARGUMENTOS");
  LwTcp* r=*(LwTcp**)v.p;int e=pthread_mutex_trylock(&r->mu);
  if(e)return _tcp_error(e==EBUSY?"TCP_OCUPADA":"TCP_RECURSOS");
  if(r->fd<0){pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_CERRADA");}
  struct sockaddr_storage addr;socklen_t len=sizeof(addr);memset(&addr,0,sizeof(addr));
  int rc=getsockname(r->fd,(struct sockaddr*)&addr,&len);pthread_mutex_unlock(&r->mu);
  if(rc<0)return _tcp_error("TCP_IO");
  int port=addr.ss_family==AF_INET ? ntohs(((struct sockaddr_in*)&addr)->sin_port) : ntohs(((struct sockaddr_in6*)&addr)->sin6_port);
  return _res(_v_int(port),1);
}
static Val _tcp_listener_accept(Val* a,int n) {
  if(n!=2)return _tcp_error("TCP_ARGUMENTOS");Val v=_deref(a[0]);int64_t ms;
  if(v.t!=T_TCP_LISTENER || !v.p || !_tcp_integer(a[1],1,300000,&ms))return _tcp_error("TCP_ARGUMENTOS");
  LwTcp* r=*(LwTcp**)v.p;int64_t end=_tcp_now()+ms;int acquired=_tcp_lock(r,end);
  if(acquired<=0)return _tcp_error(acquired==0?"TCP_PLAZO":"TCP_RECURSOS");
  if(r->fd<0){pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_CERRADA");}
  int fd;
  for(;;) {
    if(_tcp_now()>=end){pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_PLAZO");}
    fd=accept4(r->fd,NULL,NULL,SOCK_NONBLOCK|SOCK_CLOEXEC);
    if(fd>=0)break;
    if(errno==EINTR)continue;
    if(errno==EAGAIN || errno==EWOULDBLOCK) {
      int ready=_tcp_ready(r->fd,POLLIN,end);if(ready>0)continue;
      pthread_mutex_unlock(&r->mu);return _tcp_error(ready==0?"TCP_PLAZO":"TCP_IO");
    }
    int exhausted=errno==EMFILE || errno==ENFILE || errno==ENOBUFS || errno==ENOMEM;
    pthread_mutex_unlock(&r->mu);return _tcp_error(exhausted?"TCP_RECURSOS":"TCP_IO");
  }
  pthread_mutex_unlock(&r->mu);
  LwTcp* client=(LwTcp*)calloc(1,sizeof(*client));if(!client){close(fd);return _tcp_error("TCP_RECURSOS");}
  if(pthread_mutex_init(&client->mu,NULL)){free(client);close(fd);return _tcp_error("TCP_RECURSOS");}
  client->fd=fd;client->refs=1;Val result=_tcp_link(client,0);_tcp_release(client);
  return result.t==T_TCP ? _res(result,1) : result;
}
static Val _tcp_listener_close(Val* a,int n) {
  if(n!=1)return _tcp_error("TCP_ARGUMENTOS");Val v=_deref(a[0]);
  if(v.t!=T_TCP_LISTENER || !v.p)return _tcp_error("TCP_ARGUMENTOS");
  LwTcp* r=*(LwTcp**)v.p;int e=pthread_mutex_trylock(&r->mu);
  if(e)return _tcp_error(e==EBUSY?"TCP_OCUPADA":"TCP_RECURSOS");
  if(r->fd>=0){close(r->fd);r->fd=-1;}
  pthread_mutex_unlock(&r->mu);return _res(_v_bool(1),1);
}
static Val _tcp_io(Val* a,int n,int send_mode) {
  if(n!=3)return _tcp_error("TCP_ARGUMENTOS");
  Val handle=_deref(a[0]);int64_t ms,size;
  if(handle.t!=T_TCP || !handle.p || !_tcp_integer(a[2],1,300000,&ms))return _tcp_error("TCP_ARGUMENTOS");
  unsigned char buf[65536];
  if(send_mode) {
    Val bytes=_deref(a[1]);if(bytes.t!=T_ARR || bytes.argc>65536 || bytes.argc<0)return _tcp_error("TCP_ARGUMENTOS");
    size=bytes.argc;
    for(int i=0;i<size;i++){int64_t b;if(!_tcp_integer(bytes.items[i],0,255,&b))return _tcp_error("TCP_ARGUMENTOS");buf[i]=(unsigned char)b;}
  } else if(!_tcp_integer(a[1],1,65536,&size))return _tcp_error("TCP_ARGUMENTOS");
  LwTcp* r=*(LwTcp**)handle.p;int64_t end=_tcp_now()+ms;
  int acquired=_tcp_lock(r,end);
  if(acquired<=0)return _tcp_error(acquired==0?"TCP_PLAZO":"TCP_RECURSOS");
  if(r->fd<0){pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_CERRADA");}
  if(send_mode && !size){pthread_mutex_unlock(&r->mu);return _res(_v_int(0),1);}
  ssize_t count;
  for(;;) {
    if(_tcp_now()>=end){pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_PLAZO");}
    count=send_mode ? send(r->fd,buf,(size_t)size,MSG_NOSIGNAL) : recv(r->fd,buf,(size_t)size,0);
    if(count>=0)break;
    if(errno==EINTR)continue;
    if(errno==EAGAIN || errno==EWOULDBLOCK) {
      int ready=_tcp_ready(r->fd,send_mode?POLLOUT:POLLIN,end);
      if(ready>0)continue;
      pthread_mutex_unlock(&r->mu);return _tcp_error(ready==0?"TCP_PLAZO":"TCP_IO");
    }
    pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_IO");
  }
  pthread_mutex_unlock(&r->mu);
  if(send_mode)return count ? _res(_v_int(count),1) : _tcp_error("TCP_IO");
  /* Allocate the result after unlocking; no GC inside a locked operation. */
  Val* values=(Val*)malloc(sizeof(Val)*(size_t)(count?count:1));
  if(!values)return _tcp_error("TCP_RECURSOS");
  for(ssize_t i=0;i<count;i++)values[i]=_v_int(buf[i]);
  Val result=_arrn(values,(int)count);free(values);return _res(result,1);
}
static Val _tcp_close(Val* a,int n) {
  if(n!=1)return _tcp_error("TCP_ARGUMENTOS");Val v=_deref(a[0]);
  if(v.t!=T_TCP || !v.p)return _tcp_error("TCP_ARGUMENTOS");
  LwTcp* r=*(LwTcp**)v.p;int e=pthread_mutex_trylock(&r->mu);
  if(e)return _tcp_error(e==EBUSY?"TCP_OCUPADA":"TCP_RECURSOS");
  if(r->fd>=0){shutdown(r->fd,SHUT_RDWR);close(r->fd);r->fd=-1;}
  pthread_mutex_unlock(&r->mu);return _res(_v_bool(1),1);
}
#else
/* No silent portable-success claim: non-Linux TCP backend is not implemented. */
static void _tcp_drop_payload(void* p) { (void)p; }
static Val _tcp_detach(Val v) { return v; }
static Val _tcp_adopt(Val v) { return v; }
static void _tcp_free_detached(Val v) { (void)v; }
static Val _tcp_open(Val* a,int n) { (void)a;(void)n;return _res(_v_str("TCP_NO_SOPORTADO"),0); }
static Val _tcp_io(Val* a,int n,int s) { (void)a;(void)n;(void)s;return _res(_v_str("TCP_NO_SOPORTADO"),0); }
static Val _tcp_close(Val* a,int n) { (void)a;(void)n;return _res(_v_str("TCP_NO_SOPORTADO"),0); }
static Val _tcp_listener_open(Val* a,int n) { (void)a;(void)n;return _res(_v_str("TCP_NO_SOPORTADO"),0); }
static Val _tcp_listener_port(Val* a,int n) { (void)a;(void)n;return _res(_v_str("TCP_NO_SOPORTADO"),0); }
static Val _tcp_listener_accept(Val* a,int n) { (void)a;(void)n;return _res(_v_str("TCP_NO_SOPORTADO"),0); }
static Val _tcp_listener_close(Val* a,int n) { (void)a;(void)n;return _res(_v_str("TCP_NO_SOPORTADO"),0); }
#endif
static Val _tcp_call(const char* name,Val* a,int n) {
  if(!strcmp(name,"__tcp_crear_escucha") || !strcmp(name,"__tcp_listener_open"))return _tcp_listener_open(a,n);
  if(!strcmp(name,"__tcp_puerto_local") || !strcmp(name,"__tcp_listener_port"))return _tcp_listener_port(a,n);
  if(!strcmp(name,"__tcp_aceptar_conexion") || !strcmp(name,"__tcp_listener_accept"))return _tcp_listener_accept(a,n);
  if(!strcmp(name,"__tcp_cerrar_escucha") || !strcmp(name,"__tcp_listener_close"))return _tcp_listener_close(a,n);
  if(!strcmp(name,"__tcp_open") || !strcmp(name,"__tcp_abrir"))return _tcp_open(a,n);
  if(!strcmp(name,"__tcp_send_bytes") || !strcmp(name,"__tcp_enviar_bytes"))return _tcp_io(a,n,1);
  if(!strcmp(name,"__tcp_receive_bytes") || !strcmp(name,"__tcp_recibir_bytes"))return _tcp_io(a,n,0);
  return _tcp_close(a,n);
}
