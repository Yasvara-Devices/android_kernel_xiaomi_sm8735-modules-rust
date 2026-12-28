/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_mem_mgr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mem-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/secure_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_debug.h"

bool __kabi_wrap_camera_c0_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

struct kmem_cache * __kabi_wrap_camera_c0___kmem_cache_create(const char * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, slab_flags_t __kf_p3, void (*__kf_p4)(void *)) {
    return (__kmem_cache_create)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_camera_c0_atomic_dec_and_test(atomic_t * __kf_p0) {
    return (atomic_dec_and_test)(__kf_p0);
}

bool __kabi_wrap_camera_c0_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

struct inode * __kabi_wrap_camera_c0_file_inode(const struct file * __kf_p0) {
    return (file_inode)(__kf_p0);
}

unsigned long __kabi_wrap_camera_c0_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_camera_c0_find_next_zero_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_zero_bit)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_camera_c0_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_get_dma_buf(struct dma_buf * __kf_p0) {
    (get_dma_buf)(__kf_p0);
}

int __kabi_wrap_camera_c0_kref_get_unless_zero(struct kref * __kf_p0) {
    return (kref_get_unless_zero)(__kf_p0);
}

void __kabi_wrap_camera_c0_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

int __kabi_wrap_camera_c0_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_camera_c0_kref_read(const struct kref * __kf_p0) {
    return (kref_read)(__kf_p0);
}

int __kabi_wrap_camera_c0_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c0_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_camera_c0_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_camera_c0_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_camera_c0_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_camera_c0_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_t3_trace_cam_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3) {
    (trace_cam_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU cam_mem_mgr | 21 static-inline wrappers | 0 asm helpers | tracepoints=false */
