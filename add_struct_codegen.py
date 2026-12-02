with open('stdlib/compiler/compiler_v5.nv', 'r') as f:
    content = f.read()

# Add StructInit and Index handling before the fallback in c_gen_expr_text
old = '''        // Llamada a función de usuario
        retornar callee_name ++ "(" ++ args_c ++ ")";
    }

    // Fallback: retornar valor por defecto
    retornar "0";
}'''

new = '''        // Llamada a función de usuario
        retornar callee_name ++ "(" ++ args_c ++ ")";
    }

    si a_texto(tp) == "StructInit" {
        texto sname = a_texto(__map_obtener(expr, "nombre"));
        numero flds = __map_obtener(expr, "campos");
        numero fc = __map_obtener(flds, "cnt");
        // Crear struct con N campos
        texto res_val = "lumen_val_struct(\"" ++ sname ++ "\", " ++ a_texto(fc) ++ ")";
        // Asignar cada campo: lumen_struct_set(&s, "campo", valor)
        texto stmts = "";
        entero fi = 0;
        mientras fi < fc {
            numero fitem = __map_obtener(flds, a_texto(fi));
            texto fnm = a_texto(__map_obtener(fitem, "nombre"));
            numero fval = __map_obtener(fitem, "valor");
            texto fvexpr = c_gen_expr_text(fval);
            si (fi > 0) { stmts = stmts ++ "; "; }
            stmts = stmts ++ "lumen_struct_set(&(" ++ res_val ++ "), \\\"" ++ fnm ++ "\\\", " ++ fvexpr ++ ")";
            fi = fi + 1;
        }
        si fc > 0 {
            retornar "(" ++ res_val ++ ", " ++ stmts ++ ", " ++ res_val ++ ")";
        }
        retornar res_val;
    }

    si a_texto(tp) == "Index" {
        numero obj = __map_obtener(expr, "obj");
        numero idx = __map_obtener(expr, "idx");
        texto itp = a_texto(__map_obtener(idx, "tipo"));
        si a_texto(itp) == "Texto" {
            // Acceso a campo de struct por nombre: obj.campo
            texto fname = a_texto(__map_obtener(idx, "v"));
            texto oexpr = c_gen_expr_text(obj);
            retornar "lumen_struct_get(" ++ oexpr ++ ", \\\"" ++ fname ++ "\\\")";
        } sino {
            // Acceso por índice numérico (array): no soportado en C backend todavía
            retornar "lumen_val_int(0)";
        }
    }

    // Fallback: retornar valor por defecto
    retornar "0";
}'''

if old in content:
    content = content.replace(old, new, 1)
    with open('stdlib/compiler/compiler_v5.nv', 'w') as f:
        f.write(content)
    print("StructInit and Index codegen added to c_gen_expr_text")
else:
    print("Pattern not found")
