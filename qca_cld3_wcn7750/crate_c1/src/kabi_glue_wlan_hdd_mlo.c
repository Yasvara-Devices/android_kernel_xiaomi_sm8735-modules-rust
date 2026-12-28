/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_hdd_mlo */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_vdev_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_attach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_mlo_dev_ctxt_attach)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_create(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1) {
    return (cdp_mlo_dev_ctxt_create)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_destroy(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1) {
    return (cdp_mlo_dev_ctxt_destroy)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cdp_mlo_dev_ctxt_detach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_mlo_dev_ctxt_detach)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_vendor_cmd_alloc_reply_skb(struct wiphy * __kf_p0, int __kf_p1) {
    return (cfg80211_vendor_cmd_alloc_reply_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_vendor_event(struct sk_buff * __kf_p0, gfp_t __kf_p1) {
    (cfg80211_vendor_event)(__kf_p0, __kf_p1);
}

struct sk_buff * __kabi_wrap_qca_cld3_wcn7750_c1_cfg80211_vendor_event_alloc(struct wiphy * __kf_p0, struct wireless_dev * __kf_p1, int __kf_p2, int __kf_p3, gfp_t __kf_p4) {
    return (cfg80211_vendor_event_alloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_hdd_adapter_get_index_of_link_info(struct wlan_hdd_link_info * __kf_p0) {
    return (hdd_adapter_get_index_of_link_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_hdd_adapter_get_next_active_link_info(struct hdd_adapter * __kf_p0, struct wlan_hdd_link_info ** __kf_p1) {
    (hdd_adapter_get_next_active_link_info)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

u8 __kabi_wrap_qca_cld3_wcn7750_c1_nla_get_u8(const struct nlattr * __kf_p0) {
    return (nla_get_u8)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_nest_end(struct sk_buff * __kf_p0, struct nlattr * __kf_p1) {
    return (nla_nest_end)(__kf_p0, __kf_p1);
}

struct nlattr * __kabi_wrap_qca_cld3_wcn7750_c1_nla_nest_start(struct sk_buff * __kf_p0, int __kf_p1) {
    return (nla_nest_start)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u16(struct sk_buff * __kf_p0, int __kf_p1, u16 __kf_p2) {
    return (nla_put_u16)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u32(struct sk_buff * __kf_p0, int __kf_p1, u32 __kf_p2) {
    return (nla_put_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_put_u8(struct sk_buff * __kf_p0, int __kf_p1, u8 __kf_p2) {
    return (nla_put_u8)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_nla_total_size(int __kf_p0) {
    return (nla_total_size)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_copy_macaddr(struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (qdf_copy_macaddr)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_zero(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_zero)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_lock_bh(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_bh)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_unlock_bh(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_bh)(__kf_p0);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_system_ticks(void) {
    return (qdf_system_ticks)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_system_ticks_to_msecs(unsigned long __kf_p0) {
    return (qdf_system_ticks_to_msecs)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_wlan_cfg80211_nla_parse_nested(struct nlattr * *__kf_p0, int __kf_p1, const struct nlattr * __kf_p2, const struct nla_policy * __kf_p3) {
    return (wlan_cfg80211_nla_parse_nested)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_dp_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_dp_handle)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_id)(__kf_p0);
}

struct vdev_osif_priv * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_ospriv(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_ospriv)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_mldaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_mldaddr)(__kf_p0);
}

/* TU wlan_hdd_mlo | 29 static-inline wrappers | 0 asm helpers | tracepoints=false */
