/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::target_if_crypto */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/crypto/inc/target_if_crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_crypto_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_obj_mgr_i.h"

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c4_GET_WMI_HDL_FROM_PDEV(struct wlan_objmgr_pdev * __kf_p0) {
    return (GET_WMI_HDL_FROM_PDEV)(__kf_p0);
}

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c4_GET_WMI_HDL_FROM_PSOC(struct wlan_objmgr_psoc * __kf_p0) {
    return (GET_WMI_HDL_FROM_PSOC)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_cdp_find_peer_exist(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_find_peer_exist)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_cdp_set_key(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, bool __kf_p3, uint32_t * __kf_p4) {
    return (cdp_set_key)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_cdp_set_key_sec_type(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, enum cdp_sec_type __kf_p3, bool __kf_p4) {
    return (cdp_set_key_sec_type)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_cdp_set_pn_check(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, enum cdp_sec_type __kf_p3, uint32_t * __kf_p4) {
    return (cdp_set_pn_check)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_get_vdev_crypto_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_get_vdev_crypto_obj)(__kf_p0);
}

enum wlan_peer_type __kabi_wrap_qca_cld3_wcn7750_c4_wlan_peer_get_peer_type(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_peer_type)(__kf_p0);
}

/* TU target_if_crypto | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
