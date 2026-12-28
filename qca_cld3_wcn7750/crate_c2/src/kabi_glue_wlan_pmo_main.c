/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_pmo_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/dispatcher/inc/wlan_fwol_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_icmp.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2___pmo_spinlock_bh_safe(struct pmo_psoc_priv_obj * __kf_p0) {
    return (__pmo_spinlock_bh_safe)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_vdev_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_get_vdev_opmode)(__kf_p0);
}

struct pmo_psoc_priv_obj * __kabi_wrap_qca_cld3_wcn7750_c2_pmo_psoc_get_priv(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_psoc_get_priv)(__kf_p0);
}

struct pmo_vdev_priv_obj * __kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_priv(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_vdev_get_priv)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_ipa_config_is_enabled(void) {
    return (wlan_ipa_config_is_enabled)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_ipa_config_is_opt_wifi_dp_enabled(void) {
    return (wlan_ipa_config_is_opt_wifi_dp_enabled)();
}

/* TU wlan_pmo_main | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
