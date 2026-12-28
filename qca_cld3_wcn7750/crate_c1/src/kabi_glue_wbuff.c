/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wbuff */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wbuff/inc/wbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wbuff/src/i_wbuff.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_cache_drain(qdf_frag_cache_t * __kf_p0) {
    (qdf_frag_cache_drain)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_allocsize(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_allocsize)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_dev_scratch(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_dev_scratch)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_users(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_users)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_is_dev_scratch_supported(void) {
    return (qdf_nbuf_is_dev_scratch_supported)();
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_next(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_next)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_page_frag_alloc_fl(qdf_device_t __kf_p0, qdf_size_t __kf_p1, int __kf_p2, int __kf_p3, qdf_frag_cache_t * __kf_p4, const char * __kf_p5, uint32_t __kf_p6) {
    return (qdf_nbuf_page_frag_alloc_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_reset(qdf_nbuf_t __kf_p0, int __kf_p1, int __kf_p2) {
    (qdf_nbuf_reset)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_set_dev_scratch(qdf_nbuf_t __kf_p0, unsigned long __kf_p1) {
    (qdf_nbuf_set_dev_scratch)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_set_next(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_set_next)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_update_node(qdf_nbuf_t __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    (qdf_net_buf_debug_update_node)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wbuff | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
