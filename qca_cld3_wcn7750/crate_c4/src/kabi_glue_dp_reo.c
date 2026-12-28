/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_reo */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"

int __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_send_cmd(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, enum hal_reo_cmd_type __kf_p2, struct hal_reo_cmd_params * __kf_p3) {
    return (hal_reo_send_cmd)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_status_update(hal_soc_handle_t __kf_p0, hal_ring_desc_t __kf_p1, void * __kf_p2, uint32_t __kf_p3, int * __kf_p4) {
    return (hal_reo_status_update)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_dst_get_next(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_dst_get_next)(__kf_p0, __kf_p1);
}

/* TU dp_reo | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
