/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_tx_desc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.h"

struct dp_tx_desc_pool_s * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_spcl_tx_desc_pool(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_spcl_tx_desc_pool)(__kf_p0, __kf_p1);
}

struct dp_tx_ext_desc_pool_s * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tx_ext_desc_pool(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_tx_ext_desc_pool)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_updated_tx_desc(struct cdp_ctrl_objmgr_psoc * __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (dp_get_updated_tx_desc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_flow_pool_member_clean(struct dp_tx_desc_pool_s * __kf_p0) {
    (dp_tx_flow_pool_member_clean)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_pwr2(int __kf_p0) {
    return (qdf_get_pwr2)(__kf_p0);
}

/* TU dp_tx_desc | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
