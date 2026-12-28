/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_crypto_obj_mgr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_def_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_main_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_obj_mgr_i.h"

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_ccmp256_register(void) {
    return (ccmp256_register)();
}

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_ccmp_register(void) {
    return (ccmp_register)();
}

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_fils_register(void) {
    return (fils_register)();
}

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_gcmp256_register(void) {
    return (gcmp256_register)();
}

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_gcmp_register(void) {
    return (gcmp_register)();
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_dec(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_dec)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_inc(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_inc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_copy_macaddr(struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (qdf_copy_macaddr)(__kf_p0, __kf_p1);
}

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_tkip_register(void) {
    return (tkip_register)();
}

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_wapi_register(void) {
    return (wapi_register)();
}

const struct wlan_crypto_cipher * __kabi_wrap_qca_cld3_wcn7750_c2_wep_register(void) {
    return (wep_register)();
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_fw_cap_get(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_pdev_nif_fw_cap_get)(__kf_p0, __kf_p1);
}

/* TU wlan_crypto_obj_mgr | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
