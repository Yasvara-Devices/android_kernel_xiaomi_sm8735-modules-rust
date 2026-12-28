/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::target_if_nan */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/src/nan_main_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/nan/inc/target_if_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"

struct wlan_nan_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c5_nan_psoc_get_rx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (nan_psoc_get_rx_ops)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_target_if_is_vdev_valid(uint8_t __kf_p0) {
    return (target_if_is_vdev_valid)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_get_nan_config(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_get_nan_config)(__kf_p0);
}

/* TU target_if_nan | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
