/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_lpass */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_oemdata.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"

void * __kabi_wrap_qca_cld3_wcn7750_c0__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_update_channel_bw_info(struct hdd_context * __kf_p0, uint32_t __kf_p1, void * __kf_p2) {
    (hdd_update_channel_bw_info)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_lpass_support(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_lpass_support)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wls_6ghz_cap(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    (ucfg_mlme_get_wls_6ghz_cap)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_lpass | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
