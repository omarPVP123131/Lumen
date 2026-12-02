"""Caracterización 3.102.19; NO especificación de tipos futuros.

Los oráculos se fijan desde reglas leídas/reproducciones explícitas, nunca desde
consenso entre motores ni aceptación automática de una nueva salida.
"""

SCALARS = {
    "entero": ("entero", "7", "entero", "7"),
    "decimal": ("decimal", "2.5", "decimal", "2.5"),
    "texto": ("texto", '"texto"', "texto", "texto"),
    "booleano": ("booleano", "verdadero", "booleano", "true"),
    "numero": ("numero", '"dinamico"', "texto", "dinamico"),
    "cualquiera": ("cualquiera", '"dinamico"', "texto", "dinamico"),
}
CONTEXTS = ("declaracion", "reasignacion", "argumento", "retorno")


def scalar_cases():
    cases = []
    for target, (_, initial, _, _) in SCALARS.items():
        for value, (source_type, literal, runtime_type, runtime_value) in SCALARS.items():
            compatible = (target == value or target in ("numero", "cualquiera")
                          or value in ("numero", "cualquiera")
                          or (target == "decimal" and value == "entero"))
            prelude = f"{source_type} origen={literal}; "
            for context in CONTEXTS:
                if context == "declaracion":
                    body = f"{target} destino=origen;"
                    result = "destino"
                elif context == "reasignacion":
                    body = f"{target} destino={initial}; destino=origen;"
                    result = "destino"
                elif context == "argumento":
                    body = f"funcion {target} caso({target} x){{retornar x;}}"
                    result = "caso(origen)"
                else:
                    body = f"funcion {target} caso(){{retornar origen;}}"
                    result = "caso()"
                code = "E041" if context == "argumento" else "E102" if context == "retorno" else "E031"
                cases.append(dict(
                    id=f"{context}_{target}_desde_{value}", family="scalar", context=context,
                    target=target, value=value,
                    source=prelude + body + (f" {result};" if context == "argumento" else ""),
                    expected_codes=[] if compatible else [code],
                    # The annotation does not insert coercions in current IR.
                    runtime_source=prelude + body + f" sea visto={result}; imprimir(__tipo_de(visto)); imprimir(visto);",
                    expected_stdout=f"{runtime_type}\n{runtime_value}\n",
                ))
    return cases


def boundary_cases():
    # (id, source, expected semantic codes); intentional loopholes remain accepted.
    rows = [
        ("lista_heterogenea_entero_primero", 'lista<entero> xs=[1,"texto"];', []),
        ("lista_heterogenea_texto_primero", 'lista<entero> xs=["texto",1];', ["E031"]),
        ("lista_numerica_entero_primero", 'lista<entero> xs=[1,2.5];', []),
        ("lista_numerica_decimal_primero", 'lista<entero> xs=[2.5,1];', ["E031"]),
        ("lista_vacia", 'lista<entero> xs=[];', []),
        ("lista_decimal_desde_entero", 'lista<decimal> xs=[1];', []),
        ("lista_dinamica_desde_texto", 'lista<cualquiera> xs=["texto"]; lista<entero> ys=xs;', []),
        ("opcion_ninguno", 'opcion<entero> x=ninguno;', []),
        ("opcion_texto_incompatible", 'opcion<entero> x=algun("texto");', ["E031"]),
        ("opcion_dinamica", 'cualquiera v="texto"; opcion<entero> x=algun(v);', []),
        ("resultado_error_sin_ok", 'resultado<entero,texto> x=error("fallo");', []),
        ("resultado_ok_incompatible", 'resultado<entero,texto> x=exito("texto");', ["E031"]),
        ("retorno_vacio_a_dinamico", 'funcion void nada(){} funcion cualquiera f(){retornar nada();}', ["E102"]),
        ("declaracion_vacio_a_dinamico", 'funcion void nada(){} cualquiera x=nada();', []),
        ("argumento_vacio_a_dinamico", 'funcion void nada(){} funcion void f(cualquiera x){} f(nada());', []),
        ("generico_retorno_sin_restriccion", 'funcion T f<T>(){retornar "texto";} entero x=f<entero>();', []),
        ("generico_aridad_extra", 'funcion T f<T>(T x){retornar x;} entero x=f<entero,texto>(1);', []),
        ("nominal_desconocido_en_firma", 'funcion Fantasma f(Fantasma x){retornar x;}', []),
        ("genericos_mismo_nombre_borrados", 'estructura Caja<T>{v:T} funcion void toma(Caja<entero> x){} toma(Caja<texto>{v:"texto"});', []),
        ("prestado_mut_desde_inmutable", 'funcion void f(prestado mut entero x){} funcion void g(prestado entero x){f(x);}', []),
        ("dueno_desde_valor", 'funcion dueno entero f(){retornar 1;}', []),
        ("funcion_param_covarianza_actual", 'funcion entero f(entero x){retornar x;} funcion void usa(funcion(decimal) entero g){} usa(f);', []),
        ("funcion_param_contravarianza_rechazada", 'funcion entero f(decimal x){retornar 1;} funcion void usa(funcion(entero) entero g){} usa(f);', ["E041"]),
        ("cast_lista_no_verifica_contenido", 'lista<entero> xs=["texto"] como lista<entero>;', []),
        ("cast_nominal_no_verifica_valor", 'estructura P{v:entero} funcion P f(){retornar "texto" como P;}', []),
    ]
    return [dict(id=name, family="boundary", source=source, expected_codes=codes)
            for name, source, codes in rows]


def all_cases():
    return scalar_cases() + boundary_cases()


def runtime_cases():
    selected = {
        "declaracion_decimal_desde_entero", "reasignacion_decimal_desde_entero",
        "argumento_decimal_desde_entero", "retorno_decimal_desde_entero",
        "declaracion_entero_desde_cualquiera", "argumento_entero_desde_numero",
        "retorno_entero_desde_cualquiera", "declaracion_cualquiera_desde_entero",
    }
    cases = [dict(c, source=c["runtime_source"]) for c in scalar_cases() if c["id"] in selected]
    extra = [
        ("lista_heterogenea_valor_real", 'lista<entero> xs=[1,"texto"]; imprimir(__tipo_de(xs[1])); imprimir(xs[1]);', "texto\ntexto\n"),
        ("generico_retorno_valor_real", 'funcion T f<T>(){retornar "texto";} entero x=f<entero>(); imprimir(__tipo_de(x)); imprimir(x);', "texto\ntexto\n"),
        ("cast_lista_valor_real", 'lista<entero> xs=["texto"] como lista<entero>; imprimir(__tipo_de(xs[0])); imprimir(xs[0]);', "texto\ntexto\n"),
        ("cast_nominal_valor_real", 'estructura P{v:entero} funcion P f(){retornar "texto" como P;} sea x=f(); imprimir(__tipo_de(x)); imprimir(x);', "texto\ntexto\n"),
    ]
    cases += [dict(id=n, family="runtime", source=s, expected_codes=[], expected_stdout=o) for n,s,o in extra]
    return cases
