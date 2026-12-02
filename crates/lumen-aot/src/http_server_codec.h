/* 0013 private byte codec, shared by VM bridge and native runtimes.
   No socket, Val, ownership or public FFI here. Offsets refer to the input. */
#ifndef LUMEN_HTTP_SERVER_CODEC_H
#define LUMEN_HTTP_SERVER_CODEC_H
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdio.h>
#if defined(__linux__)
#include <arpa/inet.h>
#endif
#define HS_HEADER 16384
#define HS_BODY 65536
#define HS_FIELDS 64
#define HS_WORDS (6+4*HS_FIELDS)
enum { HS_OK, HS_ARGS, HS_FORMAT, HS_METHOD, HS_VERSION, HS_HOST,
       HS_LENGTH, HS_LIMIT, HS_UNSUPPORTED, HS_EOF, HS_TIMEOUT, HS_IO, HS_STATE, HS_RESOURCE };
static const char* _hs_error(int e) {
  static const char* errors[]={"", "HTTP_SERV_ARGUMENTOS", "HTTP_SERV_FORMATO", "HTTP_SERV_METODO",
    "HTTP_SERV_VERSION", "HTTP_SERV_HOST", "HTTP_SERV_LONGITUD", "HTTP_SERV_LIMITE",
    "HTTP_SERV_NO_SOPORTADO", "HTTP_SERV_EOF", "HTTP_SERV_PLAZO", "HTTP_SERV_IO",
    "HTTP_SERV_ESTADO", "HTTP_SERV_RECURSOS"};
  return e>0 && e<=HS_RESOURCE ? errors[e] : "HTTP_SERV_IO";
}
static int _hs_lower(int c) {return c>='A' && c<='Z' ? c+32:c;}
static int _hs_eq(const unsigned char* p,int n,const char* s) {
  if((size_t)n!=strlen(s))return 0;
  for(int i=0;i<n;i++)if(_hs_lower(p[i])!=(unsigned char)s[i])return 0;
  return 1;
}
static int _hs_alpha(int c){return (c>='a'&&c<='z') || (c>='A'&&c<='Z');}
static int _hs_digit(int c){return c>='0'&&c<='9';}
static int _hs_hex(int c){return _hs_digit(c)||(c>='a'&&c<='f')||(c>='A'&&c<='F');}
static int _hs_token(int c){return _hs_alpha(c)||_hs_digit(c)||strchr("!#$%&'*+-.^_`|~",c)!=NULL;}
static int _hs_host(const unsigned char* p,int n) {
  if(n<1)return 0;int end=n,port=-1;
  if(p[0]=='[') {
    int close=1;while(close<n && p[close]!=']')close++;
    if(close==n || close<3 || close-1>45)return 0;
#if defined(__linux__)
    char ip[46];memcpy(ip,p+1,(size_t)close-1);ip[close-1]=0;
    struct in6_addr addr;if(inet_pton(AF_INET6,ip,&addr)!=1)return 0;
#else
    return 0;
#endif
    if(close+1<n){if(p[close+1]!=':')return 0;port=close+2;}
  } else {
    for(int i=0;i<n;i++)if(p[i]==':'){end=i;port=i+1;break;}
    if(end<1 || end>253)return 0;
    int label=0;
    for(int i=0;i<end;i++) {
      int c=p[i];
      if(c=='.'){if(!label || p[i-1]=='-')return 0;label=0;continue;}
      if(!(_hs_alpha(c)||_hs_digit(c)||c=='-') || (!label && c=='-') || ++label>63)return 0;
    }
    if(!label || p[end-1]=='-')return 0;
  }
  if(port>=0) {
    if(n-port<1 || n-port>5)return 0;int value=0;
    for(int i=port;i<n;i++){if(!_hs_digit(p[i]))return 0;value=value*10+p[i]-'0';}
    if(value<1 || value>65535)return 0;
  }
  return 1;
}
/* out: method start/length, target start/length, body length, field count,
   then (name offset,length,value offset,length)*64. No input mutation. */
static int _hs_parse(const unsigned char* b,int n,int32_t out[HS_WORDS]) {
  memset(out,0,HS_WORDS*sizeof(*out));
  if(n>HS_HEADER)return HS_LIMIT;
  if(n<4 || memcmp(b+n-4,"\r\n\r\n",4))return HS_FORMAT;
  int line=0;while(line+1<n && !(b[line]=='\r'&&b[line+1]=='\n'))line++;
  if(line>4096)return HS_LIMIT;
  int sp=0;while(sp<line && b[sp]!=' ')sp++;
  if(!((sp==3 && !memcmp(b,"GET",3))||(sp==4 && !memcmp(b,"POST",4))))return HS_METHOD;
  int target=sp+1,last=target;while(last<line && b[last]!=' ')last++;
  if(target>=last || b[target]!='/')return HS_FORMAT;
  for(int i=target;i<last;i++) {
    if(b[i]<33 || b[i]>126 || b[i]=='#')return HS_FORMAT;
    if(b[i]=='%'){if(i+2>=last || !_hs_hex(b[i+1])||!_hs_hex(b[i+2]))return HS_FORMAT;i+=2;}
  }
  if(line-last-1!=8 || memcmp(b+last+1,"HTTP/1.1",8))return HS_VERSION;
  out[0]=0;out[1]=sp;out[2]=target;out[3]=last-target;
  int pos=line+2,host=0,cl=0,connection=0,fields=0;
  while(pos<n-2) {
    if(fields>=HS_FIELDS)return HS_LIMIT;
    int end=pos;while(end+1<n && !(b[end]=='\r'&&b[end+1]=='\n'))end++;
    if(end+1>=n || end==pos)return HS_FORMAT;
    int colon=pos;while(colon<end && b[colon]!=':')colon++;
    if(colon==pos || colon==end)return HS_FORMAT;
    for(int i=pos;i<colon;i++)if(b[i]==0 || !_hs_token(b[i]))return HS_FORMAT;
    int value=colon+1,tail=end;
    while(value<tail && (b[value]==' '||b[value]=='\t'))value++;
    while(tail>value && (b[tail-1]==' '||b[tail-1]=='\t'))tail--;
    for(int i=value;i<tail;i++)if(b[i]<32 || b[i]>126)return HS_FORMAT;
    int len=tail-value,nlen=colon-pos;
    if(_hs_eq(b+pos,nlen,"host")){if(host++ || !_hs_host(b+value,len))return HS_HOST;}
    if(_hs_eq(b+pos,nlen,"content-length")) {
      if(cl++ || len<1 || len>20)return HS_LENGTH;
      uint64_t size=0;
      for(int i=value;i<tail;i++) {
        if(!_hs_digit(b[i]) || size>(UINT64_MAX-(unsigned)(b[i]-'0'))/10)return HS_LENGTH;
        size=size*10+(unsigned)(b[i]-'0');
      }
      if(size>HS_BODY)return HS_LIMIT;out[4]=(int32_t)size;
    }
    if(_hs_eq(b+pos,nlen,"transfer-encoding") || _hs_eq(b+pos,nlen,"expect") || _hs_eq(b+pos,nlen,"upgrade"))return HS_UNSUPPORTED;
    if(_hs_eq(b+pos,nlen,"connection")){if(connection++ || !_hs_eq(b+value,len,"close"))return HS_UNSUPPORTED;}
    int at=6+4*fields++;out[at]=pos;out[at+1]=nlen;out[at+2]=value;out[at+3]=len;
    pos=end+2;
  }
  if(pos!=n-2)return HS_FORMAT;
  if(host!=1)return HS_HOST;out[5]=fields;return HS_OK;
}
static const char* _hs_reason(int code) {
  switch(code) {
    case 200:return "OK";case 201:return "Created";case 204:return "No Content";
    case 205:return "Reset Content";case 304:return "Not Modified";
    case 400:return "Bad Request";case 404:return "Not Found";case 405:return "Method Not Allowed";
    case 408:return "Request Timeout";case 413:return "Content Too Large";
    case 431:return "Request Header Fields Too Large";case 500:return "Internal Server Error";
    default:return "Response";
  }
}
/* Success returns header length; negative error enum otherwise. */
static int _hs_response(int64_t code,const unsigned char* type,size_t length,int body,char* out,size_t cap) {
  if(code<200 || code>599 || length<1 || length>256 || body<0 || body>HS_BODY)return -HS_ARGS;
  if((code==204 || code==205 || code==304) && body)return -HS_ARGS;
  for(size_t i=0;i<length;i++)if(type[i]<32 || type[i]>126)return -HS_ARGS;
  char ct[257];memcpy(ct,type,length);ct[length]=0;
  int n;
  if(code==204 || code==304)n=snprintf(out,cap,"HTTP/1.1 %d %s\r\nContent-Type: %s\r\nConnection: close\r\n\r\n",(int)code,_hs_reason((int)code),ct);
  else n=snprintf(out,cap,"HTTP/1.1 %d %s\r\nContent-Type: %s\r\nContent-Length: %d\r\nConnection: close\r\n\r\n",(int)code,_hs_reason((int)code),ct,body);
  return n<0 || (size_t)n>=cap ? -HS_RESOURCE:n;
}
#endif
