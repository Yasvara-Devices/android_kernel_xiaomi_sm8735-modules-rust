/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cameramsger::cam_msger */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_msger/cam_msger.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_msger/cam_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_msger/cam_pid.h"

void __kabi_wrap_cameramsger___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_cameramsger_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_cameramsger_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

struct user_namespace * __kabi_wrap_cameramsger_current_user_ns(void) {
    return (current_user_ns)();
}

uid_t __kabi_wrap_cameramsger_from_kuid(struct user_namespace * __kf_p0, kuid_t __kf_p1) {
    return (from_kuid)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_cameramsger_get_current(void) {
    return (get_current)();
}

s64 __kabi_wrap_cameramsger_ktime_to_ns(const ktime_t __kf_p0) {
    return (ktime_to_ns)(__kf_p0);
}

int __kabi_wrap_cameramsger_pid_alive(const struct task_struct * __kf_p0) {
    return (pid_alive)(__kf_p0);
}

void __kabi_wrap_cameramsger_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_cameramsger_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_cameramsger_put_task_struct(struct task_struct * __kf_p0) {
    (put_task_struct)(__kf_p0);
}

int __kabi_wrap_cameramsger_register_chrdev(unsigned int __kf_p0, const char * __kf_p1, const struct file_operations * __kf_p2) {
    return (register_chrdev)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_cameramsger_unregister_chrdev(unsigned int __kf_p0, const char * __kf_p1) {
    (unregister_chrdev)(__kf_p0, __kf_p1);
}

/* TU cam_msger | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
