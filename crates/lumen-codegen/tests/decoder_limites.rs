use lumen_codegen::bytecode::DefaultValue;
use lumen_codegen::{Bytecode, FuncMeta, Instruction, Opcode};

#[test]
fn cabeceras_v6_v7_truncadas_devuelven_error_sin_panic() {
    for version in [6u32, 7] {
        let mut empty = Bytecode::new().encode();
        empty[4..8].copy_from_slice(&version.to_le_bytes());
        assert_eq!(empty.len(), 32);
        for length in 0..empty.len() {
            let result = std::panic::catch_unwind(|| Bytecode::decode(&empty[..length]));
            assert!(
                result.is_ok(),
                "panic for version {version}, prefix {length}"
            );
            assert!(
                result.unwrap().is_err(),
                "accepted truncated header {length}"
            );
        }
        assert!(
            Bytecode::decode(&empty).is_ok(),
            "err={:?}",
            Bytecode::decode(&empty).err()
        );
    }
}

#[test]
fn contadores_de_seccion_imposibles_no_reservan_memoria_declarada() {
    for version in [6u32, 7] {
        for offset in [8, 12, 16, 20, 24, 28] {
            let mut bytes = Bytecode::new().encode();
            bytes[4..8].copy_from_slice(&version.to_le_bytes());
            bytes[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
            assert!(
                Bytecode::decode(&bytes).is_err(),
                "version {version} offset {offset}"
            );
        }
    }
}

#[test]
fn contadores_de_parametros_y_defaults_tambien_se_acotan() {
    // Four empty pools; one function. Empty name, params/defaults fields/start
    // and an empty instruction count, enough bytes for the minimum metadata.
    let mut bytes = Bytecode::new().encode();
    bytes[24..28].copy_from_slice(&1u32.to_le_bytes());
    bytes.truncate(28);
    bytes.extend_from_slice(&[0u8; 24]);
    for offset in [32, 36] {
        let mut corrupt = bytes.clone();
        corrupt[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(
            Bytecode::decode(&corrupt).is_err(),
            "metadata offset {offset}"
        );
    }
}

#[test]
fn encode_decode_y_prefijos_de_chunk_con_datos_no_hacen_panic() {
    let bytecode = Bytecode {
        instructions: vec![
            Instruction::WithNum(Opcode::PushInt, 42.0),
            Instruction::WithStr(Opcode::PushStr, "hola".into()),
            Instruction::Simple(Opcode::Halt),
        ],
        strings: vec!["hola".into()],
        ints: vec![42],
        nums: vec![1.5],
        names: vec!["f".into()],
        funcs: vec![FuncMeta {
            name: "f".into(),
            params: vec!["a".into(), "b".into(), "c".into(), "d".into(), "e".into()],
            defaults: vec![
                None,
                Some(DefaultValue::Int(7)),
                Some(DefaultValue::Float(2.5)),
                Some(DefaultValue::Str("dato".into())),
                Some(DefaultValue::Bool(true)),
            ],
            start: 0,
        }],
    };
    let encoded = bytecode.encode();
    let (decoded, warnings) = Bytecode::decode(&encoded).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(decoded.encode(), encoded);
    for end in 0..encoded.len() {
        // Not a claim that every incomplete instruction is rejected: existing
        // tolerant instruction decoding and semantic validation remain separate.
        assert!(
            std::panic::catch_unwind(|| Bytecode::decode(&encoded[..end])).is_ok(),
            "prefix {end}"
        );
    }
}
