/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_mlme_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_ucfg_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/core/src/wlan_twt_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_public_api.h"

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c3_get_wmi_unified_hdl_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (get_wmi_unified_hdl_from_psoc)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_dec(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_inc(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_inc)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_read(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_read)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_test_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_qdf_hex_str_to_binary(u8 * __kf_p0, const char * __kf_p1, size_t __kf_p2) {
    return (qdf_hex_str_to_binary)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_lcopy(char * __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    return (qdf_str_lcopy)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_len(const char * __kf_p0) {
    return (qdf_str_len)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_ucfg_mlme_get_connection_roaming_ini_present(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_connection_roaming_ini_present)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlo_mgr_is_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_mlo_mgr_is_link_switch_in_progress)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_get_macaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_macaddr)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_mlme_get_mldaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_get_mldaddr)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext2_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_fw_ext2_cap_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_nss(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_nss)(__kf_p0);
}

/* TU wlan_mlme_main | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
