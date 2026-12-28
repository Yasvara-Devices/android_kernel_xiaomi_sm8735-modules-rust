/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_ioctl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wowl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_regulatory.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_driver_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_func_tracker.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_api.h"

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c0_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_in_compat_syscall(void) {
    return (in_compat_syscall)();
}

int __kabi_wrap_qca_cld3_wcn7750_c0_kstrtos32(const char * __kf_p0, unsigned int __kf_p1, s32 * __kf_p2) {
    return (kstrtos32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_qdf_atomic_test_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_bit)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_connection_roaming_ini_present(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_connection_roaming_ini_present)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_active_2g_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    (ucfg_scan_cfg_get_active_2g_dwelltime)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_active_6g_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_scan_cfg_get_active_6g_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_active_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    (ucfg_scan_cfg_get_active_dwelltime)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_passive_6g_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_scan_cfg_get_passive_6g_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_get_passive_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    (ucfg_scan_cfg_get_passive_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_active_2g_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (ucfg_scan_cfg_set_active_2g_dwelltime)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_active_6g_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_scan_cfg_set_active_6g_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_active_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (ucfg_scan_cfg_set_active_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_conc_active_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (ucfg_scan_cfg_set_conc_active_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_conc_passive_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (ucfg_scan_cfg_set_conc_passive_dwelltime)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_passive_6g_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_scan_cfg_set_passive_6g_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_scan_cfg_set_passive_dwelltime(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (ucfg_scan_cfg_set_passive_dwelltime)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_cmd_log(uint32_t __kf_p0, int (*__kf_p1)(void *, const char *, ...), void * __kf_p2) {
    (wma_print_wmi_cmd_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_cmd_tx_cmp_log(uint32_t __kf_p0, int (*__kf_p1)(void *, const char *, ...), void * __kf_p2) {
    (wma_print_wmi_cmd_tx_cmp_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_event_log(uint32_t __kf_p0, int (*__kf_p1)(void *, const char *, ...), void * __kf_p2) {
    (wma_print_wmi_event_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_mgmt_cmd_log(uint32_t __kf_p0, int (*__kf_p1)(void *, const char *, ...), void * __kf_p2) {
    (wma_print_wmi_mgmt_cmd_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_mgmt_cmd_tx_cmp_log(uint32_t __kf_p0, int (*__kf_p1)(void *, const char *, ...), void * __kf_p2) {
    (wma_print_wmi_mgmt_cmd_tx_cmp_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_mgmt_event_log(uint32_t __kf_p0, int (*__kf_p1)(void *, const char *, ...), void * __kf_p2) {
    (wma_print_wmi_mgmt_event_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wma_print_wmi_rx_event_log(uint32_t __kf_p0, int (*__kf_p1)(void *, const char *, ...), void * __kf_p2) {
    (wma_print_wmi_rx_event_log)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_hdd_ioctl | 26 static-inline wrappers | 0 asm helpers | tracepoints=false */
