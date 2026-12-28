/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::lim_process_fils */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/include/lim_process_fils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_send_messages.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_assoc_utils.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_copy_u16_be(uint8_t * __kf_p0, uint16_t __kf_p1) {
    (lim_copy_u16_be)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_u16_be(uint8_t * __kf_p0) {
    return (lim_get_u16_be)(__kf_p0);
}

/* TU lim_process_fils | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
