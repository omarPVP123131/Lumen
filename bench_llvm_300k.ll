; ModuleID = 'lumen'
source_filename = "bench_concat_300k.nv"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"

declare i64 @_lw_int(i64)
declare i64 @_lw_entry_status(i64)
declare i64 @_lw_concat2_mut_two(i64, i64)
declare i64 @_lw_h2i(i64)
declare double @_lw_h2f(i64)
declare double @llvm.sqrt.f64(double)
declare double @llvm.fabs.f64(double)
declare double @llvm.floor.f64(double)
declare double @llvm.ceil.f64(double)
declare double @llvm.round.f64(double)
declare double @llvm.pow.f64(double, double)
declare i64 @llvm.fptosi.sat.i64.f64(double)
declare void @_lw_throw_div()
declare void @_lw_iarr_push(i64, i64, i64, i64)
declare void @_lw_iarr_oob(i64, i64)
declare void @_lw_iarr_free(i64)
declare i64 @_lw_flt(double)
declare i64 @_lw_bool(i64)
declare i64 @_lw_str(i64)
declare i64 @_lw_void()
declare i64 @_lw_none()
declare void @_lw_print(i64)
declare void @_lw_print_blank()
declare i64 @_lw_join(i64, i64)
declare i64 @_lw_bin(i64, i64, i64)
declare i64 @_lw_un(i64, i64)
declare i64 @_lw_truthy_i(i64)
declare i64 @_lw_arr_new()
declare i64 @_lw_arr_push(i64, i64)
declare i64 @_lw_arr_get(i64, i64)
declare i64 @_lw_arr_set(i64, i64, i64)
declare i64 @_lw_arr_len(i64)
declare i64 @_lw_arr_rev(i64)
declare i64 @_lw_arr_sort(i64)
declare i64 @_lw_st_new()
declare i64 @_lw_st_add(i64, i64, i64)
declare i64 @_lw_st_get(i64, i64)
declare i64 @_lw_st_set(i64, i64, i64)
declare i64 @_lw_tup_new()
declare i64 @_lw_tup_push(i64, i64)
declare i64 @_lw_tup_get(i64, i64)
declare i64 @_lw_read()
declare i64 @_lw_typeof(i64)
declare i64 @_lw_to_text(i64)
declare i64 @_lw_sub(i64, i64, i64)
declare i64 @_lw_concat_list(i64)
declare i64 @_lw_some(i64)
declare i64 @_lw_ok(i64)
declare i64 @_lw_err(i64)
declare i64 @_lw_map_new()
declare i64 @_lw_map_set(i64, i64, i64)
declare i64 @_lw_map_get(i64, i64)
declare i64 @_lw_map_has(i64, i64)
declare i64 @_lw_map_len(i64)
declare i64 @_lw_map_keys(i64)
declare void @_lw_try_begin()
declare void @_lw_try_end()
declare i64 @_lw_err_active()
declare i64 @_lw_err_take()
declare void @_lw_bt_push(i64, i64, i64)
declare void @_lw_bt_pop()
declare void @_lw_bt_set_line(i64)
declare i64 @_lw_args()
declare i64 @_lw_kind(i64)
declare i64 @_lw_payload(i64)
declare i64 @_lw_enm_new(i64, i64, i64)
declare i64 @_lw_enm_variant_is(i64, i64)
declare i64 @_lw_fref(i64, i64)
declare i64 @_lw_fref_addr(i64)
declare i64 @_lw_mkref(i64)
declare i64 @_lw_load_slot(i64)
declare void @_lw_store_slot(i64, i64)
declare void @_lw_store_slot_direct(i64, i64)
declare i64 @_lw_dcp(i64)
declare i64 @_lw_arr_push_ip(i64, i64)
declare i64 @_lw_abs(i64)
declare i64 @_lw_sqrt(i64)
declare i64 @_lw_pow(i64, i64)
declare i64 @_lw_floor(i64)
declare i64 @_lw_ceil(i64)
declare i64 @_lw_round(i64)
declare i64 @_lw_arr_len_i(i64)
declare i64 @_lw_to_text_i(i64)
declare i64 @_lw_concat3(i64, i64, i64)
declare i64 @_lw_concat3_i(i64, i64, i64)
declare i64 @_lw_concat3_len_i(i64, i64, i64)
declare i64 @_lw_concat2_mut(i64, i64)
declare i64 @_lw_rodaja(i64, i64, i64, i64)
declare void @_lw_arr_push_slot(i64, i64)
declare void @_lw_arr_set_slot(i64, i64, i64)
declare i64 @_lw_fref_snap(i64, i64, i64, i64)
declare i64 @_lw_fref_enter(i64)
declare void @_lw_fref_leave(i64, i64)
declare i64 @_lw_call_builtin(i64, i64, i64)
declare void @_lw_fref_refresh(i64)
declare i64 @_lw_thr_arg_handle(i64)

@lw_str_0 = private unnamed_addr constant [1 x i8] c"\00"
@lw_str_2 = private unnamed_addr constant [17 x i8] c"CONCAT_OK\20largo=\00"
@lw_str_1 = private unnamed_addr constant [2 x i8] c"X\00"
@lw_str_8 = private unnamed_addr constant [9 x i8] c"__main__\00"
@lw_str_5 = private unnamed_addr constant [8 x i8] c"a_texto\00"
@lw_str_6 = private unnamed_addr constant [21 x i8] c"bench_concat_300k.nv\00"
@lw_str_4 = private unnamed_addr constant [6 x i8] c"largo\00"
@lw_str_7 = private unnamed_addr constant [10 x i8] c"principal\00"
@lw_str_3 = private unnamed_addr constant [6 x i8] c"print\00"

define i64 @lum___main__() !dbg !6 {
entry:
  %icell_i = alloca i64, align 8, !dbg !7
  store i64 0, i64* %icell_i, align 8, !dbg !7
  %icell_N = alloca i64, align 8, !dbg !7
  store i64 0, i64* %icell_N, align 8, !dbg !7
  %vcell_s = alloca [88 x i8], align 8, !dbg !7
  %void0 = call i64 @_lw_void(), !dbg !7
  %r30 = getelementptr [10 x i8], [10 x i8]* @lw_str_7, i64 0, i64 0
  %r31 = ptrtoint i8* %r30 to i64
  %r32 = getelementptr [21 x i8], [21 x i8]* @lw_str_6, i64 0, i64 0
  %r33 = ptrtoint i8* %r32 to i64
  call void @_lw_bt_push(i64 %r31, i64 %r33, i64 1)
  %r0 = ptrtoint [88 x i8]* %vcell_s to i64, !dbg !7
  call void @_lw_store_slot_direct(i64 %r0, i64 %void0), !dbg !7
  %r1 = getelementptr [1 x i8], [1 x i8]* @lw_str_0, i64 0, i64 0, !dbg !8
  %r2 = ptrtoint i8* %r1 to i64, !dbg !8
  %r3 = call i64 @_lw_str(i64 %r2), !dbg !8
  %r4 = ptrtoint [88 x i8]* %vcell_s to i64, !dbg !8
  call void @_lw_store_slot(i64 %r4, i64 %r3), !dbg !8
  store i64 0, i64* %icell_i, align 8, !dbg !9
  store i64 300000, i64* %icell_N, align 8, !dbg !10
  br label %L_0, !dbg !10
L_0:
  %r5 = load i64, i64* %icell_i, align 8, !dbg !11
  %r6 = load i64, i64* %icell_N, align 8, !dbg !11
  %r7 = icmp slt i64 %r5, %r6, !dbg !11
  br i1 %r7, label %jf_8, label %L_1, !dbg !11
jf_8:
  %r9 = ptrtoint [88 x i8]* %vcell_s to i64, !dbg !12
  %r10 = call i64 @_lw_load_slot(i64 %r9), !dbg !12
  %r11 = getelementptr [2 x i8], [2 x i8]* @lw_str_1, i64 0, i64 0, !dbg !12
  %r12 = ptrtoint i8* %r11 to i64, !dbg !12
  %r13 = call i64 @_lw_str(i64 %r12), !dbg !12
  %r14 = call i64 @_lw_bin(i64 1, i64 %r10, i64 %r13), !dbg !12
  call void @_lw_bt_set_line(i64 7), !dbg !12
  %r15 = call i64 @_lw_err_active(), !dbg !12
  %r16 = icmp ne i64 %r15, 0, !dbg !12
  br i1 %r16, label %ec_d_17, label %ec_o_18, !dbg !12
ec_d_17:
  call void @_lw_bt_pop()
  ret i64 %void0, !dbg !12
ec_o_18:
  %r19 = ptrtoint [88 x i8]* %vcell_s to i64, !dbg !12
  call void @_lw_store_slot(i64 %r19, i64 %r14), !dbg !12
  %r20 = load i64, i64* %icell_i, align 8, !dbg !13
  %r21 = add i64 %r20, 1, !dbg !13
  store i64 %r21, i64* %icell_i, align 8, !dbg !13
  br label %L_0, !dbg !13
L_1:
  %r22 = getelementptr [17 x i8], [17 x i8]* @lw_str_2, i64 0, i64 0, !dbg !14
  %r23 = ptrtoint i8* %r22 to i64, !dbg !14
  %r24 = call i64 @_lw_str(i64 %r23), !dbg !14
  call void @_lw_print(i64 %r24), !dbg !14
  %r25 = ptrtoint [88 x i8]* %vcell_s to i64, !dbg !15
  %r26 = call i64 @_lw_load_slot(i64 %r25), !dbg !15
  %r27 = call i64 @_lw_arr_len(i64 %r26), !dbg !15
  %r28 = call i64 @_lw_to_text(i64 %r27), !dbg !15
  call void @_lw_print(i64 %r28), !dbg !15
  %r29 = call i64 @_lw_int(i64 0), !dbg !15
  call void @_lw_bt_pop()
  ret i64 %r29, !dbg !15
}

define i64 @__lumen_ft___main__() !dbg !16 {
entry:
  %tres = call i64 @lum___main__(), !dbg !17
  ret i64 %tres, !dbg !17
}

declare void @_lw_gc_init()
declare void @_lw_gc_shutdown()
define i32 @main() !dbg !18 {
entry:
  call void @_lw_gc_init(), !dbg !19
  %res = call i64 @lum___main__(), !dbg !19
  %status = call i64 @_lw_entry_status(i64 %res), !dbg !19
  %exit_code = trunc i64 %status to i32, !dbg !19
  call void @_lw_gc_shutdown(), !dbg !19
  ret i32 %exit_code, !dbg !19
}

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!1, !2}
!0 = distinct !DICompileUnit(language: DW_LANG_C99, file: !3, producer: "Lumen AOT", isOptimized: true, runtimeVersion: 0, emissionKind: LineTablesOnly)
!1 = !{i32 7, !"Dwarf Version", i32 4}
!2 = !{i32 2, !"Debug Info Version", i32 3}
!3 = !DIFile(filename: "bench_concat_300k.nv", directory: ".")
!4 = !DISubroutineType(types: !5)
!5 = !{}
!6 = distinct !DISubprogram(name: "__main__", linkageName: "lum___main__", scope: !3, file: !3, line: 1, type: !4, scopeLine: 1, spFlags: DISPFlagDefinition, unit: !0)
!7 = !DILocation(line: 1, column: 1, scope: !6)
!8 = !DILocation(line: 3, column: 1, scope: !6)
!9 = !DILocation(line: 4, column: 1, scope: !6)
!10 = !DILocation(line: 5, column: 1, scope: !6)
!11 = !DILocation(line: 6, column: 1, scope: !6)
!12 = !DILocation(line: 7, column: 1, scope: !6)
!13 = !DILocation(line: 8, column: 1, scope: !6)
!14 = !DILocation(line: 10, column: 1, scope: !6)
!15 = !DILocation(line: 11, column: 1, scope: !6)
!16 = distinct !DISubprogram(name: "__lumen_ft___main__", linkageName: "__lumen_ft___main__", scope: !3, file: !3, line: 1, type: !4, scopeLine: 1, spFlags: DISPFlagDefinition, unit: !0)
!17 = !DILocation(line: 1, column: 1, scope: !16)
!18 = distinct !DISubprogram(name: "main", linkageName: "main", scope: !3, file: !3, line: 1, type: !4, scopeLine: 1, spFlags: DISPFlagDefinition, unit: !0)
!19 = !DILocation(line: 1, column: 1, scope: !18)
