with open('stdlib/compiler/compiler_v5.nv', 'r') as f:
    content = f.read()

# Replace the LumenType enum and lumen_val struct definition
old = '''    // Tipo de valor Lumen
    codigo = codigo ++ "typedef enum { LUMEN_INT, LUMEN_STR, LUMEN_BOOL } LumenType;\\n";
    codigo = codigo ++ "typedef struct {\\n";
    codigo = codigo ++ "    LumenType tipo;\\n";
    codigo = codigo ++ "    long long int_val;\\n";
    codigo = codigo ++ "    char* str_val;\\n";
    codigo = codigo ++ "    int bool_val;\\n";
    codigo = codigo ++ "} lumen_val;\\n\\n";
    // Helper functions to create lumen_val from literals'''

new = '''    // Tipo de valor Lumen
    codigo = codigo ++ "typedef enum { LUMEN_INT, LUMEN_STR, LUMEN_BOOL, LUMEN_STRUCT } LumenType;\\n";
    codigo = codigo ++ "typedef struct {\\n";
    codigo = codigo ++ "    char* name;\\n";
    codigo = codigo ++ "    lumen_val value;\\n";
    codigo = codigo ++ "} lumen_struct_field;\\n";
    codigo = codigo ++ "typedef struct {\\n";
    codigo = codigo ++ "    LumenType tipo;\\n";
    codigo = codigo ++ "    long long int_val;\\n";
    codigo = codigo ++ "    char* str_val;\\n";
    codigo = codigo ++ "    int bool_val;\\n";
    codigo = codigo ++ "    lumen_struct_field* struct_fields;\\n";
    codigo = codigo ++ "    int struct_field_cnt;\\n";
    codigo = codigo ++ "} lumen_val;\\n\\n";
    // Helper functions for structs
    codigo = codigo ++ "lumen_val lumen_val_struct(char* name, int field_cnt) {\\n";
    codigo = codigo ++ "    lumen_val v;\\n";
    codigo = codigo ++ "    v.tipo = LUMEN_STRUCT;\\n";
    codigo = codigo ++ "    v.int_val = 0;\\n";
    codigo = codigo ++ "    v.str_val = NULL;\\n";
    codigo = codigo ++ "    v.bool_val = 0;\\n";
    codigo = codigo ++ "    v.struct_fields = (lumen_struct_field*)malloc(field_cnt * sizeof(lumen_struct_field));\\n";
    codigo = codigo ++ "    v.struct_field_cnt = field_cnt;\\n";
    codigo = codigo ++ "    for (int k = 0; k < field_cnt; k++) {\\n";
    codigo = codigo ++ "        v.struct_fields[k].name = NULL;\\n";
    codigo = codigo ++ "        v.struct_fields[k].value.tipo = LUMEN_INT;\\n";
    codigo = codigo ++ "        v.struct_fields[k].value.int_val = 0;\\n";
    codigo = codigo ++ "        v.struct_fields[k].value.str_val = NULL;\\n";
    codigo = codigo ++ "        v.struct_fields[k].value.bool_val = 0;\\n";
    codigo = codigo ++ "        v.struct_fields[k].value.struct_fields = NULL;\\n";
    codigo = codigo ++ "        v.struct_fields[k].value.struct_field_cnt = 0;\\n";
    codigo = codigo ++ "    }\\n";
    codigo = codigo ++ "    return v;\\n";
    codigo = codigo ++ "}\\n\\n";
    codigo = codigo ++ "void lumen_struct_set(lumen_val* s, char* fname, lumen_val val) {\\n";
    codigo = codigo ++ "    for (int k = 0; k < s->struct_field_cnt; k++) {\\n";
    codigo = codigo ++ "        if (s->struct_fields[k].name != NULL && strcmp(s->struct_fields[k].name, fname) == 0) {\\n";
    codigo = codigo ++ "            s->struct_fields[k].value = val;\\n";
    codigo = codigo ++ "            return;\\n";
    codigo = codigo ++ "        }\\n";
    codigo = codigo ++ "    }\\n";
    codigo = codigo ++ "}\\n\\n";
    codigo = codigo ++ "lumen_val lumen_struct_get(lumen_val s, char* fname) {\\n";
    codigo = codigo ++ "    lumen_val empty;\\n";
    codigo = codigo ++ "    empty.tipo = LUMEN_INT;\\n";
    codigo = codigo ++ "    empty.int_val = 0;\\n";
    codigo = codigo ++ "    empty.str_val = NULL;\\n";
    codigo = codigo ++ "    empty.bool_val = 0;\\n";
    codigo = codigo ++ "    empty.struct_fields = NULL;\\n";
    codigo = codigo ++ "    empty.struct_field_cnt = 0;\\n";
    codigo = codigo ++ "    for (int k = 0; k < s.struct_field_cnt; k++) {\\n";
    codigo = codigo ++ "        if (s.struct_fields[k].name != NULL && strcmp(s.struct_fields[k].name, fname) == 0) {\\n";
    codigo = codigo ++ "            return s.struct_fields[k].value;\\n";
    codigo = codigo ++ "        }\\n";
    codigo = codigo ++ "    }\\n";
    codigo = codigo ++ "    return empty;\\n";
    codigo = codigo ++ "}\\n\\n";
    // Helper functions to create lumen_val from literals'''

if old in content:
    content = content.replace(old, new, 1)
    with open('stdlib/compiler/compiler_v5.nv', 'w') as f:
        f.write(content)
    print("Struct support added to C runtime")
else:
    print("Pattern not found - checking what's actually there")
    import re
    m = re.search(r'// Tipo de valor Lumen.*?Helper functions to create lumen_val', content, re.DOTALL)
    if m:
        print("Found section:")
        print(repr(m.group()[:500]))
