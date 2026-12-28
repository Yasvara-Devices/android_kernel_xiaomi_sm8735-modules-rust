/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_bus_bandwidth.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/dp/inc/target_if_dp_comp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_stc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_telemetry_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_haps.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"

int __kabi_wrap_qca_cld3_wcn7750_c5_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_bus_resume(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_bus_resume)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_bus_suspend(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_bus_suspend)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_cdp_cfg_get(ol_txrx_soc_handle __kf_p0, enum cdp_dp_cfg __kf_p1) {
    return (cdp_cfg_get)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_fst_cem_base(ol_txrx_soc_handle __kf_p0, uint64_t __kf_p1) {
    return (cdp_get_fst_cem_base)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_attach(ol_txrx_soc_handle __kf_p0, struct cdp_pdev_attach_params * __kf_p1) {
    return (cdp_pdev_attach)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_attach_target(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_pdev_attach_target)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_detach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, int __kf_p2) {
    return (cdp_pdev_detach)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_runtime_resume(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_runtime_resume)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_runtime_suspend(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_runtime_suspend)(__kf_p0, __kf_p1);
}

ol_txrx_soc_handle __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_attach(u_int16_t __kf_p0, struct hif_opaque_softc * __kf_p1, struct cdp_ctrl_objmgr_psoc * __kf_p2, HTC_HANDLE __kf_p3, qdf_device_t __kf_p4, struct ol_if_ops * __kf_p5) {
    return (cdp_soc_attach)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_attach_target(ol_txrx_soc_handle __kf_p0) {
    return (cdp_soc_attach_target)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_deinit(ol_txrx_soc_handle __kf_p0) {
    (cdp_soc_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_detach(ol_txrx_soc_handle __kf_p0) {
    (cdp_soc_detach)(__kf_p0);
}

ol_txrx_soc_handle __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_init(ol_txrx_soc_handle __kf_p0, u_int16_t __kf_p1, void * __kf_p2, struct cdp_ctrl_objmgr_psoc * __kf_p3, HTC_HANDLE __kf_p4, qdf_device_t __kf_p5, struct ol_if_ops * __kf_p6) {
    return (cdp_soc_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_get_pdev_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum cdp_pdev_param_type __kf_p2, cdp_config_param_type * __kf_p3) {
    return (cdp_txrx_get_pdev_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_get_psoc_param(ol_txrx_soc_handle __kf_p0, enum cdp_psoc_param_type __kf_p1, cdp_config_param_type * __kf_p2) {
    return (cdp_txrx_get_psoc_param)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_psoc_param(ol_txrx_soc_handle __kf_p0, enum cdp_psoc_param_type __kf_p1, cdp_config_param_type __kf_p2) {
    return (cdp_txrx_set_psoc_param)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_set_vdev_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum cdp_vdev_param_type __kf_p2, cdp_config_param_type __kf_p3) {
    return (cdp_txrx_set_vdev_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_flow_priortization_deinit(struct wlan_dp_intf * __kf_p0) {
    (dp_flow_priortization_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_flow_priortization_init(struct wlan_dp_intf * __kf_p0) {
    (dp_flow_priortization_init)(__kf_p0);
}

struct wlan_dp_peer_priv_context * __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_peer_priv_obj(struct wlan_objmgr_peer * __kf_p0) {
    return (dp_get_peer_priv_obj)(__kf_p0);
}

struct wlan_dp_link * __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_vdev_priv_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (dp_get_vdev_priv_obj)(__kf_p0);
}

struct wlan_dp_psoc_context * __kabi_wrap_qca_cld3_wcn7750_c5_dp_psoc_get_priv(struct wlan_objmgr_psoc * __kf_p0) {
    return (dp_psoc_get_priv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_vdev_haps_attach(struct cdp_soc * __kf_p0, struct wlan_dp_intf * __kf_p1, uint8_t __kf_p2) {
    (dp_vdev_haps_attach)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_vdev_haps_detach(struct wlan_dp_intf * __kf_p0) {
    (dp_vdev_haps_detach)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_dp_wfds_is_nmi_adsp_crash(struct dp_direct_link_wfds_context * __kf_p0) {
    return (dp_wfds_is_nmi_adsp_crash)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_list_create(__qdf_list_t * __kf_p0, uint32_t __kf_p1) {
    (qdf_list_create)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_list_destroy(qdf_list_t * __kf_p0) {
    (qdf_list_destroy)(__kf_p0);
}

char * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_netdev_get_devname(qdf_netdev_t __kf_p0) {
    return (qdf_netdev_get_devname)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_lcopy(char * __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    return (qdf_str_lcopy)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_link_check_cdp_vdev(struct wlan_dp_link * __kf_p0, struct cdp_vdev * __kf_p1) {
    return (wlan_dp_link_check_cdp_vdev)(__kf_p0, __kf_p1);
}

qdf_device_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_qdf_dev(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_qdf_dev)(__kf_p0);
}

/* TU wlan_dp_main | 33 static-inline wrappers | 0 asm helpers | tracepoints=false */
