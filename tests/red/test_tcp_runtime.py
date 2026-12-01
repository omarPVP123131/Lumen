#!/usr/bin/env python3
"""Pruebas internas Linux del core TCP C, sin depender del GC conservador inmediato."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
RUNTIME = ROOT / 'crates/lumen-aot/src'
HARNESS = r'''
#define _GNU_SOURCE
#include "lumen_rt.h"
#include "tcp_runtime.h"
#include <assert.h>
#include <sys/wait.h>
static Val _call_by_name(const char* n) { (void)n;return _v_void(); }
static Val _call_by_name_thread(const char* n) { (void)n;return _v_void(); }
static void _init(void) {}
static int is_error(Val v,const char* e) {
  return v.t==T_ERR && !strcmp(v.items[0].s,e);
}
typedef struct { Val transport; int timed_out; } Holder;
static void* hold_receive(void* opaque) {
  Holder* h=(Holder*)opaque;
  Val own=_adopt_detached(h->transport);_free_detached(h->transport);
  Val args[3]={own,_v_int(1),_v_int(1000)};
  Val result=_tcp_io(args,3,0);
  h->timed_out=is_error(result,"TCP_PLAZO");
  _rt_gc_shutdown();return NULL;
}
static void contention(void) {
  int pair[2];assert(!socketpair(AF_UNIX,SOCK_STREAM,0,pair));
  assert(!fcntl(pair[0],F_SETFL,O_NONBLOCK));
  LwTcp* r=calloc(1,sizeof(*r));assert(r);
  r->fd=pair[0];r->refs=1;assert(!pthread_mutex_init(&r->mu,NULL));
  Val local=_tcp_link(r,0);_tcp_release(r);
  Holder h={_dcp_detached(local),0};pthread_t worker;
  assert(!pthread_create(&worker,NULL,hold_receive,&h));
  int busy=0;int64_t end=_tcp_now()+2000;
  while(_tcp_now()<end) {
    int e=pthread_mutex_trylock(&r->mu);
    if(e==EBUSY){busy=1;break;}
    assert(!e);pthread_mutex_unlock(&r->mu);
    struct timespec ts={0,1000000};nanosleep(&ts,NULL);
  }
  assert(busy);assert(is_error(_tcp_close(&local,1),"TCP_OCUPADA"));
  Val args[3]={local,_v_int(1),_v_int(20)};
  int64_t start=_tcp_now();assert(is_error(_tcp_io(args,3,0),"TCP_PLAZO"));
  assert(_tcp_now()-start<500);
  assert(!pthread_join(worker,NULL));assert(h.timed_out);
  assert(_tcp_close(&local,1).t==T_OK);
  close(pair[1]);_rt_gc_shutdown();
}
int main(int argc,char** argv) {
  if(argc==3) {errno=0;return fcntl(atoi(argv[2]),F_GETFD)==-1 && errno==EBADF ? 0 : 90;}
  contention();
  int pair[2];assert(socketpair(AF_UNIX,SOCK_STREAM,0,pair)==0);
  LwTcp* core=calloc(1,sizeof(*core));assert(core);
  core->fd=pair[0];core->refs=1;assert(!pthread_mutex_init(&core->mu,NULL));
  Val local=_tcp_link(core,0);_tcp_release(core);
  assert(core->refs==1);
  Val alias=_dcp(local);assert(_eq(local,alias));assert(core->refs==1);
  Val detached=_dcp_detached(alias);assert(core->refs==2);
  assert(_eq(local,detached));
  /* Closing while an operation holds the lock must never wait indefinitely. */
  pthread_mutex_lock(&core->mu);
  assert(is_error(_tcp_close(&alias,1),"TCP_OCUPADA"));
  Val args[3]={local,_v_int(1),_v_int(2)};
  int64_t before=_tcp_now();assert(is_error(_tcp_io(args,3,0),"TCP_PLAZO"));
  assert(_tcp_now()-before<1000);
  pthread_mutex_unlock(&core->mu);
  /* Heap shutdown must not close the descriptor while detached transport owns it. */
  int fd=core->fd;_rt_gc_shutdown();assert(fcntl(fd,F_GETFD)>=0);
  Val adopted=_adopt_detached(detached);assert(core->refs==2);
  _free_detached(detached);assert(core->refs==1);
  /* No explicit close: final GC link is enough. */
  (void)adopted;_rt_gc_shutdown();errno=0;
  assert(fcntl(fd,F_GETFD)==-1 && errno==EBADF);
  char byte;assert(recv(pair[1],&byte,1,0)==0);close(pair[1]);

  int listener=socket(AF_INET,SOCK_STREAM,0);assert(listener>=0);
  struct sockaddr_in addr={0};addr.sin_family=AF_INET;addr.sin_addr.s_addr=htonl(INADDR_LOOPBACK);
  assert(!bind(listener,(struct sockaddr*)&addr,sizeof(addr)));assert(!listen(listener,8));
  socklen_t len=sizeof(addr);assert(!getsockname(listener,(struct sockaddr*)&addr,&len));
  Val connect_args[3]={_v_str("127.0.0.1"),_v_int(ntohs(addr.sin_port)),_v_int(1000)};
  Val result=_tcp_open(connect_args,3);assert(result.t==T_OK);
  Val connection=result.items[0];LwTcp* connected=*(LwTcp**)connection.p;
  assert(fcntl(connected->fd,F_GETFD)&FD_CLOEXEC);
  assert(fcntl(connected->fd,F_GETFL)&O_NONBLOCK);
  char fd_text[32];snprintf(fd_text,sizeof(fd_text),"%d",connected->fd);
  pid_t child=fork();assert(child>=0);
  if(!child) {execl("/proc/self/exe","tcp-runtime","fd",fd_text,(char*)NULL);_exit(91);}
  int status;assert(waitpid(child,&status,0)==child && WIFEXITED(status) && WEXITSTATUS(status)==0);
  Val copy=_dcp(connection);assert(_eq(connection,copy));
  assert(_tcp_close(&copy,1).t==T_OK);
  assert(_tcp_close(&connection,1).t==T_OK);
  args[0]=connection;args[1]=_v_int(1);args[2]=_v_int(10);
  assert(is_error(_tcp_io(args,3,0),"TCP_CERRADA"));
  _rt_gc_shutdown();close(listener);puts("TCP_RUNTIME_OK");return 0;
}
'''


@unittest.skipUnless(sys.platform.startswith('linux') and shutil.which('cc'), 'Runtime TCP C validado en Linux con cc')
class TcpRuntime(unittest.TestCase):
    def test_link_lifetime_detached_busy_and_exec(self):
        for sanitize in [False, True]:
            with self.subTest(sanitize=sanitize), tempfile.TemporaryDirectory(prefix='lumen_tcp_runtime_') as temp:
                root = Path(temp)
                source, exe = root/'tcp.c', root/'tcp'
                source.write_text(HARNESS)
                cmd = ['cc','-std=c11','-O1','-I',str(RUNTIME),str(source),'-o',str(exe),'-lm','-lpthread']
                if sanitize:
                    cmd += ['-fsanitize=address,undefined','-g']
                built = subprocess.run(cmd, capture_output=True, text=True, timeout=90)
                self.assertEqual(built.returncode,0,built.stderr)
                env = dict(os.environ,ASAN_OPTIONS='detect_leaks=0:halt_on_error=1',UBSAN_OPTIONS='halt_on_error=1')
                actual = subprocess.run([str(exe)],capture_output=True,text=True,timeout=10,env=env)
                self.assertEqual(actual.returncode,0,actual.stdout+actual.stderr)
                self.assertEqual(actual.stdout,'TCP_RUNTIME_OK\n')
                self.assertEqual(actual.stderr,'')


if __name__ == '__main__':
    unittest.main()
