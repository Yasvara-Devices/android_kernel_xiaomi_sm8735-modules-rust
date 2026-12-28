/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::osif_twt_ext_req */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/twt/inc/osif_twt_req.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/twt/inc/osif_twt_ext_req.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_cfg80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/twt/inc/osif_twt_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_vdev_sync.h"

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c5_cfg80211_vendor_cmd_alloc_reply_skb(struct wiphy * __kf_p0, int __kf_p1) {
    return (cfg80211_vendor_cmd_alloc_reply_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_get_flag(const struct nlattr * __kf_p0) {
    return (nla_get_flag)(__kf_p0);
}

s32 __kabi_wrap_qca_cld3_wcn7750_c5_nla_get_s32(const struct nlattr * __kf_p0) {
    return (nla_get_s32)(__kf_p0);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c5_nla_get_u32(const struct nlattr * __kf_p0) {
    return (nla_get_u32)(__kf_p0);
}

u64 __kabi_wrap_qca_cld3_wcn7750_c5_nla_get_u64(const struct nlattr * __kf_p0) {
    return (nla_get_u64)(__kf_p0);
}

u8 __kabi_wrap_qca_cld3_wcn7750_c5_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_nest_end(struct sk_buff * __kf_p0, struct nlattr * __kf_p1) {
    return (nla_nest_end)(__kf_p0, __kf_p1);
}

struct nlattr * __kabi_wrap_qca_cld3_wcn7750_c5_nla_nest_start(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_nest_start)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_put_flag(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_put_flag)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_put_u8(struct sk_buff * __kf_p0, int __kf_p1, u8 __kf_p2) {
    return (nla_put_u8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_copy_macaddr(struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (qdf_copy_macaddr)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_create_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (qdf_create_work)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_destroy_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    (qdf_destroy_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_flush_work(qdf_work_t * __kf_p0) {
    (qdf_flush_work)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_is_macaddr_broadcast(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_broadcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_sched_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    return (qdf_sched_work)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg80211_nla_parse_nested(struct nlattr * *__kf_p0, int __kf_p1, const struct nlattr * __kf_p2, const struct nla_policy * __kf_p3) {
    return (wlan_cfg80211_nla_parse_nested)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg80211_nla_put_u64(struct sk_buff * __kf_p0, int __kf_p1, u64 __kf_p2) {
    return (wlan_cfg80211_nla_put_u64)(__kf_p0, __kf_p1, __kf_p2);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_get_psoc(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_psoc)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_macaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_macaddr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_obj_lock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_obj_unlock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_unlock)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_id)(__kf_p0);
}

struct vdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_ospriv(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_ospriv)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_peer_count(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_peer_count)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc)(__kf_p0);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_bss_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_bss_chan)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_macaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_macaddr)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_opmode)(__kf_p0);
}

/* TU osif_twt_ext_req | 32 static-inline wrappers | 0 asm helpers | tracepoints=false */
