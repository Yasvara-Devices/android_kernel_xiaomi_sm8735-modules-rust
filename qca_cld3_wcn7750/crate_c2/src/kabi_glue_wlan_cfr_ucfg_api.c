/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_cfr_ucfg_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/dispatcher/inc/wlan_cfr_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/core/inc/cfr_defs_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/dispatcher/inc/wlan_cfr_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfr_clr_dbg_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_cfr_clr_dbg_stats)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfr_filter(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, bool __kf_p2, struct cdp_monitor_filter * __kf_p3, bool __kf_p4) {
    (cdp_cfr_filter)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_get_cfr_dbg_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_cfr_rcc_stats * __kf_p2) {
    (cdp_get_cfr_dbg_stats)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_cdp_get_cfr_rcc(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_get_cfr_rcc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_set_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_dp_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_dp_handle)(__kf_p0);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_selfpeer(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_selfpeer)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_special_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_special_vdev)(__kf_p0);
}

/* TU wlan_cfr_ucfg_api | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
