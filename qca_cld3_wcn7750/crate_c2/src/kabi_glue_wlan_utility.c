/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_utility */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_str.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2___qdf_bitmap_empty(unsigned long * __kf_p0, unsigned long __kf_p1) {
    return (__qdf_bitmap_empty)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2___qdf_clear_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2___qdf_set_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    (__qdf_set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_minidump_log(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_minidump_remove(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_remove)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_cap_get(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_pdev_nif_feat_cap_get)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_max_vdev_count(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_max_vdev_count)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_peer_count(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_peer_count)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_is_mlo_bridge_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_bridge_vdev)(__kf_p0);
}

/* TU wlan_utility | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
