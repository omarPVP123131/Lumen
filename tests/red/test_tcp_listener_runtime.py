#!/usr/bin/env python3
"""0012: core listener C; vida/refcount, contención real y CLOEXEC atómico."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from test_tcp_runtime import HARNESS, RUNTIME

PREFIX=HARNESS[:HARNESS.index('int main(int argc,char** argv)')]
LISTENER_HARNESS=PREFIX+r'''
typedef struct {Val transport;int timed_out;} ListenerHolder;
static void* hold_accept(void* opaque) {
  ListenerHolder* h=(ListenerHolder*)opaque;
  Val own=_adopt_detached(h->transport);_free_detached(h->transport);
  assert(own.t==T_TCP_LISTENER);
  Val args[2]={own,_v_int(1000)};
  h->timed_out=is_error(_tcp_listener_accept(args,2),"TCP_PLAZO");
  _rt_gc_shutdown();return NULL;
}
static Val make_listener(int port) {
  Val a[3]={_v_str("127.0.0.1"),_v_int(port),_v_int(16)};
  return _tcp_listener_open(a,3);
}
static int port_of(Val l) {
  Val result=_tcp_listener_port(&l,1);assert(result.t==T_OK);
  int port=result.items[0].i;assert(port>0 && port<=65535);return port;
}
static void check_exec(int fd) {
  char text[32];snprintf(text,sizeof(text),"%d",fd);pid_t child=fork();assert(child>=0);
  if(!child){execl("/proc/self/exe","tcp-listener","fd",text,(char*)NULL);_exit(91);}
  int status;assert(waitpid(child,&status,0)==child && WIFEXITED(status) && WEXITSTATUS(status)==0);
}
int main(int argc,char** argv) {
  if(argc==3){errno=0;return fcntl(atoi(argv[2]),F_GETFD)==-1 && errno==EBADF ? 0:90;}
  Val opened=make_listener(0);assert(opened.t==T_OK);Val l=opened.items[0];
  LwTcp* core=*(LwTcp**)l.p;int fd=core->fd,port=port_of(l);
  assert(l.t==T_TCP_LISTENER);assert(fcntl(fd,F_GETFD)&FD_CLOEXEC);assert(fcntl(fd,F_GETFL)&O_NONBLOCK);check_exec(fd);
  assert(is_error(make_listener(port),"TCP_ESCUCHA"));
  assert(is_error(_tcp_close(&l,1),"TCP_ARGUMENTOS"));
  Val copy=_dcp(l);assert(_eq(copy,l));
  Val detached=_dcp_detached(copy);assert(detached.t==T_TCP_LISTENER && core->refs==2);
  _rt_gc_shutdown();assert(fcntl(fd,F_GETFD)>=0 && core->refs==1);
  Val adopted=_adopt_detached(detached);assert(adopted.t==T_TCP_LISTENER && core->refs==2);
  _free_detached(detached);assert(core->refs==1);assert(port_of(adopted)==port);
  _rt_gc_shutdown();errno=0;assert(fcntl(fd,F_GETFD)==-1 && errno==EBADF);
  opened=make_listener(port);assert(opened.t==T_OK);l=opened.items[0];
  core=*(LwTcp**)l.p;
  ListenerHolder holder={_dcp_detached(l),0};pthread_t worker;
  assert(!pthread_create(&worker,NULL,hold_accept,&holder));
  int busy=0;int64_t end=_tcp_now()+2000;
  while(_tcp_now()<end){int e=pthread_mutex_trylock(&core->mu);if(e==EBUSY){busy=1;break;}assert(!e);pthread_mutex_unlock(&core->mu);struct timespec ts={0,1000000};nanosleep(&ts,NULL);}
  assert(busy);assert(is_error(_tcp_listener_close(&l,1),"TCP_OCUPADA"));assert(is_error(_tcp_listener_port(&l,1),"TCP_OCUPADA"));
  Val args[2]={l,_v_int(20)};int64_t start=_tcp_now();assert(is_error(_tcp_listener_accept(args,2),"TCP_PLAZO"));assert(_tcp_now()-start<500);
  assert(!pthread_join(worker,NULL));assert(holder.timed_out);
  Val connect_args[3]={_v_str("127.0.0.1"),_v_int(port),_v_int(1000)};
  Val connected=_tcp_open(connect_args,3);assert(connected.t==T_OK);Val peer=connected.items[0];
  args[1]=_v_int(1000);Val accepted=_tcp_listener_accept(args,2);assert(accepted.t==T_OK);Val c=accepted.items[0];
  LwTcp* client=*(LwTcp**)c.p;
  assert(c.t==T_TCP);assert(!_eq(c,l));assert(fcntl(client->fd,F_GETFD)&FD_CLOEXEC);assert(fcntl(client->fd,F_GETFL)&O_NONBLOCK);check_exec(client->fd);
  assert(is_error(_tcp_listener_close(&c,1),"TCP_ARGUMENTOS"));
  assert(_tcp_listener_close(&l,1).t==T_OK);assert(_tcp_listener_close(&l,1).t==T_OK);
  assert(is_error(_tcp_listener_port(&l,1),"TCP_CERRADA"));assert(is_error(_tcp_listener_accept(args,2),"TCP_CERRADA"));
  unsigned char bytes[3]={0,128,255};LwTcp* remote=*(LwTcp**)peer.p;
  assert(send(remote->fd,bytes,3,MSG_NOSIGNAL)==3);
  Val io[3]={c,_v_int(3),_v_int(1000)};Val received=_tcp_io(io,3,0);assert(received.t==T_OK);Val data=received.items[0];
  assert(data.argc==3 && data.items[0].i==0 && data.items[1].i==128 && data.items[2].i==255);
  assert(_tcp_close(&c,1).t==T_OK);assert(_tcp_close(&peer,1).t==T_OK);_rt_gc_shutdown();
  // Automatic listener finalization, no manual close, repeated without FD leaks.
  for(int i=0;i<64;i++) {
    Val result=make_listener(0);assert(result.t==T_OK);Val v=result.items[0];int p=port_of(v);int old=(*(LwTcp**)v.p)->fd;
    _rt_gc_shutdown();errno=0;assert(fcntl(old,F_GETFD)==-1 && errno==EBADF);
    Val next=make_listener(p);assert(next.t==T_OK);_rt_gc_shutdown();
  }
  puts("TCP_LISTENER_RUNTIME_OK");return 0;
}
'''


@unittest.skipUnless(sys.platform.startswith('linux') and shutil.which('cc'),'Linux con cc requerido')
class TcpListenerRuntime(unittest.TestCase):
    def test_listener_lifetime_contention_and_cloexec(self):
        for sanitize in [False,True]:
            with self.subTest(sanitize=sanitize), tempfile.TemporaryDirectory(prefix='lumen_listener_') as temp:
                root=Path(temp);source=root/'listener.c';exe=root/'listener';source.write_text(LISTENER_HARNESS)
                cmd=['cc','-std=c11','-O1','-I',str(RUNTIME),str(source),'-o',str(exe),'-lm','-lpthread']
                if sanitize:cmd+=['-fsanitize=address,undefined','-g']
                built=subprocess.run(cmd,capture_output=True,text=True,timeout=90)
                self.assertEqual(built.returncode,0,built.stderr)
                actual=subprocess.run([str(exe)],capture_output=True,text=True,timeout=15,env=dict(os.environ,ASAN_OPTIONS='detect_leaks=0:halt_on_error=1',UBSAN_OPTIONS='halt_on_error=1'))
                self.assertEqual(actual.returncode,0,actual.stdout+actual.stderr)
                self.assertEqual(actual.stdout,'TCP_LISTENER_RUNTIME_OK\n');self.assertEqual(actual.stderr,'')


if __name__=='__main__':unittest.main()
