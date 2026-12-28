/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_scan */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/wireless.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_group_addr(uint8_t * __kf_p0) {
    return (cds_is_group_addr)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_hdd_wlan_nla_put_u64(struct sk_buff * __kf_p0, int __kf_p1, u64 __kf_p2) {
    return (hdd_wlan_nla_put_u64)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_type(const struct nlattr * __kf_p0) {
    return (nla_type)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_list_size(qdf_list_t * __kf_p0) {
    return (qdf_list_size)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_eht_mld_id(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_mlme_get_eht_mld_id)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_scan_probe_unicast_ra(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_scan_probe_unicast_ra)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_dp_is_local_pkt_capture_active(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_dp_is_local_pkt_capture_active)(__kf_p0);
}

/* TU wlan_hdd_scan | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
