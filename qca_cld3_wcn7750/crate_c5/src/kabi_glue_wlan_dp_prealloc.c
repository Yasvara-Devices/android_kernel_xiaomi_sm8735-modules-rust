/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_prealloc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_prealloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_stc.h"

struct dp_soc * __kabi_wrap_qca_cld3_wcn7750_c5_cdp_soc_t_to_dp_soc(struct cdp_soc_t * __kf_p0) {
    return (cdp_soc_t_to_dp_soc)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_pwr2(int __kf_p0) {
    return (qdf_get_pwr2)(__kf_p0);
}

qdf_page_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_alloc_frag(qdf_page_pool_t __kf_p0, uint32_t * __kf_p1, size_t __kf_p2) {
    return (qdf_page_pool_alloc_frag)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_page_pool_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_create(qdf_device_t __kf_p0, size_t __kf_p1, size_t __kf_p2, qdf_dma_dir_t __kf_p3) {
    return (qdf_page_pool_create)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_destroy(qdf_page_pool_t __kf_p0) {
    (qdf_page_pool_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_page_pool_put_page(qdf_page_pool_t __kf_p0, qdf_page_t __kf_p1, bool __kf_p2) {
    (qdf_page_pool_put_page)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cfg_get_tx_pp_cfg(struct cdp_ctrl_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    (wlan_cfg_get_tx_pp_cfg)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_prealloc | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
