/* 0013, included after tcp_runtime and the common byte codec. */
#if defined(__linux__)
static void _hs_terminal(LwTcp* r) {
  r->http_phase=2;
  if(r->fd>=0){shutdown(r->fd,SHUT_RDWR);close(r->fd);r->fd=-1;}
}
static Val _hs_fail(LwTcp* r,int code) {
  _hs_terminal(r);pthread_mutex_unlock(&r->mu);return _tcp_error(_hs_error(code));
}
static int _hs_recv(LwTcp* r,unsigned char* b,size_t size,int64_t end,ssize_t* count) {
  for(;;) {
    if(_tcp_now()>=end)return HS_TIMEOUT;
    ssize_t n=recv(r->fd,b,size,0);
    if(n>0){*count=n;return HS_OK;}if(n==0)return HS_EOF;
    if(errno==EINTR)continue;
    if(errno==EAGAIN || errno==EWOULDBLOCK){int ready=_tcp_ready(r->fd,POLLIN,end);if(ready>0)continue;return ready==0?HS_TIMEOUT:HS_IO;}
    return HS_IO;
  }
}
static Val _hs_text(const unsigned char* b,int start,int len,int lower) {
  char text[HS_HEADER+1];
  for(int i=0;i<len;i++)text[i]=(char)(lower?_hs_lower(b[start+i]):b[start+i]);text[len]=0;return _v_str(text);
}
static Val _hs_read_request(Val* a,int n) {
  if(n!=2)return _tcp_error(_hs_error(HS_ARGS));Val v=_deref(a[0]);int64_t ms;
  if(v.t!=T_TCP || !v.p || !_tcp_integer(a[1],1,300000,&ms))return _tcp_error(_hs_error(HS_ARGS));
  LwTcp* r=*(LwTcp**)v.p;int64_t end=_tcp_now()+ms;int acquired=_tcp_lock(r,end);
  if(acquired<=0)return _tcp_error(_hs_error(acquired==0?HS_TIMEOUT:HS_RESOURCE));
  if(r->fd<0){pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_CERRADA");}
  if(r->http_phase!=0)return _hs_fail(r,HS_STATE);
  unsigned char head[HS_HEADER];int size=0,first=1,line=0;int32_t offsets[HS_WORDS];
  for(;;) {
    unsigned char c;ssize_t got;int status=_hs_recv(r,&c,1,end,&got);if(status)return _hs_fail(r,status);
    int prev=size?head[size-1]:-1;
    if((c=='\n' && prev!='\r') || (prev=='\r' && c!='\n') || c==0 || c>127)return _hs_fail(r,HS_FORMAT);
    if(first){if(c=='\n')first=0;else if(c!='\r' && ++line>4096)return _hs_fail(r,HS_LIMIT);}
    head[size++]=c;
    if(size>=4 && !memcmp(head+size-4,"\r\n\r\n",4))break;
    if(size>=HS_HEADER)return _hs_fail(r,HS_LIMIT);
  }
  int status=_hs_parse(head,size,offsets);if(status)return _hs_fail(r,status);
  int body_size=offsets[4];unsigned char* body=(unsigned char*)malloc((size_t)(body_size?body_size:1));
  if(!body)return _hs_fail(r,HS_RESOURCE);
  int pos=0;
  while(pos<body_size){ssize_t got;status=_hs_recv(r,body+pos,(size_t)(body_size-pos),end,&got);if(status){free(body);return _hs_fail(r,status);}pos+=(int)got;}
  if(_tcp_now()>=end){free(body);return _hs_fail(r,HS_TIMEOUT);}
  Val* items=(Val*)malloc(sizeof(Val)*(size_t)(body_size?body_size:1));
  if(!items){free(body);return _hs_fail(r,HS_RESOURCE);}
  r->http_phase=1;pthread_mutex_unlock(&r->mu);
  Val headers[HS_FIELDS];
  for(int i=0;i<offsets[5];i++){
    int at=6+4*i;Val pair[]={_hs_text(head,offsets[at],offsets[at+1],1),_hs_text(head,offsets[at+2],offsets[at+3],0)};
    headers[i]=_arrn(pair,2);headers[i].t=T_TUP;
  }
  for(int i=0;i<body_size;i++)items[i]=_v_int(body[i]);free(body);
  Val bytes=_arrn(items,body_size);free(items);
  Val fields[]={_hs_text(head,offsets[0],offsets[1],0),_hs_text(head,offsets[2],offsets[3],0),_arrn(headers,offsets[5]),bytes};
  Val result=_arrn(fields,4);result.t=T_TUP;return _res(result,1);
}
static Val _hs_respond(Val* a,int n) {
  if(n!=5)return _tcp_error(_hs_error(HS_ARGS));Val v=_deref(a[0]),ct=_deref(a[2]),bytes=_deref(a[3]);int64_t code,ms;
  if(v.t!=T_TCP || !v.p || !_tcp_integer(a[1],200,599,&code) || ct.t!=T_STR || bytes.t!=T_ARR || bytes.argc<0 || bytes.argc>HS_BODY || !_tcp_integer(a[4],1,300000,&ms))return _tcp_error(_hs_error(HS_ARGS));
  unsigned char body[HS_BODY];for(int i=0;i<bytes.argc;i++){int64_t b;if(!_tcp_integer(bytes.items[i],0,255,&b))return _tcp_error(_hs_error(HS_ARGS));body[i]=(unsigned char)b;}
  char head[512];int size=_hs_response(code,(unsigned char*)(ct.s?ct.s:""),ct.s?strlen(ct.s):0,bytes.argc,head,sizeof(head));
  if(size<0)return _tcp_error(_hs_error(-size));
  LwTcp* r=*(LwTcp**)v.p;int64_t end=_tcp_now()+ms;int acquired=_tcp_lock(r,end);
  if(acquired<=0)return _tcp_error(_hs_error(acquired==0?HS_TIMEOUT:HS_RESOURCE));
  if(r->fd<0){pthread_mutex_unlock(&r->mu);return _tcp_error("TCP_CERRADA");}
  if(r->http_phase!=1)return _hs_fail(r,HS_STATE);
  for(int part=0;part<2;part++) {
    const unsigned char* data=part?body:(unsigned char*)head;size_t len=(size_t)(part?bytes.argc:size),pos=0;
    while(pos<len) {
      if(_tcp_now()>=end)return _hs_fail(r,HS_TIMEOUT);
      ssize_t count=send(r->fd,data+pos,len-pos,MSG_NOSIGNAL);
      if(count>0){pos+=(size_t)count;continue;}if(count==0)return _hs_fail(r,HS_IO);
      if(errno==EINTR)continue;
      if(errno==EAGAIN || errno==EWOULDBLOCK){int ready=_tcp_ready(r->fd,POLLOUT,end);if(ready>0)continue;return _hs_fail(r,ready==0?HS_TIMEOUT:HS_IO);}
      return _hs_fail(r,HS_IO);
    }
  }
  _hs_terminal(r);pthread_mutex_unlock(&r->mu);return _res(_v_bool(1),1);
}
#else
static Val _hs_read_request(Val* a,int n){(void)a;(void)n;return _res(_v_str("HTTP_SERV_NO_SOPORTADO"),0);}
static Val _hs_respond(Val* a,int n){(void)a;(void)n;return _res(_v_str("HTTP_SERV_NO_SOPORTADO"),0);}
#endif
static Val _hs_call(const char* name,Val* a,int n) {
  if(!strcmp(name,"__http_servidor_leer") || !strcmp(name,"__http_server_read_request"))return _hs_read_request(a,n);
  return _hs_respond(a,n);
}
