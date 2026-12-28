/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_scan_manager_6ghz */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_services_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_manager.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_is_macaddr_zero(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_zero)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_reg_is_chan_enum_invalid(enum channel_enum __kf_p0) {
    return (reg_is_chan_enum_invalid)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_fw_ext_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_fw_ext_cap_get)(__kf_p0, __kf_p1);
}

struct wlan_objmgr_pdev * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_pdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_pdev)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc)(__kf_p0);
}

struct wlan_scan_obj * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_scan_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_scan_obj)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_opmode)(__kf_p0);
}

/* TU wlan_scan_manager_6ghz | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
