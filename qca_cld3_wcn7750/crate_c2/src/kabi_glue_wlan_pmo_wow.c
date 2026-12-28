/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_pmo_wow */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_wow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_static_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/cfg_nan_api.h"

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_vdev_op_mode(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_core_get_vdev_op_mode)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_extscan_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_core_is_extscan_in_progress)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_lpass_enabled(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_core_is_lpass_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_p2plo_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_core_is_p2plo_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_event_bitmap_idx(WOW_WAKE_EVENT_TYPE __kf_p0, uint32_t __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3) {
    (pmo_get_event_bitmap_idx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_wow_default_ptrn(struct pmo_vdev_priv_obj * __kf_p0) {
    return (pmo_get_wow_default_ptrn)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_wow_user_ptrn(struct pmo_vdev_priv_obj * __kf_p0) {
    return (pmo_get_wow_user_ptrn)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_intersect_packet_filter(struct pmo_psoc_priv_obj * __kf_p0) {
    return (pmo_intersect_packet_filter)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_set_wow_default_ptrn(struct pmo_vdev_priv_obj * __kf_p0, uint8_t __kf_p1) {
    (pmo_set_wow_default_ptrn)(__kf_p0, __kf_p1);
}

/* TU wlan_pmo_wow | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
