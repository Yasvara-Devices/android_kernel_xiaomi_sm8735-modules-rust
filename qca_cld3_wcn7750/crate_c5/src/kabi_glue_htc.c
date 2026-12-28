/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::htc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_credit_history.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_hang_event.h"

int32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_dec_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_return)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_alloc_fl(qdf_device_t __kf_p0, qdf_size_t __kf_p1, int __kf_p2, int __kf_p3, int __kf_p4, const char * __kf_p5, uint32_t __kf_p6) {
    return (qdf_nbuf_alloc_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_put_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_put_tail)(__kf_p0, __kf_p1);
}

/* TU htc | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
