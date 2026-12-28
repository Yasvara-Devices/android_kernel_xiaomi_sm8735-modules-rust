/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_pmo_ucfg_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_apf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_arp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_ns.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_gtk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_wow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_lphb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_suspend_resume.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_pkt_filter.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_hw_filter.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_static_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_icmp.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_bus_suspend(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_core_get_wow_bus_suspend)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_configure_apf_per_screen_state(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_core_is_configure_apf_per_screen_state)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_update_dp_handle(struct wlan_objmgr_psoc * __kf_p0, void * __kf_p1) {
    (pmo_core_psoc_update_dp_handle)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_update_htc_handle(struct wlan_objmgr_psoc * __kf_p0, void * __kf_p1) {
    (pmo_core_psoc_update_htc_handle)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_update_power_save_mode(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    (pmo_core_psoc_update_power_save_mode)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_extscan_in_progress(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (pmo_core_update_extscan_in_progress)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_p2plo_in_progress(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (pmo_core_update_p2plo_in_progress)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_moddtim_user(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_core_vdev_get_moddtim_user)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_moddtim_user_active(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_core_vdev_get_moddtim_user_active)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_moddtim_user_enabled(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_core_vdev_get_moddtim_user_enabled)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_ps_opm_mode(struct wlan_objmgr_vdev * __kf_p0, enum powersave_mode * __kf_p1) {
    return (pmo_vdev_get_ps_opm_mode)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_set_ps_opm_mode(struct wlan_objmgr_vdev * __kf_p0, enum powersave_mode __kf_p1) {
    return (pmo_vdev_set_ps_opm_mode)(__kf_p0, __kf_p1);
}

/* TU wlan_pmo_ucfg_api | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
