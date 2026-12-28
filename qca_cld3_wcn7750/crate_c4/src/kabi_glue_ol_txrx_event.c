/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::ol_txrx_event */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/txrx/ol_txrx_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/txrx/ol_txrx.h"

struct ol_txrx_soc_t * __kabi_wrap_qca_cld3_wcn7750_c4_cdp_soc_t_to_ol_txrx_soc_t(ol_txrx_soc_handle __kf_p0) {
    return (cdp_soc_t_to_ol_txrx_soc_t)(__kf_p0);
}

struct ol_txrx_pdev_t * __kabi_wrap_qca_cld3_wcn7750_c4_ol_txrx_get_pdev_from_pdev_id(struct ol_txrx_soc_t * __kf_p0, uint8_t __kf_p1) {
    return (ol_txrx_get_pdev_from_pdev_id)(__kf_p0, __kf_p1);
}

/* TU ol_txrx_event | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
