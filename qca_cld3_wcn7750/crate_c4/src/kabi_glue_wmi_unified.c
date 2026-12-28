/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::wmi_unified */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wmi_tlv_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_filtered_logging.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_hang_event.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4___qdf_trace_noop_ret(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    return (__qdf_trace_noop_ret)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c4_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_workqueue_t * __kabi_wrap_qca_cld3_wcn7750_c4_qdf_alloc_unbound_workqueue(char * __kf_p0) {
    return (qdf_alloc_unbound_workqueue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_dec(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_dec)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_inc_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_inc_return)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_qdf_create_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (qdf_create_work)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_destroy_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_destroy_workqueue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_flush_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_flush_workqueue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_log_timestamp_to_secs(uint64_t __kf_p0, uint64_t * __kf_p1, uint64_t * __kf_p2) {
    (qdf_log_timestamp_to_secs)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_minidump_log(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_minidump_remove(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_remove)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_mtrace(QDF_MODULE_ID __kf_p0, QDF_MODULE_ID __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4) {
    (qdf_mtrace)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_alloc_fl(qdf_device_t __kf_p0, qdf_size_t __kf_p1, int __kf_p2, int __kf_p3, int __kf_p4, const char * __kf_p5, uint32_t __kf_p6) {
    return (qdf_nbuf_alloc_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_data(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_free(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_free)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_len(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_len)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_pull_head(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_pull_head)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_push_head(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_push_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_add(qdf_nbuf_queue_t * __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_queue_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_init(qdf_nbuf_queue_t * __kf_p0) {
    (qdf_nbuf_queue_init)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_len(qdf_nbuf_queue_t * __kf_p0) {
    return (qdf_nbuf_queue_len)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_remove(qdf_nbuf_queue_t * __kf_p0) {
    return (qdf_nbuf_queue_remove)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_set_pktlen(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    (qdf_nbuf_set_pktlen)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_queue_work(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1, qdf_work_t * __kf_p2) {
    return (qdf_queue_work)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_lock_bh(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_bh)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_unlock_bh(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spinlock_create(qdf_spinlock_t * __kf_p0, const char * __kf_p1, int __kf_p2) {
    (qdf_spinlock_create)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spinlock_destroy(qdf_spinlock_t * __kf_p0) {
    (qdf_spinlock_destroy)(__kf_p0);
}

phys_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_virt_to_phys(const volatile void * __kf_p0) {
    return (virt_to_phys)(__kf_p0);
}

A_UINT8 * __kabi_wrap_qca_cld3_wcn7750_c4_wmi_id_to_name(A_UINT32 __kf_p0) {
    return (wmi_id_to_name)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_specific_cmd_record(wmi_unified_t __kf_p0, uint32_t __kf_p1, uint8_t * __kf_p2) {
    (wmi_specific_cmd_record)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_specific_evt_record(wmi_unified_t __kf_p0, uint32_t __kf_p1, uint8_t * __kf_p2) {
    (wmi_specific_evt_record)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wmi_unified | 32 static-inline wrappers | 0 asm helpers | tracepoints=false */
