/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::cfr_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/core/inc/cfr_defs_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cfr/dispatcher/inc/wlan_cfr_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/direct_buf_rx/inc/target_if_direct_buf_rx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_close(qdf_streamfs_chan_t __kf_p0) {
    (qdf_streamfs_close)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_flush(qdf_streamfs_chan_t __kf_p0) {
    (qdf_streamfs_flush)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_remove_dir_recursive(qdf_dentry_t __kf_p0) {
    (qdf_streamfs_remove_dir_recursive)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_streamfs_write(qdf_streamfs_chan_t __kf_p0, const void * __kf_p1, size_t __kf_p2) {
    (qdf_streamfs_write)(__kf_p0, __kf_p1, __kf_p2);
}

struct wlan_psoc_host_dbr_ring_caps * __kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_dbr_ring_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_dbr_ring_caps)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c2_target_psoc_get_num_dbr_ring_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_num_dbr_ring_caps)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_vdev(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_vdev)(__kf_p0);
}

/* TU cfr_common | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
