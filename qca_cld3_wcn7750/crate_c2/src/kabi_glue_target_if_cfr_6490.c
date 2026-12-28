/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::target_if_cfr_6490 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr_6490.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr_enh.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2_cdp_enable_mon_reap_timer(ol_txrx_soc_handle __kf_p0, enum cdp_mon_reap_source __kf_p1, bool __kf_p2) {
    return (cdp_enable_mon_reap_timer)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_set_cfr_rcc(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    (cdp_set_cfr_rcc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_cdp_wdi_event_sub(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, wdi_event_subscribe * __kf_p2, uint32_t __kf_p3) {
    return (cdp_wdi_event_sub)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_cdp_wdi_event_unsub(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, wdi_event_subscribe * __kf_p2, uint32_t __kf_p3) {
    return (cdp_wdi_event_unsub)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_nbuf_clone(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_clone)(__kf_p0);
}

/* TU target_if_cfr_6490 | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
