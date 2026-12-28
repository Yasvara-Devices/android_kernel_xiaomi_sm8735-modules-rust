/* Auto-generated per-TU Layer-2 Kernel ABI C glue: btfmcodec::btfm_codec */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kdev_t.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/idr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/btfmcodec/include/btfm_codec.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/btfmcodec/include/btfm_codec_pkt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/bt-kernel/btfmcodec/include/btfm_codec_btadv_interface.h"

void __kabi_wrap_btfmcodec_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_btfmcodec___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_btfmcodec___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_btfmcodec__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_btfmcodec_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_btfmcodec_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_btfmcodec_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_btfmcodec_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_btfmcodec_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_btfmcodec_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_btfmcodec_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_btfmcodec_kfree_skb(struct sk_buff * __kf_p0) {
    (kfree_skb)(__kf_p0);
}

int __kabi_wrap_btfmcodec_kstrtol(const char * __kf_p0, unsigned int __kf_p1, long * __kf_p2) {
    return (kstrtol)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_btfmcodec_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_btfmcodec_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_btfmcodec_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_btfmcodec_refcount_dec(refcount_t * __kf_p0) {
    (refcount_dec)(__kf_p0);
}

void __kabi_wrap_btfmcodec_refcount_inc(refcount_t * __kf_p0) {
    (refcount_inc)(__kf_p0);
}

unsigned int __kabi_wrap_btfmcodec_refcount_read(const refcount_t * __kf_p0) {
    return (refcount_read)(__kf_p0);
}

void __kabi_wrap_btfmcodec_refcount_set(refcount_t * __kf_p0, int __kf_p1) {
    (refcount_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_btfmcodec_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_btfmcodec_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_btfmcodec_skb_put_data(struct sk_buff * __kf_p0, const void * __kf_p1, unsigned int __kf_p2) {
    return (skb_put_data)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_btfmcodec_skb_queue_empty(const struct sk_buff_head * __kf_p0) {
    return (skb_queue_empty)(__kf_p0);
}

void __kabi_wrap_btfmcodec_skb_queue_head_init(struct sk_buff_head * __kf_p0) {
    (skb_queue_head_init)(__kf_p0);
}

void __kabi_wrap_btfmcodec_skb_queue_purge(struct sk_buff_head * __kf_p0) {
    (skb_queue_purge)(__kf_p0);
}

void __kabi_wrap_btfmcodec_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_btfmcodec_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

pid_t __kabi_wrap_btfmcodec_task_pid_nr(struct task_struct * __kf_p0) {
    return (task_pid_nr)(__kf_p0);
}

/* TU btfm_codec | 29 static-inline wrappers | 0 asm helpers | tracepoints=false */
