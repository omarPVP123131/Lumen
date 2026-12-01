/* Included after Val/result helpers. libcurl is an explicit optional link dependency. */
#ifndef LUMEN_HTTP_RUNTIME_H
#define LUMEN_HTTP_RUNTIME_H
#ifndef LUMEN_HTTP_LIMIT
#define LUMEN_HTTP_LIMIT (1024U * 1024U)
#endif
#ifndef LUMEN_HTTP_TIMEOUT_MS
#define LUMEN_HTTP_TIMEOUT_MS 10000L
#endif

static Val _http_error(const char* message) { return _res(_v_str(message), 0); }

#ifdef LUMEN_HTTP_CURL
#include <curl/curl.h>
#if LIBCURL_VERSION_NUM < 0x075500
#error "LUMEN HTTP requires libcurl >= 7.85.0"
#endif

static int _http_curl_ready = 0;
#ifdef _WIN32
static INIT_ONCE _http_once = INIT_ONCE_STATIC_INIT;
static BOOL CALLBACK _http_init_once(PINIT_ONCE once, PVOID param, PVOID* context) {
  (void)once; (void)param; (void)context;
  _http_curl_ready = curl_global_init(CURL_GLOBAL_DEFAULT) == CURLE_OK;
  return TRUE;
}
#else
static pthread_once_t _http_once = PTHREAD_ONCE_INIT;
static void _http_init_once(void) {
  _http_curl_ready = curl_global_init(CURL_GLOBAL_DEFAULT) == CURLE_OK;
}
#endif

typedef struct {
  char* bytes;
  size_t size;
  size_t capacity;
  size_t limit;
  int exceeded;
  int oom;
  long status;
  int detailed;
  char* header_names[64];
  char* header_values[64];
  size_t header_count, header_bytes, header_raw;
  int header_error, headers_done;
} _HttpBody;

static int _http_text_valid(const unsigned char* s, size_t n);
static void _http_headers_clear(_HttpBody* body) {
  for (size_t i=0; i<body->header_count; i++) { free(body->header_names[i]); free(body->header_values[i]); }
  body->header_count = body->header_bytes = body->header_raw = 0;
  body->headers_done = 0;
}
static int _http_tchar(unsigned char c) {
  return (c>='a'&&c<='z') || (c>='A'&&c<='Z') || (c>='0'&&c<='9') || (c && strchr("!#$%&'*+-.^_`|~", c));
}
static size_t _http_header(char* ptr, size_t size, size_t count, void* data) {
  _HttpBody* body = (_HttpBody*)data;
  if (size && count > SIZE_MAX / size) { body->header_error=1; return 0; }
  size_t n = size * count;
  if (n >= 9 && !memcmp(ptr, "HTTP/", 5)) {
    _http_headers_clear(body);
    size_t p = 5;
    while (p < n && ptr[p] != ' ') p++;
    if (p + 3 < n && ptr[p+1] >= '0' && ptr[p+1] <= '9' && ptr[p+2] >= '0' && ptr[p+2] <= '9' && ptr[p+3] >= '0' && ptr[p+3] <= '9')
      body->status = (ptr[p+1]-'0')*100 + (ptr[p+2]-'0')*10 + ptr[p+3]-'0';
    return n;
  }
  /* Trailers are not part of the final-header API. libcurl frames the body. */
  if (body->headers_done) return n;
  if (n > 32768 - body->header_raw) { body->header_error=1; return 0; }
  body->header_raw += n;
  if (n == 2 && ptr[0] == '\r' && ptr[1] == '\n') {
    body->headers_done=1;
    if (body->status >= 300 && !body->detailed) return 0;
    return n;
  }
  if (n < 3 || ptr[n-2]!='\r' || ptr[n-1]!='\n') { body->header_error=1; return 0; }
  size_t colon=0;
  while (colon < n-2 && ptr[colon]!=':') {
    if (!_http_tchar((unsigned char)ptr[colon])) { body->header_error=1; return 0; }
    colon++;
  }
  if (!colon || colon==n-2) { body->header_error=1; return 0; }
  size_t start=colon+1, end=n-2;
  while (start<end && (ptr[start]==' ' || ptr[start]=='\t')) start++;
  while (end>start && (ptr[end-1]==' ' || ptr[end-1]=='\t')) end--;
  /* Public text/count/normalized-byte limits apply to the final block only. */
  if (body->status < 200) return n;
  if (!_http_text_valid((const unsigned char*)ptr+start,end-start)) { body->header_error=1; return 0; }
  for (size_t i=start; i<end; i++) if ((unsigned char)ptr[i]==127 || ((unsigned char)ptr[i]<32 && ptr[i]!='\t')) { body->header_error=1; return 0; }
  size_t normalized=colon+(end-start)+4;
  if (body->header_count==64 || normalized>16384-body->header_bytes) { body->header_error=1; return 0; }
  char* name=(char*)malloc(colon+1); char* value=(char*)malloc(end-start+1);
  if (!name || !value) { free(name); free(value); body->oom=1; return 0; }
  for (size_t i=0;i<colon;i++) name[i]=(ptr[i]>='A' && ptr[i]<='Z') ? ptr[i]+32 : ptr[i];
  name[colon]=0; memcpy(value,ptr+start,end-start); value[end-start]=0;
  if (!strcmp(name,"content-encoding")) {
    int duplicate=0;
    for (size_t i=0;i<body->header_count;i++) if (!strcmp(body->header_names[i],name)) duplicate=1;
    int gzip=(end-start==4 && (value[0]=='g'||value[0]=='G') && (value[1]=='z'||value[1]=='Z') && (value[2]=='i'||value[2]=='I') && (value[3]=='p'||value[3]=='P'));
    int identity=(end-start==8);
    const char* expected="identity";
    for (size_t i=0;identity && i<8;i++) if (value[i]!=expected[i] && value[i]!=expected[i]-32) identity=0;
    if (duplicate || (!gzip && !identity)) { free(name); free(value); body->header_error=1; return 0; }
  }
  size_t index=body->header_count++;
  body->header_names[index]=name; body->header_values[index]=value;
  body->header_bytes += normalized;
  return n;
}

static size_t _http_write(char* ptr, size_t size, size_t count, void* data) {
  _HttpBody* body = (_HttpBody*)data;
  if (size && count > SIZE_MAX / size) { body->exceeded = 1; return 0; }
  size_t n = size * count;
  if (n > body->limit - body->size) { body->exceeded = 1; return 0; }
  size_t needed = body->size + n + 1;
  if (needed > body->capacity) {
    size_t capacity = body->capacity ? body->capacity * 2 : 4096;
    if (capacity < needed) capacity = needed;
    if (capacity > body->limit + 1) capacity = body->limit + 1;
    char* bytes = (char*)realloc(body->bytes, capacity);
    if (!bytes) { body->oom = 1; return 0; }
    body->bytes = bytes; body->capacity = capacity;
  }
  if (n) memcpy(body->bytes + body->size, ptr, n);
  body->size += n;
  body->bytes[body->size] = 0;
  return n;
}

/* Strict length-aware UTF-8, including overlong/surrogate/range rejection.
   C runtime text is NUL terminated, so reject NUL instead of truncating it. */
static int _http_text_valid(const unsigned char* s, size_t n) {
  for (size_t i = 0; i < n;) {
    unsigned c = s[i++], cp; size_t tail;
    if (!c) return 0;
    if (c < 0x80) continue;
    if (c >= 0xc2 && c <= 0xdf) { cp = c & 31; tail = 1; }
    else if (c >= 0xe0 && c <= 0xef) { cp = c & 15; tail = 2; }
    else if (c >= 0xf0 && c <= 0xf4) { cp = c & 7; tail = 3; }
    else return 0;
    if (tail > n - i) return 0;
    for (size_t k = 0; k < tail; k++) {
      unsigned b = s[i++]; if ((b & 0xc0) != 0x80) return 0;
      cp = (cp << 6) | (b & 63);
    }
    if ((tail == 1 && cp < 0x80) || (tail == 2 && cp < 0x800) || (tail == 3 && cp < 0x10000) || (cp >= 0xd800 && cp <= 0xdfff) || cp > 0x10ffff) return 0;
  }
  return 1;
}
#endif

#ifdef LUMEN_HTTP_CURL
/* Snapshot the trusted host CA configuration once. Never fall back on bad config. */
static const char* _http_ca_read(const char* path, char** bytes, size_t* length) {
  FILE* file = fopen(path, "rb");
  if (!file) return "HTTP_CONFIGURACION: no se pudo abrir LUMEN_HTTP_CA_FILE";
  size_t capacity = 1024U * 1024U + 1;
  char* data = (char*)malloc(capacity + 1);
  if (!data) { fclose(file); return "HTTP_CONFIGURACION: memoria insuficiente para CA"; }
  size_t n = fread(data, 1, capacity, file);
  int failed = ferror(file); fclose(file); data[n] = 0;
  const char* error = NULL;
  if (failed) error = "HTTP_CONFIGURACION: no se pudo leer el archivo CA";
  else if (!n || n == capacity || memchr(data, 0, n)) error = "HTTP_CONFIGURACION: el archivo CA debe ser PEM no vacío de hasta 1 MiB";
  else if (!strstr(data, "-----BEGIN CERTIFICATE-----")) error = "HTTP_CONFIGURACION: el archivo no contiene certificados CA";
  if (error) { free(data); return error; }
  *bytes = data; *length = n; return NULL;
}
#endif

static Val _http_call_full(Val* args, int argc, int post, int configured, int detailed) {
  int required = post ? 2 : 1;
  if (argc != required + (configured ? 2 : 0)) return _http_error("HTTP_ARGUMENTOS: se requieren URL y cuerpo textuales según la operación");
  Val url = _deref(args[0]);
  Val payload = post ? _deref(args[1]) : _v_void();
  if (url.t != T_STR || (post && payload.t != T_STR)) return _http_error("HTTP_ARGUMENTOS: se requieren URL y cuerpo textuales según la operación");
  long timeout_ms = LUMEN_HTTP_TIMEOUT_MS;
  size_t body_limit = LUMEN_HTTP_LIMIT;
  if (configured) {
    Val plazo = _deref(args[required]), limite = _deref(args[required+1]);
    if (plazo.t != T_INT || limite.t != T_INT || plazo.i < 1 || plazo.i > 300000 || limite.i < 0 || limite.i > 16777216)
      return _http_error("HTTP_OPCIONES: plazo_ms entero de 1 a 300000 y limite_bytes entero de 0 a 16777216");
    timeout_ms = (long)plazo.i; body_limit = (size_t)limite.i;
  }
  const char* address = url.s ? url.s : "";
  if (strncmp(address, "http://", 7) && strncmp(address, "https://", 8)) return _http_error("HTTP_URL: se requiere http:// o https://");
#ifndef LUMEN_HTTP_CURL
  return _http_error("HTTP_DEPENDENCIA: runtime sin libcurl; reconstruye con LUMEN_HTTP_CURL y libcurl >= 7.85");
#else
#ifdef _WIN32
  InitOnceExecuteOnce(&_http_once, _http_init_once, NULL, NULL);
#else
  pthread_once(&_http_once, _http_init_once);
#endif
  if (!_http_curl_ready) return _http_error("HTTP_TRANSPORTE: no se pudo inicializar libcurl");
  char* ca_bytes = NULL; size_t ca_length = 0;
  const char* ca_path = !strncmp(address, "https://", 8) ? getenv("LUMEN_HTTP_CA_FILE") : NULL;
  if (ca_path) {
    const char* error = _http_ca_read(ca_path, &ca_bytes, &ca_length);
    if (error) return _http_error(error);
  }
  CURL* curl = curl_easy_init();
  if (!curl) { free(ca_bytes); return _http_error("HTTP_TRANSPORTE: no se pudo crear el cliente"); }
  struct curl_blob ca_blob = { ca_bytes, ca_length, CURL_BLOB_NOCOPY };
  _HttpBody body = { .limit = body_limit, .detailed = detailed };
  char curl_error[CURL_ERROR_SIZE] = {0};
  struct curl_slist* headers = NULL;
  CURLcode code = CURLE_OK;
  /* Check every option: an unavailable TLS/HTTP feature must not silently downgrade. */
#define HTTP_OPT(key, value) do { code = curl_easy_setopt(curl, key, value); if (code != CURLE_OK) goto done; } while (0)
  HTTP_OPT(CURLOPT_ERRORBUFFER, curl_error);
  HTTP_OPT(CURLOPT_URL, address);
  HTTP_OPT(CURLOPT_PROTOCOLS_STR, "http,https");
  HTTP_OPT(CURLOPT_REDIR_PROTOCOLS_STR, "http,https");
  HTTP_OPT(CURLOPT_FOLLOWLOCATION, 0L);
  HTTP_OPT(CURLOPT_HTTP_VERSION, (long)CURL_HTTP_VERSION_1_1);
  HTTP_OPT(CURLOPT_PROXY, "");
  HTTP_OPT(CURLOPT_NOSIGNAL, 1L);
  HTTP_OPT(CURLOPT_TIMEOUT_MS, timeout_ms);
  HTTP_OPT(CURLOPT_SSLVERSION, (long)CURL_SSLVERSION_TLSv1_2);
  HTTP_OPT(CURLOPT_SSL_VERIFYPEER, 1L);
  HTTP_OPT(CURLOPT_SSL_VERIFYHOST, 2L);
  if (ca_path) {
    HTTP_OPT(CURLOPT_CAPATH, NULL);
    HTTP_OPT(CURLOPT_CAINFO_BLOB, &ca_blob);
  }
  HTTP_OPT(CURLOPT_ACCEPT_ENCODING, "gzip");
  HTTP_OPT(CURLOPT_HEADERFUNCTION, _http_header);
  HTTP_OPT(CURLOPT_HEADERDATA, &body);
  HTTP_OPT(CURLOPT_WRITEFUNCTION, _http_write);
  HTTP_OPT(CURLOPT_WRITEDATA, &body);
  if (post) {
    headers = curl_slist_append(NULL, "Content-Type: text/plain; charset=utf-8");
    if (!headers) { body.oom = 1; goto done; }
    struct curl_slist* next = curl_slist_append(headers, "Expect:");
    if (!next) { body.oom = 1; goto done; }
    headers = next;
    HTTP_OPT(CURLOPT_HTTPHEADER, headers);
    HTTP_OPT(CURLOPT_POST, 1L);
    HTTP_OPT(CURLOPT_POSTFIELDS, payload.s ? payload.s : "");
    HTTP_OPT(CURLOPT_POSTFIELDSIZE_LARGE, (curl_off_t)strlen(payload.s ? payload.s : ""));
  }
  code = curl_easy_perform(curl);
done:
#undef HTTP_OPT
  curl_easy_cleanup(curl);
  curl_slist_free_all(headers);
  Val result;
  if (body.header_error) result = _http_error("HTTP_CABECERAS: cabeceras inválidas o límite excedido (64 campos/16384 bytes)");
  else if (body.status > 599 || (!detailed && body.status >= 300)) {
    char message[64]; snprintf(message, sizeof(message), "HTTP_ESTADO: %ld", body.status);
    result = _http_error(message);
  } else if (body.exceeded) {
    char message[96]; snprintf(message, sizeof(message), "HTTP_LIMITE: el cuerpo supera %zu bytes", body_limit);
    result = _http_error(message);
  } else if (body.oom) result = _http_error("HTTP_LECTURA: memoria insuficiente");
  else if (ca_path && (code == CURLE_SSL_CACERT_BADFILE || code == CURLE_NOT_BUILT_IN || code == CURLE_UNKNOWN_OPTION)) result = _http_error("HTTP_CONFIGURACION: libcurl no pudo cargar la CA configurada");
  else if (code != CURLE_OK) {
    char message[256]; snprintf(message, sizeof(message), "%s: %s", body.status >= 200 ? "HTTP_LECTURA" : "HTTP_TRANSPORTE", curl_error[0] ? curl_error : curl_easy_strerror(code));
    result = _http_error(message);
  } else if (body.status < 200 || !body.headers_done) result = _http_error("HTTP_TRANSPORTE: respuesta HTTP incompleta");
  else if (!_http_text_valid((const unsigned char*)body.bytes, body.size)) result = _http_error("HTTP_TEXTO: el cuerpo no es UTF-8 válido o contiene NUL");
  else if (detailed) {
    Val header_items[64];
    for (size_t i=0; i<body.header_count; i++) {
      Val pair[] = {_v_str(body.header_names[i]), _v_str(body.header_values[i])};
      header_items[i] = _arrn(pair,2); header_items[i].t = T_TUP;
    }
    Val fields[] = {_v_int(body.status), _v_str(body.bytes ? body.bytes : ""), _arrn(header_items,(int)body.header_count)};
    Val response = _arrn(fields, detailed==2 ? 3 : 2); response.t = T_TUP;
    result = _res(response, 1);
  } else result = _res(_v_str(body.bytes ? body.bytes : ""), 1);
  _http_headers_clear(&body);
  free(body.bytes);
  free(ca_bytes);
  return result;
#endif
}
static Val _http_call_options(Val* args, int argc, int post, int configured) {
  return _http_call_full(args, argc, post, configured, 0);
}
static Val _http_call(Val* args, int argc, int post) {
  return _http_call_options(args, argc, post, 0);
}
#endif
