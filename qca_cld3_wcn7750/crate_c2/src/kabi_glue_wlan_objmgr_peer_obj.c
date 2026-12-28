/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_objmgr_peer_obj */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_global_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_pdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_vdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_destroy_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    (qdf_destroy_work)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_in_atomic(void) {
    return (qdf_in_atomic)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_list_size(qdf_list_t * __kf_p0) {
    return (qdf_list_size)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_sched_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1) {
    return (qdf_sched_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_peer_trace_deinit_lock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_objmgr_peer_trace_deinit_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_peer_trace_del_ref_list(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_objmgr_peer_trace_del_ref_list)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_peer_trace_init_lock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_objmgr_peer_trace_init_lock)(__kf_p0);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_next_peer_of_psoc(qdf_list_t * __kf_p0, struct wlan_objmgr_peer * __kf_p1) {
    return (wlan_peer_get_next_peer_of_psoc)(__kf_p0, __kf_p1);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_psoc(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_psoc)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_get_key_install_flag(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_get_key_install_flag)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_reset_seq_num(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_mlme_reset_seq_num)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_set_key_install_flag(struct wlan_objmgr_peer * __kf_p0, bool __kf_p1) {
    (wlan_peer_mlme_set_key_install_flag)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_set_state(struct wlan_objmgr_peer * __kf_p0, enum wlan_peer_state __kf_p1) {
    (wlan_peer_mlme_set_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_macaddr(struct wlan_objmgr_peer * __kf_p0, uint8_t * __kf_p1) {
    (wlan_peer_set_macaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_pdev_id(struct wlan_objmgr_peer * __kf_p0, uint8_t __kf_p1) {
    (wlan_peer_set_pdev_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_peer_type(struct wlan_objmgr_peer * __kf_p0, enum wlan_peer_type __kf_p1) {
    (wlan_peer_set_peer_type)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_set_vdev(struct wlan_objmgr_peer * __kf_p0, struct wlan_objmgr_vdev * __kf_p1) {
    (wlan_peer_set_vdev)(__kf_p0, __kf_p1);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_peer_list_peek_head(qdf_list_t * __kf_p0) {
    return (wlan_psoc_peer_list_peek_head)(__kf_p0);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_bsspeer(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_bsspeer)(__kf_p0);
}

/* TU wlan_objmgr_peer_obj | 19 static-inline wrappers | 0 asm helpers | tracepoints=false */
