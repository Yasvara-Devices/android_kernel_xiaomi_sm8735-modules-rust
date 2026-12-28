/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_sysfs_swlm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_psoc_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_sysfs_swlm.h"

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_cdp_soc_is_swlm_enabled(ol_txrx_soc_handle __kf_p0) {
    return (cdp_soc_is_swlm_enabled)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_soc_set_swlm_enable(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_soc_set_swlm_enable)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_sysfs_swlm | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
