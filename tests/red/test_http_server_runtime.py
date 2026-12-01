#!/usr/bin/env python3
"""HTTP mínimo: parser compartido e I/O real del core, normal y ASan/UBSan."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[2]
RUNTIME=ROOT/'crates/lumen-aot/src'
HARNESS=r'''
#define _GNU_SOURCE
#include "lumen_rt.h"
#include "tcp_runtime.h"
#include "http_server_codec.h"
#include "http_server_runtime.h"
#include <assert.h>
static Val _call_by_name(const char* n){(void)n;return _v_void();}
static Val _call_by_name_thread(const char* n){(void)n;return _v_void();}
static void _init(void){}
static int err(Val v,const char* e){return v.t==T_ERR && !strcmp(v.items[0].s,e);}
static Val connection(int pair[2]) {
  assert(!socketpair(AF_UNIX,SOCK_STREAM,0,pair));assert(!fcntl(pair[0],F_SETFL,O_NONBLOCK));
  LwTcp* core=calloc(1,sizeof(*core));assert(core);core->fd=pair[0];core->refs=1;assert(!pthread_mutex_init(&core->mu,NULL));
  Val c=_tcp_link(core,0);_tcp_release(core);return c;
}
typedef struct{int fd;} Slow;
static void* slow_send(void* p) {
  Slow* s=p;
  for(int i=0;i<20;i++){if(send(s->fd,"G",1,MSG_NOSIGNAL)!=1)break;struct timespec t={0,25000000};nanosleep(&t,NULL);}
  return NULL;
}
typedef struct{Val transport;int timeout;} Reader;
static void* holding_read(void* p) {
  Reader* h=p;Val c=_adopt_detached(h->transport);_free_detached(h->transport);
  Val a[2]={c,_v_int(1000)};h->timeout=err(_hs_read_request(a,2),"HTTP_SERV_PLAZO");_rt_gc_shutdown();return NULL;
}
int main(void) {
  int32_t offsets[HS_WORDS];
  const unsigned char* good=(const unsigned char*)"POST /x%20z HTTP/1.1\r\nHost: [::1]:80\r\nContent-Length: 4\r\nX-A: uno\r\nX-A: dos\r\n\r\n";
  assert(_hs_parse(good,(int)strlen((char*)good),offsets)==HS_OK && offsets[4]==4 && offsets[5]==4);
  const char* bad[]={"GET / HTTP/1.1\r\n\r\n","GET / HTTP/1.1\r\nHost: a\r\nHost: a\r\n\r\n","GET / HTTP/1.1\r\nHost: a\r\nContent-Length: 1\r\nContent-Length: 1\r\n\r\n","GET / HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked\r\n\r\n","GET /%xx HTTP/1.1\r\nHost: a\r\n\r\n"};
  for(unsigned i=0;i<sizeof(bad)/sizeof(*bad);i++)assert(_hs_parse((const unsigned char*)bad[i],(int)strlen(bad[i]),offsets)!=HS_OK);
  // Reproducible byte mutations: acceptance or rejection, always valid offsets.
  for(int i=0;i<2000;i++){
    unsigned char b[256];size_t len=strlen((const char*)good);memcpy(b,good,len);b[(unsigned)i%len]=(unsigned char)(i*73);
    int status=_hs_parse(b,(int)len,offsets);
    if(!status){assert(offsets[5]>=0 && offsets[5]<=HS_FIELDS);for(int k=0;k<offsets[5];k++){int at=6+4*k;assert(offsets[at]>=0 && offsets[at]+offsets[at+1]<=(int)len);assert(offsets[at+2]>=0 && offsets[at+2]+offsets[at+3]<=(int)len);}}
  }
  int pair[2];Val c=connection(pair);LwTcp* core=*(LwTcp**)c.p;
  assert(send(pair[1],good,strlen((char*)good),MSG_NOSIGNAL)==(ssize_t)strlen((char*)good));
  unsigned char body[4]={0,128,255,65};assert(send(pair[1],body,4,MSG_NOSIGNAL)==4);
  Val a[2]={c,_v_int(1000)},request=_hs_read_request(a,2);assert(request.t==T_OK);Val tuple=request.items[0];assert(tuple.t==T_TUP && tuple.argc==4 && tuple.items[3].argc==4);
  Val invalid[5]={c,_v_int(200),_v_str("x\r\nInjected: yes"),tuple.items[3],_v_int(1000)};
  assert(err(_hs_respond(invalid,5),"HTTP_SERV_ARGUMENTOS"));assert(core->fd>=0 && core->http_phase==1);
  invalid[2]=_v_str("application/octet-stream");assert(_hs_respond(invalid,5).t==T_OK);assert(core->fd==-1 && core->http_phase==2);
  char received[1024];int size=0;ssize_t got;while((got=recv(pair[1],received+size,sizeof(received)-(size_t)size,0))>0)size+=(int)got;
  assert(got==0 && size>4 && !memcmp(received+size-4,body,4));received[size-4]=0;assert(strstr(received,"Content-Length: 4\r\n") && strstr(received,"Connection: close\r\n"));
  assert(err(_hs_read_request(a,2),"TCP_CERRADA"));close(pair[1]);_rt_gc_shutdown();
  c=connection(pair);a[0]=c;a[1]=_v_int(1000);send(pair[1],"GET / HTTP/1.1\r\nHost:",strlen("GET / HTTP/1.1\r\nHost:"),MSG_NOSIGNAL);shutdown(pair[1],SHUT_WR);
  assert(err(_hs_read_request(a,2),"HTTP_SERV_EOF"));assert((*(LwTcp**)c.p)->fd==-1);close(pair[1]);_rt_gc_shutdown();
  c=connection(pair);a[0]=c;a[1]=_v_int(60);Slow slow={pair[1]};pthread_t thread;assert(!pthread_create(&thread,NULL,slow_send,&slow));
  int64_t start=_tcp_now();assert(err(_hs_read_request(a,2),"HTTP_SERV_PLAZO"));assert(_tcp_now()-start<500);assert(!pthread_join(thread,NULL));close(pair[1]);_rt_gc_shutdown();
  c=connection(pair);core=*(LwTcp**)c.p;Reader holder={_dcp_detached(c),0};assert(!pthread_create(&thread,NULL,holding_read,&holder));
  int busy=0;int64_t end=_tcp_now()+2000;
  while(_tcp_now()<end){int e=pthread_mutex_trylock(&core->mu);if(e==EBUSY){busy=1;break;}assert(!e);pthread_mutex_unlock(&core->mu);struct timespec t={0,1000000};nanosleep(&t,NULL);}
  assert(busy);assert(err(_tcp_close(&c,1),"TCP_OCUPADA"));a[0]=c;a[1]=_v_int(20);start=_tcp_now();assert(err(_hs_read_request(a,2),"HTTP_SERV_PLAZO"));assert(_tcp_now()-start<500);
  assert(!pthread_join(thread,NULL));assert(holder.timeout && core->fd==-1);close(pair[1]);_rt_gc_shutdown();
  // Force EAGAIN on response: a non-reading peer, no deadline reset on partial writes.
  c=connection(pair);core=*(LwTcp**)c.p;core->http_phase=1;
  int small=4096;assert(!setsockopt(pair[0],SOL_SOCKET,SO_SNDBUF,&small,sizeof(small)));
  char fill[8192]={0};while(send(pair[0],fill,sizeof(fill),MSG_NOSIGNAL)>0){}assert(errno==EAGAIN || errno==EWOULDBLOCK);
  Val payload[65536];for(int i=0;i<65536;i++)payload[i]=_v_int(1);
  Val response[5]={c,_v_int(200),_v_str("x"),_arrn(payload,65536),_v_int(40)};
  start=_tcp_now();assert(err(_hs_respond(response,5),"HTTP_SERV_PLAZO"));assert(_tcp_now()-start<500 && core->fd==-1);
  close(pair[1]);_rt_gc_shutdown();
  puts("HTTP_SERVER_RUNTIME_OK");return 0;
}
'''

@unittest.skipUnless(sys.platform.startswith('linux') and shutil.which('cc'),'Linux y cc requeridos')
class HttpServerRuntime(unittest.TestCase):
    def test_codec_io_deadline_contention_and_lifetime(self):
        for sanitize in [False,True]:
            with self.subTest(sanitize=sanitize), tempfile.TemporaryDirectory(prefix='lumen_http_server_') as temp:
                root=Path(temp);source=root/'http.c';exe=root/'http';source.write_text(HARNESS)
                cmd=['cc','-std=c11','-O1','-I',str(RUNTIME),str(source),'-o',str(exe),'-lm','-lpthread']
                if sanitize:cmd+=['-fsanitize=address,undefined','-g']
                built=subprocess.run(cmd,capture_output=True,text=True,timeout=120);self.assertEqual(built.returncode,0,built.stderr)
                actual=subprocess.run([str(exe)],capture_output=True,text=True,timeout=15,env=dict(os.environ,ASAN_OPTIONS='detect_leaks=0:halt_on_error=1',UBSAN_OPTIONS='halt_on_error=1'))
                self.assertEqual(actual.returncode,0,actual.stdout+actual.stderr);self.assertEqual(actual.stdout,'HTTP_SERVER_RUNTIME_OK\n');self.assertEqual(actual.stderr,'')

if __name__=='__main__':unittest.main()
