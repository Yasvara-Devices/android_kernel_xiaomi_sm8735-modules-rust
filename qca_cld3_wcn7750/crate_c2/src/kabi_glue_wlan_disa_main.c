/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_disa_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/disa/core/inc/wlan_disa_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/disa/dispatcher/inc/wlan_disa_tgt_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_disa_psoc_get_ref(struct wlan_objmgr_psoc * __kf_p0) {
    return (disa_psoc_get_ref)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_disa_psoc_put_ref(struct wlan_objmgr_psoc * __kf_p0) {
    (disa_psoc_put_ref)(__kf_p0);
}

/* TU wlan_disa_main | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
