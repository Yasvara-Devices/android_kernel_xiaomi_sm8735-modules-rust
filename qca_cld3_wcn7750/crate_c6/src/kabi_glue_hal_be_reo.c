/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::hal_be_reo */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_reo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_reo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/be/hal_be_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c6___qdf_clear_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6___qdf_set_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_set_bit)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_find_one_bit(uint8_t __kf_p0) {
    return (hal_find_one_bit)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_find_zero_bit(uint8_t __kf_p0) {
    return (hal_find_zero_bit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_reo_status_get_header(hal_ring_desc_t __kf_p0, int __kf_p1, void * __kf_p2, struct hal_soc * __kf_p3) {
    (hal_reo_status_get_header)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct hal_srng * __kabi_wrap_qca_cld3_wcn7750_c6_hal_ring_handle_to_hal_srng(hal_ring_handle_t __kf_p0) {
    return (hal_ring_handle_to_hal_srng)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_uniform_desc_hdr_setup(uint32_t * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (hal_uniform_desc_hdr_setup)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_update_non_ba_win_size(int __kf_p0, uint32_t __kf_p1) {
    return (hal_update_non_ba_win_size)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_update_stats_counter_index(uint32_t * __kf_p0, uint8_t __kf_p1) {
    (hal_update_stats_counter_index)(__kf_p0, __kf_p1);
}

/* TU hal_be_reo | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
