#include "../../lumen-aot/src/http_server_codec.h"
int lumen_http_server_parse(const unsigned char* b,int n,int32_t* out) { return _hs_parse(b,n,out); }
int lumen_http_server_response(int64_t code,const unsigned char* type,size_t length,int body,char* out,size_t cap) {
    return _hs_response(code,type,length,body,out,cap);
}
