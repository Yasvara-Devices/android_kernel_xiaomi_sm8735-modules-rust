/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_crypto_global_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_def_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_param_handling_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_obj_mgr_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_ieee80211_hdrsize(const void * __kf_p0) {
    return (ieee80211_hdrsize)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_ieee80211_hdrspace(struct wlan_objmgr_pdev * __kf_p0, const void * __kf_p1) {
    return (ieee80211_hdrspace)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_omac1_aes_128(const uint8_t * __kf_p0, const uint8_t * __kf_p1, size_t __kf_p2, uint8_t * __kf_p3) {
    return (omac1_aes_128)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_omac1_aes_256(const uint8_t * __kf_p0, const uint8_t * __kf_p1, size_t __kf_p2, uint8_t * __kf_p3) {
    return (omac1_aes_256)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_get_random_bytes(void * __kf_p0, int __kf_p1) {
    (qdf_get_random_bytes)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_broadcast(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_broadcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_equal(const struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    return (qdf_is_macaddr_equal)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_group(struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_group)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_wlan_crypto_aes_gmac(const uint8_t * __kf_p0, size_t __kf_p1, uint8_t * __kf_p2, size_t __kf_p3, const uint8_t * __kf_p4, size_t __kf_p5, uint8_t * __kf_p6) {
    return (wlan_crypto_aes_gmac)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_crypto_is_data_protected(const void * __kf_p0) {
    return (wlan_crypto_is_data_protected)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_crypto_put_be16(uint8_t * __kf_p0, uint16_t __kf_p1) {
    (wlan_crypto_put_be16)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_get_peer_crypto_obj(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_get_peer_crypto_obj)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_get_vdev_crypto_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_get_vdev_crypto_obj)(__kf_p0);
}

enum wlan_peer_type __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_peer_type(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_peer_type)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_obj_lock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_obj_unlock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_unlock)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_link_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_link_id)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_cap_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_feat_cap_get)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_linkaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_linkaddr)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_macaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_macaddr)(__kf_p0);
}

/* TU wlan_crypto_global_api | 20 static-inline wrappers | 0 asm helpers | tracepoints=false */
