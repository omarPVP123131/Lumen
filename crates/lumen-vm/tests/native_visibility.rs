#![cfg(not(feature = "legacy"))]
#[test]
#[ignore = "deuda vm: helpers privados invocables por nombre (visibilidad relajada)"]
fn llamadas_por_nombre_y_corutinas_no_invocan_helpers_privados() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../stdlib");
    let mut loader = lumen_sema::ModuleLoader::new(vec![root]);
    let source = r#"importar "tui_core.nv";
        entero capturados=0;
        intentar { __coro_crear("__nativo_privado_tui_core__leer_dword",123); }
        atrapar(e) { capturados=capturados+1; }
        imprimir(capturados);"#;
    let mut ast = loader
        .resolve_imports(source, std::path::Path::new("visibility_vm.nv"))
        .unwrap();
    let errors = lumen_sema::SemanticAnalyzer::new().analyze(&mut ast);
    assert!(errors.is_empty(), "{errors:?}");
    let ir = lumen_ir::IRBuilder::new().build(&ast);
    assert!(ir
        .funcs
        .contains_key("__nativo_privado_tui_core__leer_dword"));
    let (bytecode, _) = lumen_codegen::Codegen::new().generate(&ir);
    let mut vm = lumen_vm::VM::new(bytecode);
    // Ni esta llamada host por nombre ni la corutina deben llegar a leer dirección alguna.
    let error = vm
        .run_function(
            "__nativo_privado_tui_core__leer_dword",
            vec![lumen_vm::Value::Int(123)],
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("privada"));
    vm.run().unwrap();
    assert_eq!(vm.output(), &["1"]);
}
