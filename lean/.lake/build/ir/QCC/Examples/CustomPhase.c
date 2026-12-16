// Lean compiler output
// Module: QCC.Examples.CustomPhase
// Imports: Init QCC.Semantics
#include <lean/lean.h>
#if defined(__clang__)
#pragma clang diagnostic ignored "-Wunused-parameter"
#pragma clang diagnostic ignored "-Wunused-label"
#elif defined(__GNUC__) && !defined(__CLANG__)
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-label"
#pragma GCC diagnostic ignored "-Wunused-but-set-variable"
#endif
#ifdef __cplusplus
extern "C" {
#endif
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter___rarg___boxed(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseSemantics(uint8_t, uint8_t);
extern lean_object* l_QCC_gaussianOne;
extern lean_object* l_QCC_gaussianI;
lean_object* lean_nat_to_int(lean_object*);
static lean_object* l_QCC_Examples_scaleZeroSemantics___closed__3;
static lean_object* l_QCC_Examples_scaleZeroSemantics___closed__2;
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter(lean_object*);
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter___rarg(uint8_t, uint8_t, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseMatrix(uint8_t, uint8_t);
static lean_object* l_QCC_Examples_scaleZeroSemantics___closed__1;
LEAN_EXPORT lean_object* l_QCC_Examples_scaleZeroSemantics___boxed(lean_object*, lean_object*);
extern lean_object* l_QCC_gaussianZero;
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter(lean_object*);
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter___rarg___boxed(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_QCC_Examples_scaleZeroSemantics(uint8_t, uint8_t);
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseSemantics___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter___rarg(uint8_t, uint8_t, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseMatrix___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseSemantics(uint8_t x_1, uint8_t x_2) {
_start:
{
if (x_1 == 0)
{
if (x_2 == 0)
{
lean_object* x_3; 
x_3 = l_QCC_gaussianOne;
return x_3;
}
else
{
lean_object* x_4; 
x_4 = l_QCC_gaussianZero;
return x_4;
}
}
else
{
if (x_2 == 0)
{
lean_object* x_5; 
x_5 = l_QCC_gaussianZero;
return x_5;
}
else
{
lean_object* x_6; 
x_6 = l_QCC_gaussianI;
return x_6;
}
}
}
}
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseSemantics___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; uint8_t x_4; lean_object* x_5; 
x_3 = lean_unbox(x_1);
lean_dec(x_1);
x_4 = lean_unbox(x_2);
lean_dec(x_2);
x_5 = l_QCC_Examples_customPhaseSemantics(x_3, x_4);
return x_5;
}
}
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseMatrix(uint8_t x_1, uint8_t x_2) {
_start:
{
lean_object* x_3; 
x_3 = l_QCC_Examples_customPhaseSemantics(x_2, x_1);
return x_3;
}
}
LEAN_EXPORT lean_object* l_QCC_Examples_customPhaseMatrix___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; uint8_t x_4; lean_object* x_5; 
x_3 = lean_unbox(x_1);
lean_dec(x_1);
x_4 = lean_unbox(x_2);
lean_dec(x_2);
x_5 = l_QCC_Examples_customPhaseMatrix(x_3, x_4);
return x_5;
}
}
static lean_object* _init_l_QCC_Examples_scaleZeroSemantics___closed__1() {
_start:
{
lean_object* x_1; lean_object* x_2; 
x_1 = lean_unsigned_to_nat(2u);
x_2 = lean_nat_to_int(x_1);
return x_2;
}
}
static lean_object* _init_l_QCC_Examples_scaleZeroSemantics___closed__2() {
_start:
{
lean_object* x_1; lean_object* x_2; 
x_1 = lean_unsigned_to_nat(0u);
x_2 = lean_nat_to_int(x_1);
return x_2;
}
}
static lean_object* _init_l_QCC_Examples_scaleZeroSemantics___closed__3() {
_start:
{
lean_object* x_1; lean_object* x_2; lean_object* x_3; 
x_1 = l_QCC_Examples_scaleZeroSemantics___closed__1;
x_2 = l_QCC_Examples_scaleZeroSemantics___closed__2;
x_3 = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(x_3, 0, x_1);
lean_ctor_set(x_3, 1, x_2);
return x_3;
}
}
LEAN_EXPORT lean_object* l_QCC_Examples_scaleZeroSemantics(uint8_t x_1, uint8_t x_2) {
_start:
{
if (x_1 == 0)
{
if (x_2 == 0)
{
lean_object* x_3; 
x_3 = l_QCC_Examples_scaleZeroSemantics___closed__3;
return x_3;
}
else
{
lean_object* x_4; 
x_4 = l_QCC_gaussianZero;
return x_4;
}
}
else
{
if (x_2 == 0)
{
lean_object* x_5; 
x_5 = l_QCC_gaussianZero;
return x_5;
}
else
{
lean_object* x_6; 
x_6 = l_QCC_gaussianOne;
return x_6;
}
}
}
}
LEAN_EXPORT lean_object* l_QCC_Examples_scaleZeroSemantics___boxed(lean_object* x_1, lean_object* x_2) {
_start:
{
uint8_t x_3; uint8_t x_4; lean_object* x_5; 
x_3 = lean_unbox(x_1);
lean_dec(x_1);
x_4 = lean_unbox(x_2);
lean_dec(x_2);
x_5 = l_QCC_Examples_scaleZeroSemantics(x_3, x_4);
return x_5;
}
}
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter___rarg(uint8_t x_1, uint8_t x_2, lean_object* x_3, lean_object* x_4, lean_object* x_5) {
_start:
{
if (x_1 == 0)
{
if (x_2 == 0)
{
lean_dec(x_5);
lean_inc(x_3);
return x_3;
}
else
{
lean_object* x_6; lean_object* x_7; lean_object* x_8; 
x_6 = lean_box(x_1);
x_7 = lean_box(x_2);
x_8 = lean_apply_4(x_5, x_6, x_7, lean_box(0), lean_box(0));
return x_8;
}
}
else
{
if (x_2 == 0)
{
lean_object* x_9; lean_object* x_10; lean_object* x_11; 
x_9 = lean_box(x_1);
x_10 = lean_box(x_2);
x_11 = lean_apply_4(x_5, x_9, x_10, lean_box(0), lean_box(0));
return x_11;
}
else
{
lean_dec(x_5);
lean_inc(x_4);
return x_4;
}
}
}
}
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = lean_alloc_closure((void*)(l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter___rarg___boxed), 5, 0);
return x_2;
}
}
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter___rarg___boxed(lean_object* x_1, lean_object* x_2, lean_object* x_3, lean_object* x_4, lean_object* x_5) {
_start:
{
uint8_t x_6; uint8_t x_7; lean_object* x_8; 
x_6 = lean_unbox(x_1);
lean_dec(x_1);
x_7 = lean_unbox(x_2);
lean_dec(x_2);
x_8 = l___private_QCC_Examples_CustomPhase_0__QCC_Examples_customPhaseSemantics_match__1_splitter___rarg(x_6, x_7, x_3, x_4, x_5);
lean_dec(x_4);
lean_dec(x_3);
return x_8;
}
}
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter___rarg(uint8_t x_1, uint8_t x_2, lean_object* x_3, lean_object* x_4, lean_object* x_5) {
_start:
{
if (x_1 == 0)
{
if (x_2 == 0)
{
lean_dec(x_5);
lean_inc(x_3);
return x_3;
}
else
{
lean_object* x_6; lean_object* x_7; lean_object* x_8; 
x_6 = lean_box(x_1);
x_7 = lean_box(x_2);
x_8 = lean_apply_4(x_5, x_6, x_7, lean_box(0), lean_box(0));
return x_8;
}
}
else
{
if (x_2 == 0)
{
lean_object* x_9; lean_object* x_10; lean_object* x_11; 
x_9 = lean_box(x_1);
x_10 = lean_box(x_2);
x_11 = lean_apply_4(x_5, x_9, x_10, lean_box(0), lean_box(0));
return x_11;
}
else
{
lean_dec(x_5);
lean_inc(x_4);
return x_4;
}
}
}
}
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter(lean_object* x_1) {
_start:
{
lean_object* x_2; 
x_2 = lean_alloc_closure((void*)(l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter___rarg___boxed), 5, 0);
return x_2;
}
}
LEAN_EXPORT lean_object* l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter___rarg___boxed(lean_object* x_1, lean_object* x_2, lean_object* x_3, lean_object* x_4, lean_object* x_5) {
_start:
{
uint8_t x_6; uint8_t x_7; lean_object* x_8; 
x_6 = lean_unbox(x_1);
lean_dec(x_1);
x_7 = lean_unbox(x_2);
lean_dec(x_2);
x_8 = l___private_QCC_Examples_CustomPhase_0__QCC_identityMatrix_match__1_splitter___rarg(x_6, x_7, x_3, x_4, x_5);
lean_dec(x_4);
lean_dec(x_3);
return x_8;
}
}
lean_object* initialize_Init(uint8_t builtin, lean_object*);
lean_object* initialize_QCC_Semantics(uint8_t builtin, lean_object*);
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_QCC_Examples_CustomPhase(uint8_t builtin, lean_object* w) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
res = initialize_Init(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_QCC_Semantics(builtin, lean_io_mk_world());
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
l_QCC_Examples_scaleZeroSemantics___closed__1 = _init_l_QCC_Examples_scaleZeroSemantics___closed__1();
lean_mark_persistent(l_QCC_Examples_scaleZeroSemantics___closed__1);
l_QCC_Examples_scaleZeroSemantics___closed__2 = _init_l_QCC_Examples_scaleZeroSemantics___closed__2();
lean_mark_persistent(l_QCC_Examples_scaleZeroSemantics___closed__2);
l_QCC_Examples_scaleZeroSemantics___closed__3 = _init_l_QCC_Examples_scaleZeroSemantics___closed__3();
lean_mark_persistent(l_QCC_Examples_scaleZeroSemantics___closed__3);
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
