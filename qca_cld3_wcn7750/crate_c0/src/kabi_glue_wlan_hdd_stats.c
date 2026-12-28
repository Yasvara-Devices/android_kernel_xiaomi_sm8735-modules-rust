/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_stats */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_debugfs_llstat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_debugfs_mibstat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/cp_stats/inc/wlan_cfg80211_mc_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_nl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_host_get_peer_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, struct cdp_peer_stats * __kf_p3) {
    return (cdp_host_get_peer_stats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_request_rx_hw_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_request_rx_hw_stats)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_cdp_txrx_stats_request(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_txrx_stats_req * __kf_p2) {
    return (cdp_txrx_stats_request)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c0_cfg80211_vendor_event_alloc_ucast(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, unsigned int __kf_p2, int __kf_p3, int __kf_p4, gfp_t __kf_p5) {
    return (cfg80211_vendor_event_alloc_ucast)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

struct qdf_mac_addr * __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_get_netdev_mac_addr(struct hdd_adapter * __kf_p0) {
    return (hdd_adapter_get_netdev_mac_addr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_is_noise_floor_invalid(uint32_t __kf_p0) {
    return (is_noise_floor_invalid)(__kf_p0);
}

struct nan_vdev_priv_obj * __kabi_wrap_qca_cld3_wcn7750_c0_nan_get_vdev_priv_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (nan_get_vdev_priv_obj)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_put_s32(struct sk_buff * __kf_p0, int __kf_p1, s32 __kf_p2) {
    return (nla_put_s32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_put_s8(struct sk_buff * __kf_p0, int __kf_p1, s8 __kf_p2) {
    return (nla_put_s8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_nla_total_size_64bit(int __kf_p0) {
    return (nla_total_size_64bit)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c0_nlmsg_data(const struct nlmsghdr * __kf_p0) {
    return (nlmsg_data)(__kf_p0);
}

struct nlmsghdr * __kabi_wrap_qca_cld3_wcn7750_c0_nlmsg_put(struct sk_buff * __kf_p0, u32 __kf_p1, u32 __kf_p2, int __kf_p3, int __kf_p4, int __kf_p5) {
    return (nlmsg_put)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_do_div(uint64_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_do_div)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_info_get(struct wlan_objmgr_vdev * __kf_p0, struct enhance_roam_info ** __kf_p1, uint8_t __kf_p2) {
    return (ucfg_cm_roam_info_get)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_stats_info_get(struct wlan_objmgr_vdev * __kf_p0, struct enhance_roam_info ** __kf_p1, uint32_t * __kf_p2) {
    return (ucfg_cm_roam_stats_info_get)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_cm_roam_stats_info_put(struct enhance_roam_info * __kf_p0) {
    (ucfg_cm_roam_stats_info_put)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ext_opr_rate(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, qdf_size_t __kf_p2) {
    return (ucfg_mlme_get_ext_opr_rate)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_mcs_rate(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, qdf_size_t __kf_p2) {
    return (ucfg_mlme_get_mcs_rate)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_opr_rate(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, qdf_size_t __kf_p2) {
    return (ucfg_mlme_get_opr_rate)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_vht20_mcs9(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_vht20_mcs9)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_psoc_nif_fw_ext_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_fw_ext_cap_get)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_he_mcs_12_13_map(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_he_mcs_12_13_map)(__kf_p0);
}

/* TU wlan_hdd_stats | 22 static-inline wrappers | 0 asm helpers | tracepoints=false */
